// The world in grey, what plays in colour (vignette.js grisZones / grisK): each one sees in colour where its team is at home (its home unless an enemy took
// its monument, and the regions its team took), Tohubourg always, the rest at 0.85 grey, 1.2 s to turn; all grey while the walker lies dead, a moment
// on a spell it takes (0.4 s, then 0.6 s back), half through the sudden death. Written in the weather's buffer (meteo.rs): monde.wesl greys by the
// fragment's 2 m cell, the sky and the water by the eye's region. Never the heroes, the effects, the monsters, the R weapons, the danger zones (MondeU.vif).
use super::materiaux::MeteoBuf;
use crate::{bots::Bot, marche::Moi, regles::{Regles, ZONES}, salle::Phase, tirs::coups::Vie};
use bevy::{prelude::*, render::storage::ShaderBuffer};
use std::sync::Mutex;

const NEUTRE: f32 = 0.85;
const REGIONS: [&str; 4] = ["desert", "froid", "campagne", "montagne"]; // the buffer's order (monde.wesl gris_case)
static FLASH: Mutex<Option<f32>> = Mutex::new(None);

/// all grey a moment: `hold` s, then back in 0.6 s (vignette.js grisFlash)
pub fn flash(hold: f32) { if let Ok(mut f) = FLASH.lock() { *f = Some(hold); } }

#[derive(Default)]
pub(super) struct Gris { z: [f32; 4], eye: f32, t: f32, hold: f32, mort: bool, subite: bool, ecrit: [f32; 6] }

#[allow(clippy::too_many_arguments)]
pub(super) fn griser(time: Res<Time>, me: Option<Res<Moi>>, r: Option<Res<Regles>>, phase: Option<Res<State<Phase>>>, bots: Query<(&Bot, &Vie)>, buf: Res<MeteoBuf>, mut buffers: ResMut<Assets<ShaderBuffer>>, mut clear: ResMut<ClearColor>, meteo: Res<super::meteo::Meteo>, mut g: Local<Gris>) {
    let Some(me) = me else { let h = meteo.horizon(); clear.0 = Color::linear_rgb(h.x, h.y, h.z); return }; // the world alone (no TOHU_JEU): in colour
    let dt = time.delta_secs().min(0.1);
    if g.t == 0.0 && g.hold == 0.0 { g.t = 9.0; } // the first frame: no flash
    if let Some(h) = FLASH.lock().ok().and_then(|mut f| f.take()) { (g.t, g.hold) = (0.0, h); }
    let jeu = phase.is_none_or(|p| *p.get() != Phase::Salle); // the room's flight in colour
    let moi = me.corps.map(|c| c.sp);
    let mort = moi.is_some_and(|sp| bots.iter().any(|(b, v)| b.hors && b.sp == sp && v.dead.is_some()));
    if g.mort && !mort { (g.t, g.hold) = (0.0, 0.0); } // reborn: the colour back in 0.6 s
    g.mort = mort;
    let subite = r.as_ref().is_some_and(|r| r.subite);
    if subite && !g.subite { (g.t, g.hold) = (0.0, 1.5); }
    g.subite = subite;
    for (k, z) in REGIONS.iter().enumerate() {
        let ours = moi.is_some_and(|sp| r.as_ref().and_then(|r| r.anneaux.iter().find(|m| m.zone == *z)).and_then(|m| m.owner).map_or(ZONES[sp] == *z, |o| ZONES[o] == ZONES[sp]));
        let want = if jeu && moi.is_some() && r.as_ref().is_some_and(|r| r.anneaux.iter().any(|m| m.zone == *z)) && !ours { NEUTRE } else { 0.0 };
        g.z[k] += (want - g.z[k]).clamp(-dt / 1.2, dt / 1.2);
    }
    let ici = super::meteo::zone(me.x, me.z).and_then(|i| REGIONS.iter().position(|z| *z == super::meteo::NOMS[i])).map_or(0.0, |k| g.z[k]);
    g.eye += (ici - g.eye) * (dt * 2.0).min(1.0);
    g.t += dt;
    let flash = if g.t < g.hold { 1.0 } else { 1.0 - (g.t - g.hold) / 0.6 };
    let k = [if subite { 0.5 } else { 0.0 }, if mort { 1.0 } else { 0.0 }, flash].into_iter().fold(0.0f32, f32::max);
    let v = if crate::reglages::lire::<u8>("TOHU_GRIS") == Some(0) { [0.0; 6] } else { [g.z[0], g.z[1], g.z[2], g.z[3], k, g.eye] }; // TOHU_GRIS=0: all in colour, to measure
    { // the horizon, the clear colour (meteo.rs), greyed as the sky
        let h = meteo.horizon();
        let s = Srgba::from(LinearRgba::rgb(h.x, h.y, h.z));
        let l = 0.2126 * s.red + 0.7152 * s.green + 0.0722 * s.blue;
        let gk = k.max(g.eye);
        let c = Color::Srgba(Srgba::rgb(s.red + (l - s.red) * gk, s.green + (l - s.green) * gk, s.blue + (l - s.blue) * gk));
        if clear.0 != c { clear.0 = c; }
    }
    if v.iter().zip(g.ecrit).all(|(a, b)| (a - b).abs() < 1e-3) { return; } // unchanged: the buffer left alone
    g.ecrit = v;
    if let Some(mut b) = buffers.get_mut(&buf.0) && let Some(m) = b.cast_slice_mut::<[f32; 4]>() {
        m[4] = [v[0], v[1], v[2], v[3]];
        m[5] = [v[4], v[5], 0.0, 0.0];
    }
}
