// Lot 6b1, the bodies over the network (vignette.js diffuser, recevoir, pantin): each machine moves its own bodies and sends where they are, unreliable, a lost
// packet replaced by the next: a guest its walker 30 times a second, the host its walker, its bots and the guests' last ones 20 times a second. A body
// moved by another machine is a puppet here (Pantin): no mind (bots/ skips it, so it neither throws nor casts), drawn where its owner had it 100 ms ago,
// between the two packets round that time, the gait from its speed. Each sender's clock is set against ours by the smallest delay seen.
// 6b2, the throws (vignette.js tirs, tirDe): a body of ours throws, its shots go to the others, reliable, and fly there from its puppet; they wound everywhere,
// but a puppet's harm is its owner's (coups::Vie::pantin: the marks only), so each body is hurt once, on its own machine, by the shots flying there.
// 6b3, what befell them (vignette.js M, L): a body's limbs and death decided on its machine go to the others as they befall it, reliable, and befall its
// puppet there; each machine's rules count them (cards, kills' list, points), the host's points sent every second keep the score one.
// 6c1, what one machine alone did to another's body (vignette.js H, S: an R weapon's blow, an E spell, the hat's swap; coups::Loin) goes to its owner, who takes it.
// shortcut: the flags (shield, stun, spell shown, hidden), the fakes' throws, the monuments, essences, orb, monsters, traps and danger zones are 6c2+,
// till then each machine plays them its own way; a limb lost on a puppet leaves its stump but flies off only where it was struck.
use bevy::prelude::*;
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::bots::Bot;
use crate::salle::Choix;
use super::Invite;

const DELAI: f32 = 0.1; // two of the host's packets apart, and the jitter

/// where a body was: its species, drawn height and ground, heading; f: its flags (vignette.js V/B), 1 under its M shield, 2 stunned
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub k: u8, pub x: f32, pub y: f32, pub gy: f32, pub z: f32, pub yaw: f32, pub f: u8 }

/// a guest's walker, and when (its clock)
#[derive(Message, Serialize, Deserialize)]
pub(super) struct Mien(f32, Pose);
/// the host's bodies and the guests' last ones
#[derive(Message, Serialize, Deserialize)]
pub(super) struct Tous(f32, Vec<Pose>);

/// a body's throw: its species, each shot's start and speed
#[derive(Serialize, Deserialize, Clone)]
pub struct Jet { pub k: u8, pub s: Vec<[f32; 6]> }
#[derive(Message, Serialize, Deserialize)]
pub(super) struct JetMien(Jet); // a guest's
#[derive(Message, Serialize, Deserialize)]
pub(super) struct JetTous(Jet); // the host's, and a guest's passed on

/// what befell a body (coups::Fait), and by whom (by_t seconds ago)
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum Sort { Membre { k: u8, how: u8, all: bool }, Mort { how: u8, mort: u8 }, Plonge(u8) }
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Evt { pub sp: u8, pub by: Option<u8>, pub by_t: f32, pub s: Sort }
#[derive(Message, Serialize, Deserialize)]
pub(super) struct EvtMien(Vec<Evt>);
#[derive(Message, Serialize, Deserialize)]
pub(super) struct EvtTous(Vec<Evt>);
#[derive(Message, Serialize, Deserialize)]
pub(super) struct Points { p: [i32; 8], t: f32, subite: bool, anneaux: Vec<(Option<u8>, Option<u8>, f32, f32)>, fin: Option<(u8, u8)> } // the host's score, clock, monuments, end
#[derive(Message, Serialize, Deserialize)]
pub(super) struct LoinMien(Vec<(u8, coups::Loin)>); // a guest's blows on others' bodies, by their species
#[derive(Message, Serialize, Deserialize)]
pub(super) struct LoinTous(Vec<(u8, coups::Loin)>); // the host's, and a guest's on another guest's walker

/// a body another machine moves: its packets in our time, its smoothed speed
#[derive(Component, Default)]
pub struct Pantin { buf: Vec<(f32, Pose)>, v: f32 }

// the host: each guest's walker as last received, passed on
#[derive(Resource, Default)]
pub(super) struct Recus([Option<Pose>; 8]);

pub(super) fn brancher(app: &mut App) {
    app.add_client_message::<Mien>(Channel::Unreliable).add_server_message::<Tous>(Channel::Unreliable).init_resource::<Recus>()
        .add_client_message::<JetMien>(Channel::Ordered).add_server_message::<JetTous>(Channel::Ordered)
        .add_systems(Update, (marquer, (recevoir, placer).chain().after(crate::bots::avancer).before(crate::tirs::Tirs), diffuser.run_if(crate::salle::en_jeu),
            (jeter.after(crate::tirs::Tirs), attraper.before(crate::tirs::Tirs)).run_if(crate::salle::en_jeu),
            (dire, subir, compter).after(crate::tirs::Tirs).before(crate::regles::Compte).run_if(crate::salle::en_jeu)))
        .add_client_message::<EvtMien>(Channel::Ordered).add_server_message::<EvtTous>(Channel::Ordered).add_server_message::<Points>(Channel::Ordered)
        .add_client_message::<LoinMien>(Channel::Ordered).add_server_message::<LoinTous>(Channel::Ordered)
        .add_systems(Update, (porter, prendre.before(crate::tirs::Tirs)).run_if(crate::salle::en_jeu));
    if crate::reglages::lire::<u8>("TOHU_SONDE") == Some(1) { app.add_systems(Update, sonde.run_if(crate::salle::en_jeu)); }
}

fn pose((b, v): (&Bot, Option<&Vie>)) -> Pose { Pose { k: b.sp as u8, x: b.x, y: b.y, gy: b.gy, z: b.z, yaw: b.face.unwrap_or(b.h), f: v.map_or(0, |v| v.abri as u8 | ((v.stun > 0.0) as u8) << 1) } }
fn en_ligne(s: &Option<Res<bevy_replicon_iroh::IrohServer>>, c: &Option<Res<bevy_replicon_iroh::IrohClient>>) -> bool { s.is_some() || c.is_some() }

// the cast just born: a guest's every body but its walker, the host's the guests' walkers
fn marquer(mut commands: Commands, choix: Res<Choix>, s: Option<Res<bevy_replicon_iroh::IrohServer>>, c: Option<Res<bevy_replicon_iroh::IrohClient>>, nes: Query<(Entity, &Bot), Added<Bot>>, mut recus: ResMut<Recus>) {
    if nes.is_empty() || !en_ligne(&s, &c) { return; }
    recus.0 = [None; 8];
    let autres: Vec<usize> = choix.joueurs.iter().filter(|j| j.id != choix.toi).filter_map(|j| j.pick).collect();
    for (e, b) in &nes {
        if if c.is_some() { choix.moi != Some(b.sp) } else { autres.contains(&b.sp) } { commands.entity(e).insert(Pantin::default()); }
    }
}

// our bodies, a guest's 30 a second, the host's 20 (each frame counts 50 ms at most, as the JS: a slow machine sends less)
fn diffuser(time: Res<Time<Real>>, mut acc: Local<f32>, s: Option<Res<bevy_replicon_iroh::IrohServer>>, c: Option<Res<bevy_replicon_iroh::IrohClient>>, recus: Res<Recus>,
    bots: Query<(&Bot, Option<&Vie>), Without<Pantin>>, mut mien: MessageWriter<Mien>, mut tous: MessageWriter<ToClients<Tous>>) {
    if !en_ligne(&s, &c) { return; }
    let every = if s.is_some() { 1.0 / 20.0 } else { 1.0 / 30.0 };
    *acc += time.delta_secs().min(0.05);
    if *acc < every { return; }
    *acc = (*acc - every).min(every);
    let t = time.elapsed_secs();
    if c.is_some() {
        if let Some(b) = bots.iter().find(|b| b.0.hors) { mien.write(Mien(t, pose(b))); }
    } else {
        let l: Vec<Pose> = bots.iter().map(pose).chain(recus.0.iter().flatten().copied()).collect();
        if !l.is_empty() { tous.write(ToClients { targets: SendTargets::All, message: Tous(t, l) }); }
    }
}

// the packets into the puppets' queues: the host takes from a guest only its own walker; out of order dropped
#[allow(clippy::too_many_arguments)]
fn recevoir(time: Res<Time<Real>>, choix: Res<Choix>, mut mien: MessageReader<FromClient<Mien>>, mut tous: MessageReader<Tous>, invites: Query<&Invite>, mut recus: ResMut<Recus>,
    mut pantins: Query<(&Bot, &mut Pantin)>, mut horloge: Local<HashMap<u32, f32>>, client: Option<Res<bevy_replicon_iroh::IrohClient>>) {
    let now = time.elapsed_secs();
    let mut arrive = |de: u32, t: f32, p: Pose, pantins: &mut Query<(&Bot, &mut Pantin)>| {
        let o = horloge.get(&de).map_or(now - t, |&o| (o + 0.00002).min(now - t)); // creeping up a little: a clock that drifts, a route that changed
        horloge.insert(de, o);
        let Some((_, mut q)) = pantins.iter_mut().find(|(b, _)| b.sp == p.k as usize) else { return };
        let t = t + o;
        if q.buf.last().is_some_and(|l| t <= l.0) { return; }
        q.buf.push((t, p));
        while q.buf.len() > 2 && q.buf[1].0 < now - DELAI - 1.0 { q.buf.remove(0); }
    };
    for m in mien.read() {
        let Some(id) = m.client_id.entity().and_then(|e| invites.get(e).ok()).map(|i| i.id) else { continue };
        let Mien(t, p) = m.message;
        if choix.joueurs.iter().find(|j| j.id == id).and_then(|j| j.pick) != Some(p.k as usize) || !p.x.is_finite() || !p.z.is_finite() { continue; } // a guest moves only its own body
        recus.0[p.k as usize] = Some(p);
        arrive(id, t, p, &mut pantins);
    }
    for Tous(t, l) in tous.read().filter(|_| client.is_some()) { // All reaches the host's own reader too
        for p in l.iter().filter(|p| (p.k as usize) < 8) { arrive(0, *t, *p, &mut pantins); }
    }
}

// each puppet where its owner had it DELAI ago, between the two packets round it; past the last one carried on 0.25 s at its speed, then held.
// Its life flagged its owner's each frame (a rebirth's Vie::new would forget it). shortcut: a heart taken here in that frame still heals it here
fn placer(time: Res<Time<Real>>, mut q: Query<(&mut Bot, &mut Pantin, Option<&mut crate::tirs::coups::Vie>)>) {
    let (now, dt) = (time.elapsed_secs(), time.delta_secs().max(1e-3));
    let t = now - DELAI;
    for (mut b, mut p, v) in &mut q {
        (b.cible, b.sees) = (None, false);
        let Some(s) = lire(&p.buf, t) else { if let Some(mut v) = v { v.pantin = true; } continue };
        if let Some(mut v) = v { (v.pantin, v.abri) = (true, s.f & 1 != 0); if s.f & 2 != 0 { v.stun = v.stun.max(0.1); } } // its stars, its bubble (bouclier/)
        let speed = (s.x - b.x).hypot(s.z - b.z) / dt;
        (b.x, b.y, b.gy, b.z, b.h, b.face) = (s.x, s.y, s.gy, s.z, s.yaw, None);
        p.v += (speed.min(12.0) - p.v) * (dt * 10.0).min(1.0); // smoothed: a frame between two packets moves it twice
        b.u += dt * (p.v / 2.5).max(1.0);
        b.gait = (p.v / 1.5).min(1.0);
    }
}

// TOHU_SONDE=1: every 2 s each body, where it is and whose (the network tests compare a puppet with its owner's body, vignette.js ?sonde)
fn sonde(time: Res<Time<Real>>, mut next: Local<f32>, bots: Query<(&Bot, Has<Pantin>, Option<&crate::tirs::coups::Vie>)>, vols: Query<&crate::tirs::Vole>, pantins: Query<(), With<Pantin>>, r: Option<Res<crate::regles::Regles>>) {
    if time.elapsed_secs() < *next { return; }
    *next = time.elapsed_secs() + 2.0;
    let l: Vec<String> = bots.iter().map(|(b, p, v)| format!("{}{} {:.1} {:.1} ♥{:.0}{}", b.sp, if p { "p" } else if b.hors { "m" } else { "" }, b.x, b.z, v.map_or(0.0, |v| v.life), if v.is_some_and(|v| v.dead.is_some()) { "†" } else if v.is_some_and(|v| v.abri) { "◯" } else if v.is_some_and(|v| v.stun > 0.0) { "★" } else { "" })).collect();
    let de_pantin = vols.iter().filter(|v| v.0.from.is_some_and(|e| pantins.contains(e))).count();
    info!("sonde : {} | tirs {} dont {} de pantins | points {:?}", l.join(" | "), vols.iter().count(), de_pantin, r.map(|r| r.points));
}

fn lire(b: &[(f32, Pose)], t: f32) -> Option<Pose> {
    let j = b.iter().position(|s| s.0 > t);
    Some(match j {
        Some(j) if j > 0 => {
            let ((ta, a), (tc, c)) = (b[j - 1], b[j]);
            let k = (t - ta) / (tc - ta);
            let m = |u: f32, v: f32| u + (v - u) * k;
            Pose { k: c.k, f: if k < 0.5 { a.f } else { c.f }, x: m(a.x, c.x), y: m(a.y, c.y), gy: m(a.gy, c.gy), z: m(a.z, c.z), yaw: a.yaw + ((c.yaw - a.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI) * k }
        }
        _ if j == Some(0) || b.len() < 2 => b.first()?.1,
        _ => {
            let ((ta, a), (tc, c)) = (b[b.len() - 2], b[b.len() - 1]);
            let e = (t - tc).min(0.25) / (tc - ta).max(1e-3);
            Pose { x: c.x + (c.x - a.x) * e, z: c.z + (c.z - a.z) * e, ..c }
        }
    })
}

// our bodies' throws of this frame (the shots just born, not a fake's, not a puppet's), one message a thrower; the walker's: from None
fn jeter(nes: Query<&crate::tirs::Vole, Added<crate::tirs::Vole>>, bots: Query<&Bot, Without<Pantin>>, me: Res<crate::marche::Moi>, s: Option<Res<bevy_replicon_iroh::IrohServer>>, c: Option<Res<bevy_replicon_iroh::IrohClient>>,
    mut mien: MessageWriter<JetMien>, mut tous: MessageWriter<ToClients<JetTous>>) {
    if nes.is_empty() || !en_ligne(&s, &c) { return; }
    let mut jets: Vec<Jet> = vec![];
    for v in &nes {
        let d = &v.0;
        if d.leurre { continue; }
        let Some(k) = (match d.from { None => me.corps.map(|c| c.sp), Some(e) => bots.get(e).ok().map(|b| b.sp) }) else { continue }; // a puppet's: not ours
        let shot = [d.p.x, d.p.y, d.p.z, d.v.x, d.v.y, d.v.z];
        match jets.iter_mut().find(|j| j.k == k as u8) { Some(j) => j.s.push(shot), None => jets.push(Jet { k: k as u8, s: vec![shot] }) }
    }
    for j in jets {
        if c.is_some() { if me.corps.is_some_and(|m| m.sp == j.k as usize) { mien.write(JetMien(j)); } } // a guest speaks only for its walker
        else { tous.write(ToClients { targets: SendTargets::All, message: JetTous(j) }); }
    }
}

// the others' throws, from their puppets here: the host takes a guest's own only and passes it on to the other guests
#[allow(clippy::too_many_arguments)]
fn attraper(mut commands: Commands, md: Res<crate::tirs::Modeles>, choix: Res<Choix>, mut mien: MessageReader<FromClient<JetMien>>, mut tous: MessageReader<JetTous>, invites: Query<&Invite>,
    pantins: Query<(Entity, &Bot), With<Pantin>>, client: Option<Res<bevy_replicon_iroh::IrohClient>>, mut relais: MessageWriter<ToClients<JetTous>>) {
    let mut lancer = |j: &Jet| {
        let Some((e, b)) = pantins.iter().find(|(_, b)| b.sp == j.k as usize) else { return };
        let ok: Vec<&[f32; 6]> = j.s.iter().take(12).filter(|a| a.iter().all(|x| x.is_finite() && x.abs() < 1e4)).collect();
        if let Some(a) = ok.first() { crate::sons::joue(format!("tir.{}", crate::regles::ESPECES[b.sp]), Some(Vec3::new(a[0], a[1], a[2]))); }
        for a in ok { crate::tirs::lance(&mut commands, &md, Some(b.sp), Some(e), Vec3::new(a[0], a[1], a[2]), vec![Vec3::new(a[3], a[4], a[5])], std::iter::empty()); }
    };
    for m in mien.read() {
        let Some(id) = m.client_id.entity().and_then(|e| invites.get(e).ok()).map(|i| i.id) else { continue };
        if choix.joueurs.iter().find(|p| p.id == id).and_then(|p| p.pick) != Some(m.message.0.k as usize) { continue; } // a guest throws only with its own body
        lancer(&m.message.0);
        relais.write(ToClients { targets: SendTargets::AllExcept(m.client_id), message: JetTous(m.message.0.clone()) });
    }
    for JetTous(j) in tous.read().filter(|_| client.is_some()) { lancer(j); }
}

use crate::tirs::coups::{self, Chute, Fait, Mal, Vie};
use crate::marche::sol::Fond;
const MAUX: [Mal; 6] = [Mal::Pierce, Mal::Cut, Mal::Melt, Mal::Freeze, Mal::Blunt, Mal::Shatter];
const FONDS: [Fond; 3] = [Fond::Lave, Fond::Eau, Fond::Vide];
fn sort(f: &Fait) -> Sort {
    match *f {
        Fait::Membre { k, how, all } => Sort::Membre { k: k as u8, how: how as u8, all },
        Fait::Mort(how) => Sort::Mort { how: how as u8, mort: 0 },
        Fait::Plonge(fond) => Sort::Plonge(fond as u8),
    }
}

// what befell our bodies this frame, before the rules take it: a guest's walker to the host, the host's bodies to all
fn dire(s: Option<Res<bevy_replicon_iroh::IrohServer>>, c: Option<Res<bevy_replicon_iroh::IrohClient>>, bots: Query<(&Bot, &Vie), Without<Pantin>>,
    mut mien: MessageWriter<EvtMien>, mut tous: MessageWriter<ToClients<EvtTous>>) {
    if !en_ligne(&s, &c) { return; }
    let l: Vec<Evt> = bots.iter().filter(|(b, _)| c.is_none() || b.hors).flat_map(|(b, v)| v.faits.iter().map(move |f| {
        let s = match sort(f) { Sort::Mort { how, .. } => Sort::Mort { how, mort: v.dead.map_or(0, |d| d.mort) }, s => s };
        Evt { sp: b.sp as u8, by: v.by.map(|k| k as u8), by_t: v.by_t, s }
    })).collect();
    if l.is_empty() { return; }
    if c.is_some() { mien.write(EvtMien(l)); } else { tous.write(ToClients { targets: SendTargets::All, message: EvtTous(l) }); }
}

// the others' bodies' fates befall their puppets here (the rules then count them): the host takes a guest's own walker's only and passes them on
#[allow(clippy::too_many_arguments)]
fn subir(choix: Res<Choix>, mut mien: MessageReader<FromClient<EvtMien>>, mut tous: MessageReader<EvtTous>, invites: Query<&Invite>, client: Option<Res<bevy_replicon_iroh::IrohClient>>,
    mut pantins: Query<(&Bot, &mut Vie), With<Pantin>>, mut relais: MessageWriter<ToClients<EvtTous>>) {
    let mut subit = |e: &Evt| {
        let Some((_, mut v)) = pantins.iter_mut().find(|(b, _)| b.sp == e.sp as usize) else { return };
        (v.by, v.by_t) = (e.by.map(|k| k as usize).filter(|&k| k < 8), e.by_t);
        match e.s {
            Sort::Membre { k, how, .. } => if let (Some(&how), true) = (MAUX.get(how as usize), (1..7).contains(&(k as usize))) && v.touchable(k as usize) && !v.bouts[k as usize].limp { coups::lose(&mut v, k as usize, how); },
            Sort::Mort { how, mort } => if let Some(&how) = MAUX.get(how as usize) && v.dead.is_none() {
                (v.life, v.dead) = (0.0, Some(Chute { t: 0.0, how, mort, fond: None }));
                v.faits.push(Fait::Mort(how));
            },
            Sort::Plonge(f) => if let Some(&fond) = FONDS.get(f as usize) && v.dead.is_none() {
                (v.life, v.dead) = (0.0, Some(Chute { t: 0.0, how: Mal::Pierce, mort: fond.mort(), fond: Some(fond) }));
                v.faits.push(Fait::Plonge(fond));
            },
        }
    };
    for m in mien.read() {
        let Some(id) = m.client_id.entity().and_then(|e| invites.get(e).ok()).map(|i| i.id) else { continue };
        let pick = choix.joueurs.iter().find(|p| p.id == id).and_then(|p| p.pick);
        let l: Vec<Evt> = m.message.0.iter().filter(|e| pick == Some(e.sp as usize)).take(16).copied().collect(); // a guest speaks only for its walker
        for e in &l { subit(e); }
        if !l.is_empty() { relais.write(ToClients { targets: SendTargets::AllExcept(m.client_id), message: EvtTous(l) }); }
    }
    for EvtTous(l) in tous.read().filter(|_| client.is_some()) { for e in l { subit(e); } }
}

// the rules: the host's score, clock and monuments every second (at once when it ends) over each guest's own count (the essences each machine sees
// a little apart); a guest's game ends with the host's
fn compter(time: Res<Time<Real>>, mut next: Local<f32>, s: Option<Res<bevy_replicon_iroh::IrohServer>>, c: Option<Res<bevy_replicon_iroh::IrohClient>>, mut r: Option<ResMut<crate::regles::Regles>>,
    mut tous: MessageWriter<ToClients<Points>>, mut recus: MessageReader<Points>, mut fini: Local<bool>) {
    let Some(r) = r.as_mut() else { return };
    if r.suit != c.is_some() { r.suit = c.is_some(); }
    let fin = r.fin.is_some() && !*fini;
    *fini = r.fin.is_some();
    if s.is_some() && (time.elapsed_secs() >= *next || fin) {
        *next = time.elapsed_secs() + 1.0;
        let fin = r.gagne.and_then(|z| crate::regles::EQUIPES.iter().position(|&e| e == z)).zip(r.final_).map(|(z, k)| (z as u8, k as u8));
        let anneaux = r.anneaux.iter().map(|m| (m.owner.map(|k| k as u8), m.by.map(|k| k as u8), m.prog, m.held)).collect();
        tous.write(ToClients { targets: SendTargets::All, message: Points { p: r.points, t: r.t, subite: r.subite, anneaux, fin } });
    }
    for m in recus.read() {
        if c.is_none() { continue; }
        let a: Vec<_> = m.anneaux.iter().map(|&(o, b, p, h)| (o.map(|k| k as usize).filter(|&k| k < 8), b.map(|k| k as usize).filter(|&k| k < 8), p, h)).collect();
        r.suivre(m.p, m.t, m.subite, &a, m.fin.map(|(z, k)| (z as usize, k as usize)));
    }
}

// what befell the puppets here only, to their owners: a guest's to the host, the host's to all (each guest takes its own walker's)
fn porter(s: Option<Res<bevy_replicon_iroh::IrohServer>>, c: Option<Res<bevy_replicon_iroh::IrohClient>>, mut q: Query<(&Bot, &mut Vie), With<Pantin>>,
    mut mien: MessageWriter<LoinMien>, mut tous: MessageWriter<ToClients<LoinTous>>) {
    let mut l = vec![];
    for (b, mut v) in &mut q { if !v.loin.is_empty() { l.extend(v.loin.drain(..).map(|x| (b.sp as u8, x))); } }
    if l.is_empty() || !en_ligne(&s, &c) { return; }
    if c.is_some() { mien.write(LoinMien(l)); } else { tous.write(ToClients { targets: SendTargets::All, message: LoinTous(l) }); }
}

// the blows on our bodies from elsewhere: a guest's on the host's taken, on another guest's passed on; the damage bounded (the guests' word)
#[allow(clippy::too_many_arguments)]
fn prendre(mut mien: MessageReader<FromClient<LoinMien>>, mut tous: MessageReader<LoinTous>, client: Option<Res<bevy_replicon_iroh::IrohClient>>, armes: Res<crate::tirs::Armes>,
    sol: Res<crate::marche::sol::Sol>, mut me: ResMut<crate::marche::Moi>, mut q: Query<(&mut Bot, &mut Vie, &mut crate::pouvoirs::Pouvoir), Without<Pantin>>, mut relais: MessageWriter<ToClients<LoinTous>>) {
    let mut ici: Vec<(u8, coups::Loin)> = vec![];
    for m in mien.read() {
        let (a, b): (Vec<_>, Vec<_>) = m.message.0.iter().take(32).cloned().partition(|(sp, _)| q.iter().any(|(b, ..)| b.sp == *sp as usize));
        ici.extend(a);
        if !b.is_empty() { relais.write(ToClients { targets: SendTargets::AllExcept(m.client_id), message: LoinTous(b) }); }
    }
    for LoinTous(l) in tous.read().filter(|_| client.is_some()) { ici.extend(l.iter().cloned()); }
    for (sp, x) in ici {
        let Some((mut b, mut v, mut p)) = q.iter_mut().find(|(b, ..)| b.sp == sp as usize) else { continue };
        if v.dead.is_some() { continue; }
        info!("réseau : {} subit {}", crate::regles::ESPECES[b.sp], match &x { coups::Loin::Coup { s, by, .. } => format!("un coup {} de {:?}", s.kind, by), coups::Loin::Sort { k, by } => format!("le sort {k} de {by}"), coups::Loin::Poser(_) => "un échange".into() });
        match x {
            coups::Loin::Coup { k, mut s, power, v: d, by, zone } => {
                let d = Vec3::from(d);
                if (k as usize) >= 7 || !d.is_finite() || !s.damage.is_finite() || !power.is_finite() { continue; }
                s.damage = s.damage.clamp(0.0, 200.0);
                crate::sons::joue(format!("touche.{}", s.kind), (!b.hors).then(|| Vec3::new(b.x, b.y + 1.0, b.z)));
                coups::blesser(&mut v, &armes.especes[b.sp], k as usize, &coups::Coup { s: &s, power: power.clamp(0.0, 3.0), v: d, by: by.map(|k| k as usize).filter(|&k| k < 8), zone });
                if b.hors { v.push = None; }
            }
            coups::Loin::Sort { k, by } => if let Some(&k) = crate::pouvoirs::KS.get(k as usize) && (by as usize) < 8 {
                crate::pouvoirs::subir(&b, &mut v, &mut p, k, by as usize, me.yaw, -0.6);
            },
            coups::Loin::Poser(to) => if to.iter().all(|x| x.is_finite() && x.abs() < 1e4) {
                if b.hors { me.poser(&sol, to[0], to[2], to[1]); } else { b.poser(&sol, to[0], to[2], to[1]); }
            },
        }
    }
}

/// a guest gone mid-game: its body the host's bot again (vignette.js quitteDe)
pub(super) fn rendre(commands: &mut Commands, sp: usize, pantins: &Query<(Entity, &Bot), With<Pantin>>, recus: &mut Recus) {
    recus.0[sp] = None;
    if let Some((e, _)) = pantins.iter().find(|(_, b)| b.sp == sp) { commands.entity(e).remove::<Pantin>(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    // between two packets: halfway; the heading the short way round; past the last, carried on at most 0.25 s; before the first, held there
    #[test]
    fn pantin_entre_deux() {
        let p = |x: f32, yaw: f32| Pose { k: 2, x, y: 0.0, gy: 0.0, z: 0.0, yaw, f: 0 };
        let b = [(1.0, p(0.0, 3.0)), (1.1, p(1.0, -3.0))];
        let m = lire(&b, 1.05).unwrap();
        assert!((m.x - 0.5).abs() < 1e-4);
        assert!((m.yaw.rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs() < 1e-3, "{}", m.yaw);
        assert!((lire(&b, 9.0).unwrap().x - 3.5).abs() < 1e-3);
        assert_eq!(lire(&b, 0.5).unwrap().x, 0.0);
        assert!(lire(&[], 1.0).is_none());
    }
}
