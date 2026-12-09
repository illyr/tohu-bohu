// Lot 6a, the room over the network (jeu/accueil.js « the room's state », net.js): bevy_replicon over iroh (QUIC peer to peer: hole punching, n0's relays
// when that fails; the POC reseau-poc/). Each machine hosts its own room at the start under a new 5-letter code; « Rejoindre » with a friend's code makes it
// their guest (TOHU_ROOM=<code>: at the start; TOHU_RESEAU=0: offline). No server of ours: the host's key is derived from the code, so a guest knows whom
// to dial and iroh finds it by that id. The host plays the rules (salle::Choix::regle) on each guest's message and its own clicks and sends each guest the
// whole room after each change. A departure is QUIC's to tell (iroh beats every 5 s on its own threads, a link silent 10 s is gone, see Tohu):
// not net.js' 8 s silence counted by the game, which a machine frozen building its shaders at « Jouer » would trip. A guest whose host is gone dials again
// every 2 s (« L'hôte est parti : on attend qu'il revienne… »); its pings measure the latency. Lot 6b, the game itself: jeu.rs.
mod jeu;
mod monde;
pub use jeu::Pantin;
use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon_iroh::{iroh, IrohClient, IrohServer, IrohTokioHandle, RepliconIrohPlugins};
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, sync::{mpsc, Mutex}, time::Duration};
use crate::salle::{Choix, Phase, Regle};

#[derive(Message, Serialize, Deserialize)]
struct Ping(f32);
#[derive(Message, Serialize, Deserialize)]
struct Pong(f32);
#[derive(Message, Serialize, Deserialize)]
struct Etat(Choix); // the whole room, toi set to its addressee
#[derive(Message, Serialize, Deserialize)]
struct Exclu;
/// the host's ✕ on a guest (the room's screen)
#[derive(Message)]
pub struct Exclure(pub u32);
/// « Rejoindre » that code, or None: « Quitter », back in a room of one's own
#[derive(Message)]
pub struct Aller(pub Option<String>);

#[derive(Debug)]
struct Rien;
impl iroh::endpoint::EndpointHooks for Rien {}

// n0's preset (its address lookup and relays), the link given up after 10 s without a sound instead of QUIC's 30: iroh beats every 5 s on its own threads,
// so only a gone machine (a lid closed, a crash) stays silent that long
struct Tohu;
impl iroh::endpoint::presets::Preset for Tohu {
    fn apply(self, b: iroh::endpoint::Builder) -> iroh::endpoint::Builder {
        let t = iroh::endpoint::QuicTransportConfig::builder().max_idle_timeout(Some(Duration::from_secs(10).try_into().expect("10 s"))).build();
        iroh::endpoint::presets::N0.apply(b).transport_config(t)
    }
}

/// this machine in the network: its room's code, host or guest, what it waits for (shown in place of what to do)
#[derive(Resource, Default)]
pub struct Reseau { pub code: String, pub invite: bool, pub attente: Option<String>, fil: Option<Mutex<mpsc::Receiver<Lien>>>, retente: Option<f32>, exclu: bool }
/// the last ping to the host, ms (Debug P)
#[derive(Resource, Default)]
pub struct Latence(pub Option<f32>);
enum Lien { Hote(IrohServer, bool), Invite(IrohClient), Rate }

#[derive(Component)]
struct Invite { id: u32 } // on the host, each guest's connection: its player

pub const LETTRES: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"; // net.js: no I, O, 0, 1
// the room's key from its code: the host signs with it, the guest dials its public half; the version inside keeps other builds apart (they find nobody).
// shortcut: whoever has the code could take the host's identity, fine between friends; a lobby if it is not
fn cle(code: &str) -> iroh::SecretKey { iroh::SecretKey::from_bytes(&blake3::derive_key(concat!("tohu-bohu salle ", env!("CARGO_PKG_VERSION")), code.to_uppercase().as_bytes())) }

pub struct ReseauPlugin;
impl Plugin for ReseauPlugin {
    fn build(&self, app: &mut App) {
        if !crate::salle::active() { return; }
        let rt: &'static tokio::runtime::Runtime = Box::leak(Box::new(tokio::runtime::Runtime::new().expect("tokio")));
        app.insert_resource(IrohTokioHandle(rt.handle().clone())) // before the plugins: they ask for it
            .add_plugins((RepliconPlugins, RepliconIrohPlugins))
            .add_message::<Exclure>().add_message::<Aller>()
            .add_client_message::<Regle>(Channel::Ordered).add_client_message::<Ping>(Channel::Unreliable)
            .add_server_message::<Etat>(Channel::Ordered).add_server_message::<Exclu>(Channel::Ordered).add_server_message::<Pong>(Channel::Unreliable)
            .init_resource::<Reseau>().init_resource::<Latence>()
            .add_observer(arrive).add_observer(part)
            .add_systems(PreUpdate, coupe.before(ClientSystems::ReceivePackets))
            .add_systems(OnEnter(Phase::Salle), ouvrir)
            .add_systems(Update, (aller, relier, (ecouter, partager).chain().run_if(resource_exists::<IrohServer>), recevoir.run_if(resource_exists::<IrohClient>), perdu).chain());
        jeu::brancher(app);
        monde::brancher(app);
    }
}

// a closed link let go before bevy_replicon_iroh sees it: its own (check_disconnected, receive_packets).chain().run_if(resource_exists) checks once for both,
// so its removal then panics receive_packets (0.20.0)
fn coupe(w: &mut World) {
    if w.get_resource::<IrohClient>().is_some_and(|c| c.connection().close_reason().is_some()) { w.remove_resource::<IrohClient>(); }
}

// the first time in the room: a room of one's own, or TOHU_ROOM's
fn ouvrir(r: Res<Reseau>, mut aller: MessageWriter<Aller>) {
    if r.code.is_empty() && r.fil.is_none() && !crate::reglages::off("TOHU_RESEAU") { aller.write(Aller(std::env::var("TOHU_ROOM").ok())); }
}

// hosting a new room or dialling one: the old link closed, the new one opened on a thread (binding and dialling block, the host waits to be reachable)
fn aller(mut commands: Commands, mut m: MessageReader<Aller>, h: Res<IrohTokioHandle>, mut r: ResMut<Reseau>, mut choix: ResMut<Choix>) {
    let Some(Aller(code)) = m.read().last() else { return };
    commands.queue(|w: &mut World| { // closing waits for the far side: in the background
        let h = w.resource::<IrohTokioHandle>().clone();
        if let Some(s) = w.remove_resource::<IrohServer>() { std::thread::spawn(move || s.shutdown(&h)); } else if let Some(c) = w.remove_resource::<IrohClient>() { std::thread::spawn(move || c.disconnect(&h)); }
    });
    let (tx, rx) = mpsc::channel();
    let (h, any): (IrohTokioHandle, SocketAddr) = (h.clone(), "0.0.0.0:0".parse().unwrap());
    (r.fil, r.retente, r.exclu) = (Some(Mutex::new(rx)), None, false);
    match code {
        Some(code) => {
            let encore = r.invite && r.code == code.to_uppercase(); // dialling again: its message stays
            if !encore { r.attente = Some("Connexion à la room…".into()); }
            (r.code, r.invite) = (code.to_uppercase(), true);
            let id = cle(&r.code).public();
            std::thread::spawn(move || {
                let c = IrohClient::connect_with(&h, Tohu, iroh::SecretKey::generate(), any, iroh::EndpointAddr::new(id), vec![], Rien, Default::default());
                if let Err(e) = &c { info!("réseau : connexion ratée ({e})"); }
                let _ = tx.send(c.map_or(Lien::Rate, Lien::Invite));
            });
        }
        None => {
            let code: String = iroh::SecretKey::generate().to_bytes()[..5].iter().map(|b| LETTRES[(b % 32) as usize] as char).collect();
            let k = cle(&code);
            (r.code, r.invite, r.attente) = (code, false, Some("Ouverture de la room…".into()));
            let moi = choix.moi().map(|j| j.nom.clone()).unwrap_or_default();
            (choix.joueurs, choix.toi, choix.en_cours) = (vec![crate::salle::Joueur { id: 1, pick: None, nom: moi }], 1, false);
            choix.suivre();
            std::thread::spawn(move || {
                let _ = tx.send(match IrohServer::bind_with(&h, Tohu, k, any, vec![], Rien, Default::default()) {
                    Ok(s) => { let ok = h.0.block_on(async { tokio::time::timeout(Duration::from_secs(10), s.endpoint().online()).await.is_ok() }); Lien::Hote(s, ok) } // reachable through a relay before the code is any use
                    Err(e) => { info!("réseau : pas de room ({e})"); Lien::Rate }
                });
            });
        }
    }
}

// the thread's answer; a guest who found nobody dials again in 2 s
fn relier(mut commands: Commands, time: Res<Time<Real>>, mut r: ResMut<Reseau>, mut aller: MessageWriter<Aller>) {
    let now = time.elapsed_secs();
    if r.retente.is_some_and(|t| now > t) { r.retente = None; aller.write(Aller(Some(r.code.clone()))); }
    let Some(l) = r.fil.as_ref().and_then(|f| f.lock().ok()?.try_recv().ok()) else { return };
    r.fil = None;
    match l {
        Lien::Hote(s, ok) => { info!("réseau : room {} {}", r.code, if ok { "ouverte" } else { "hors ligne" }); commands.insert_resource(s); r.attente = (!ok).then(|| "Hors ligne : personne ne peut te rejoindre".into()); }
        Lien::Invite(c) => commands.insert_resource(c), // « Connexion… » till the room comes
        Lien::Rate if r.invite => {
            if r.attente.as_deref() == Some("Connexion à la room…") { r.attente = Some("En attente de l'hôte…".into()); }
            r.retente = Some(now + 2.0);
        }
        Lien::Rate => { r.code.clear(); r.attente = None; } // no network: a game alone
    }
}

// the host: a guest in (once replicon has checked it runs the same game), a player numbered after the last; out, its player gone and its animal free
fn arrive(a: On<Add<AuthorizedClient>>, mut commands: Commands, mut choix: ResMut<Choix>, mut n: Local<u32>) {
    *n = (*n).max(choix.joueurs.iter().map(|j| j.id).max().unwrap_or(1)) + 1;
    commands.entity(a.entity).insert(Invite { id: *n });
    choix.joueurs.push(crate::salle::Joueur { id: *n, pick: None, nom: None });
}
fn part(a: On<Remove<Invite>>, mut commands: Commands, q: Query<&Invite>, mut choix: ResMut<Choix>, pantins: Query<(Entity, &crate::bots::Bot), With<Pantin>>, mut recus: ResMut<jeu::Recus>) {
    let Ok(i) = q.get(a.entity) else { return };
    info!("réseau : joueur {} parti", i.id);
    if let Some(sp) = choix.joueurs.iter().find(|j| j.id == i.id).and_then(|j| j.pick) { jeu::rendre(&mut commands, sp, &pantins, &mut recus); }
    choix.joueurs.retain(|j| j.id != i.id);
    choix.suivre();
}

// the host: the guests' rules and pings, the ✕
#[allow(clippy::too_many_arguments)]
fn ecouter(mut commands: Commands, mut regles: MessageReader<FromClient<Regle>>, mut pings: MessageReader<FromClient<Ping>>, mut pongs: MessageWriter<ToClients<Pong>>,
    invites: Query<(Entity, &Invite)>, mut choix: ResMut<Choix>, mut ex: MessageReader<Exclure>, mut exclus: MessageWriter<ToClients<Exclu>>, mut fin: MessageWriter<DisconnectRequest>,
    pantins: Query<(Entity, &crate::bots::Bot), With<Pantin>>, mut recus: ResMut<jeu::Recus>) {
    for m in regles.read() {
        let Some((_, i)) = m.client_id.entity().and_then(|e| invites.get(e).ok()) else { continue };
        if let Regle::Abandon = m.message { // given up: its animal plays on as a bot (as when it leaves)
            if let Some(sp) = choix.joueurs.iter().find(|j| j.id == i.id).and_then(|j| j.pick) { info!("réseau : l'invité {} abandonne, son animal joue seul", i.id); jeu::rendre(&mut commands, sp, &pantins, &mut recus); }
        } else { choix.regle(i.id, m.message.clone()); }
    }
    for m in pings.read() { pongs.write(ToClients { targets: SendTargets::Single(m.client_id), message: Pong(m.message.0) }); }
    for Exclure(id) in ex.read() {
        if let Some((e, _)) = invites.iter().find(|(_, i)| i.id == *id) {
            exclus.write(ToClients { targets: SendTargets::Single(ClientId::Client(e)), message: Exclu });
            fin.write(DisconnectRequest { client: e }); // after the word has gone
        }
    }
}

// the host: the room to each guest after each change (accueil.js share)
fn partager(choix: Res<Choix>, invites: Query<(Entity, &Invite)>, mut w: MessageWriter<ToClients<Etat>>) {
    if !choix.is_changed() { return; }
    for (e, i) in &invites {
        let mut c = choix.clone();
        c.toi = i.id;
        w.write(ToClients { targets: SendTargets::Single(ClientId::Client(e)), message: Etat(c) });
    }
}

// a guest: the room as the host has it (its first: our first name told), the pongs, the ✕; a ping a second
#[allow(clippy::too_many_arguments)]
fn recevoir(mut commands: Commands, time: Res<Time<Real>>, mut etats: MessageReader<Etat>, mut pongs: MessageReader<Pong>, mut exclu: MessageReader<Exclu>,
    mut choix: ResMut<Choix>, mut r: ResMut<Reseau>, mut lat: ResMut<Latence>, mut pings: MessageWriter<Ping>, mut envoi: MessageWriter<Regle>, mut dernier: Local<f32>) {
    let now = time.elapsed_secs();
    for Etat(c) in etats.read() {
        *choix = c.clone();
        choix.suivre();
        if r.attente.is_some() {
            r.attente = None;
            if let Some(n) = crate::salle::propre(&crate::salle::prenom_lu()) { envoi.write(Regle::Nom(n)); }
        }
    }
    for p in pongs.read() { lat.0 = Some((now - p.0) * 1000.0); }
    if exclu.read().next().is_some() {
        (r.exclu, r.attente) = (true, Some("L'hôte t'a retiré de la room : « Quitter la room » pour ouvrir la tienne".into()));
        commands.remove_resource::<IrohClient>();
        return;
    }
    if now - *dernier >= 1.0 { *dernier = now; pings.write(Ping(now)); }
}

// a guest who lost its host: back in the room (accueil.js onClose: « L'hôte a quitté la partie »), waiting for it to come back
// and one whose host left the game (it gave up: back in its room, en_cours down): back in the room too
fn perdu(client: Option<Res<IrohClient>>, mut r: ResMut<Reseau>, phase: Option<Res<State<Phase>>>, mut next: ResMut<NextState<Phase>>, mut avant: Local<bool>, choix: Res<Choix>) {
    let la = client.is_some();
    if la && !choix.en_cours && phase.as_ref().is_some_and(|p| matches!(p.get(), Phase::Compte | Phase::Jeu)) { info!("réseau : l'hôte a arrêté la partie"); next.set(Phase::Salle); }
    if *avant && !la && r.invite && r.fil.is_none() && !r.exclu {
        r.attente = Some("L'hôte est parti : on attend qu'il revienne…".into());
        r.retente = Some(0.0);
        if phase.is_some_and(|p| matches!(p.get(), Phase::Compte | Phase::Jeu | Phase::Fin)) { next.set(Phase::Salle); }
    }
    *avant = la;
}
