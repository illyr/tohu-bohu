// Lot 6c3: the world online, the host's (net.js world events). The danger zones are called by the host alone, each machine floods and
// strikes its own bodies; the orb (lying, carried, back later) and the monsters' fury are the host's, a guest's monster strikes its own
// walker from it; a heart or a boon is taken by the owner of the body walking on it, told to all (the spot away, the boon on that puppet).
// shortcut: the icicles, the gusts and the essences stay each machine's (its own walker, the host's score wins); the traps are sown on
// every machine from the carrier's puppet, a little apart
use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon_iroh::{IrohClient, IrohServer};
use serde::{Deserialize, Serialize};
use crate::bonus::{Bonus, Corps, Don};
use crate::bots::Bot;
use crate::dangers::zones::Risques;
use crate::monstres::{Monstres, Orbe};
use crate::salle::Choix;
use crate::tirs::coups::Vie;
use super::{jeu::Pantin, Invite};

/// the host's world, 4 times a second: the orb (0 waiting s, 1 lying, 2 carried by k), where it lies, the fury (monster, zone, by, clock)
#[derive(Message, Serialize, Deserialize)]
struct Etat { orbe: (u8, f32), at: [f32; 3], fureur: Option<(u8, String, u8, f32)> }
/// the danger zones the host calls (zone, seed)
#[derive(Message, Serialize, Deserialize)]
struct Lances(Vec<(u16, i32)>);
/// hearts (true) and boons taken: spot, by
#[derive(Message, Serialize, Deserialize)]
struct PrisMien(Vec<(bool, u16, u8)>);
#[derive(Message, Serialize, Deserialize)]
struct PrisTous(Vec<(bool, u16, u8)>);

pub(super) fn brancher(app: &mut App) {
    app.add_server_message::<Etat>(Channel::Ordered).add_server_message::<Lances>(Channel::Ordered)
        .add_client_message::<PrisMien>(Channel::Ordered).add_server_message::<PrisTous>(Channel::Ordered)
        .add_systems(Update, (dangers, monstres, bonus).run_if(crate::salle::en_jeu));
}

fn dangers(s: Option<Res<IrohServer>>, c: Option<Res<IrohClient>>, r: Option<ResMut<Risques>>, mut tous: MessageWriter<ToClients<Lances>>, mut recus: MessageReader<Lances>) {
    let Some(mut r) = r else { return };
    if r.suit != c.is_some() { r.suit = c.is_some(); }
    if c.is_some() { for Lances(l) in recus.read() { for &(i, s) in l { r.lancer(i as usize, s); } } }
    let l: Vec<(u16, i32)> = r.lances.drain(..).map(|(i, s)| (i as u16, s)).collect();
    if s.is_some() && !l.is_empty() { tous.write(ToClients { targets: SendTargets::All, message: Lances(l) }); }
}

fn monstres(time: Res<Time<Real>>, mut next: Local<f32>, s: Option<Res<IrohServer>>, c: Option<Res<IrohClient>>, mo: Option<ResMut<Monstres>>,
    mut tous: MessageWriter<ToClients<Etat>>, mut recus: MessageReader<Etat>) {
    let Some(mut mo) = mo else { return };
    if mo.suit != c.is_some() { mo.suit = c.is_some(); }
    if s.is_some() && time.elapsed_secs() >= *next {
        *next = time.elapsed_secs() + 0.25;
        let orbe = match mo.orbe { Orbe::Attend(t) => (0, t), Orbe::Libre => (1, 0.0), Orbe::Portee(k) => (2, k as f32) };
        let fureur = mo.fureur.as_ref().map(|f| (f.bete as u8, f.zone.clone(), f.par as u8, f.t));
        tous.write(ToClients { targets: SendTargets::All, message: Etat { orbe, at: mo.at.to_array(), fureur } });
    }
    if c.is_none() { return; }
    for e in recus.read() {
        let orbe = match e.orbe { (1, _) => Orbe::Libre, (2, k) if (k as usize) < 8 => Orbe::Portee(k as usize), (_, t) => Orbe::Attend(t) };
        mo.suivre(orbe, Vec3::from(e.at), e.fureur.clone().map(|(b, z, p, t)| (b as usize, z, p as usize, t)));
    }
}

#[allow(clippy::too_many_arguments)]
fn bonus(s: Option<Res<IrohServer>>, c: Option<Res<IrohClient>>, b: Option<ResMut<Bonus>>, choix: Res<Choix>, invites: Query<&Invite>, armes: Res<crate::tirs::Armes>, gabs: Res<crate::tirs::Gabs>,
    mut pantins: Query<(&Bot, &mut Vie, &mut Don), With<Pantin>>, mut mien: MessageWriter<PrisMien>, mut tous: MessageWriter<ToClients<PrisTous>>, mut de: MessageReader<FromClient<PrisMien>>, mut recus: MessageReader<PrisTous>) {
    let Some(mut b) = b else { return };
    let l: Vec<(bool, u16, u8)> = b.pris.drain(..).map(|(h, i, sp)| (h, i as u16, sp as u8)).collect();
    if s.is_none() && c.is_none() { return; }
    if !l.is_empty() { if c.is_some() { mien.write(PrisMien(l)); } else { tous.write(ToClients { targets: SendTargets::All, message: PrisTous(l) }); } }
    let mut prise = |&(h, i, sp): &(bool, u16, u8)| {
        let c = pantins.iter_mut().find(|(o, _, _)| o.sp == sp as usize).map(|(o, v, d)| Corps { sp: o.sp, p: Vec3::new(o.x, o.gy, o.z), v: v.into_inner(), d: d.into_inner() });
        b.prise(h, i as usize, c, &armes, &gabs.0);
    };
    for m in de.read() {
        let Some(id) = m.client_id.entity().and_then(|e| invites.get(e).ok()).map(|i| i.id) else { continue };
        let pick = choix.joueurs.iter().find(|p| p.id == id).and_then(|p| p.pick);
        let l: Vec<_> = m.message.0.iter().filter(|p| pick == Some(p.2 as usize)).take(4).copied().collect(); // a guest takes only for its walker
        for p in &l { prise(p); }
        if !l.is_empty() { tous.write(ToClients { targets: SendTargets::AllExcept(m.client_id), message: PrisTous(l) }); }
    }
    for PrisTous(l) in recus.read().filter(|_| c.is_some()) { for p in l { prise(p); } }
}
