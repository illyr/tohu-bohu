// POC of lot 6 (multi without Steam): bevy_replicon over iroh (QUIC p2p, hole punching, a relay when that fails). Headless, two roles:
//   reseau-poc hote             the host: prints the room's code (5 letters, net.js' alphabet), replicates one Joueur per player, its own moving too
//   reseau-poc invite <CODE>    a guest: dials the host from the code alone, sends its moves
// No server of ours: the host's key is derived from the code, so the guest knows its id, and iroh finds its addresses by that id (n0's
// address lookup) then punches through, its relays carrying the traffic when that fails. Every 2 s each side prints the players, the
// path (direct or relay) with iroh's RTT, and the game-level ping (a message there and back). Env TOHU_NOM: the player's name.
use bevy::{app::ScheduleRunnerPlugin, prelude::*, state::app::StatesPlugin};
use bevy_replicon::prelude::*;
use bevy_replicon_iroh::{iroh, IrohClient, IrohConnection, IrohServer, IrohTokioHandle, RepliconIrohPlugins};
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, time::Duration};

#[derive(Component, Serialize, Deserialize, Debug)]
struct Joueur { nom: String, x: f32 }
#[derive(Message, Serialize, Deserialize)]
struct Bouge(f32);
#[derive(Message, Serialize, Deserialize)]
struct Ping(f64);
#[derive(Message, Serialize, Deserialize)]
struct Pong(f64);
#[derive(Component)]
struct Moi;

#[derive(Debug)]
struct Rien;
impl iroh::endpoint::EndpointHooks for Rien {}

#[derive(Component)]
struct Entendu(f32); // the host: when that guest was last heard

const LETTRES: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
// the room's key from its code: the host signs with it, the guest dials its public half; the version inside keeps other builds apart
// (net.js refuses them too). shortcut: whoever has the code could take the host's identity, fine between friends; a lobby if it is not
fn cle(code: &str) -> iroh::SecretKey { iroh::SecretKey::from_bytes(&blake3::derive_key(concat!("tohu-bohu salle ", env!("CARGO_PKG_VERSION")), code.to_uppercase().as_bytes())) }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let nom = std::env::var("TOHU_NOM").unwrap_or_else(|_| args[0].clone());
    let rt: &'static tokio::runtime::Runtime = Box::leak(Box::new(tokio::runtime::Runtime::new().unwrap()));
    let h = IrohTokioHandle(rt.handle().clone());
    let any: SocketAddr = "0.0.0.0:0".parse().unwrap();
    let t = std::time::Instant::now();
    let mut app = App::new();
    app.insert_resource(h.clone())
        .add_plugins((MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(1.0 / 60.0))), StatesPlugin, RepliconPlugins, RepliconIrohPlugins))
        .replicate::<Joueur>()
        .add_client_message::<Bouge>(Channel::Unreliable)
        .add_client_message::<Ping>(Channel::Ordered)
        .add_server_message::<Pong>(Channel::Ordered)
        .add_systems(Update, montrer);
    match args[0].as_str() {
        "hote" => {
            let code: String = iroh::SecretKey::generate().to_bytes()[..5].iter().map(|b| LETTRES[(b % 32) as usize] as char).collect();
            let s = IrohServer::bind_with(&h, iroh::endpoint::presets::N0, cle(&code), any, vec![], Rien, Default::default()).unwrap();
            rt.block_on(s.endpoint().online()); // reachable through its relay before the code is given: else a guest behind a strict NAT finds nobody
            println!("EN LIGNE {:.2} s", t.elapsed().as_secs_f32());
            println!("CODE {code}");
            app.insert_resource(s)
                .add_observer(|a: On<Add<AuthorizedClient>>, mut c: Commands| { c.entity(a.entity).insert((Joueur { nom: "?".into(), x: 0.0 }, Replicated, Entendu(0.0))); })
                .add_systems(Startup, move |mut c: Commands| { c.spawn((Joueur { nom: nom.clone(), x: 0.0 }, Replicated, Moi)); })
                .add_systems(Update, (|time: Res<Time>, mut q: Query<&mut Joueur, With<Moi>>| { for mut j in &mut q { j.x = time.elapsed_secs().sin(); } },
                    recevoir.run_if(in_state(ServerState::Running))));
        }
        "invite" => {
            let id = cle(&args[1]).public();
            // the host's addresses may not be published yet: a few tries
            let c = (0..6).find_map(|essai| match IrohClient::connect_with(&h, iroh::endpoint::presets::N0, iroh::SecretKey::generate(), any, iroh::EndpointAddr::new(id), vec![], Rien, Default::default()) {
                Ok(c) => Some(c),
                Err(e) => { println!("ESSAI {essai} {e}"); std::thread::sleep(Duration::from_secs(1)); None }
            });
            println!("CONNEXION {:.2} s {}", t.elapsed().as_secs_f32(), if c.is_some() { "ok" } else { "échec" });
            app.insert_resource(c.unwrap()).add_systems(Update, (move |time: Res<Time>, mut b: MessageWriter<Bouge>, mut p: MessageWriter<Ping>, mut n: Local<u32>| {
                b.write(Bouge((time.elapsed_secs() * 1.3).cos()));
                *n += 1;
                if *n % 60 == 0 { p.write(Ping(t.elapsed().as_secs_f64())); }
            }, move |mut r: MessageReader<Pong>, mut last: Local<f64>| { for p in r.read() { *last = t.elapsed().as_secs_f64() - p.0; println!("PING {:.0} ms", *last * 1000.0); } })
                .run_if(in_state(ClientState::Connected)));
        }
        _ => panic!("hote | invite <CODE>"),
    }
    app.run();
}

// the host: a guest's move, the ping sent back; a guest silent 8 s is let go (net.js: a closed lid says nothing, QUIC waits longer)
fn recevoir(time: Res<Time>, mut c: Commands, mut bouges: MessageReader<FromClient<Bouge>>, mut pings: MessageReader<FromClient<Ping>>, mut pongs: MessageWriter<ToClients<Pong>>, mut q: Query<(Entity, &mut Joueur, &mut Entendu)>) {
    for m in bouges.read() { if let Some((_, mut j, mut e)) = m.client_id.entity().and_then(|e| q.get_mut(e).ok()) { j.x = m.message.0; j.nom = format!("invité {}", m.client_id); e.0 = time.elapsed_secs(); } }
    for (e, j, h) in &q { if h.0 > 0.0 && time.elapsed_secs() - h.0 > 8.0 { println!("PARTI {} (silence)", j.nom); c.entity(e).despawn(); } }
    for m in pings.read() { pongs.write(ToClients { targets: SendTargets::Single(m.client_id), message: Pong(m.message.0) }); }
}

// every 2 s: the players as seen here, each connection's path (iroh picks the best; relay = the fallback) and RTT
fn montrer(time: Res<Time>, mut next: Local<f32>, joueurs: Query<&Joueur>, conns: Query<&IrohConnection>, client: Option<Res<IrohClient>>) {
    if time.elapsed_secs() < *next { return; }
    *next = time.elapsed_secs() + 2.0;
    let js: Vec<String> = joueurs.iter().map(|j| format!("{} {:+.2}", j.nom, j.x)).collect();
    let mut chemins = Vec::new();
    for c in conns.iter().map(|c| &c.0).chain(client.as_ref().map(|c| c.connection())) {
        for p in c.paths().iter().filter(|p| p.is_selected()) {
            chemins.push(format!("{} {:.0} ms", if p.is_relay() { "RELAIS" } else { "DIRECT" }, p.rtt().as_secs_f64() * 1000.0));
        }
    }
    println!("t={:.0} joueurs=[{}] chemins=[{}]", time.elapsed_secs(), js.join(", "), chemins.join(", "));
}
