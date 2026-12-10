// Lot 2, the heroes: jeu/heros.js's bodies, ray-marched in one fragment shader per species (living / dying), converted by outils/heros-wgsl.py.
// Each hero is drawn on a box round its balls (its back faces: it still draws with the eye inside), the shader writing its own depth.
// heros/rejeu.rs sets them up from a JS frame (TOHU_HEROS), heros/jeu.rs in the game (the walker's paws, the bots' bodies, lot 3); each frame the eye, the screen, the depth and the poses (pose.rs) are Bevy's.
pub mod ames;
pub mod blessures;
mod materiau;
mod morts;
mod ombres;
mod pattes;
mod poupee;
pub use poupee::Poupee;
mod jeu;
pub use jeu::actif as jeu_actif;
pub use jeu::incarner;
#[cfg(test)]
pub use jeu::incarne;
pub mod pose;

use bevy::{
    prelude::*,
    render::storage::ShaderBuffer,
};
use blessures::MAXHIT;
use materiau::{Disposition, Heros};
use pose::{pose, uniformes, Espece};
#[derive(Resource)]
struct Lay(Disposition);
// a hero drawn: its buffer, the JS frame's bytes the eye and the pose are written over; its species, time, place, legs, its death
#[derive(Component)]
struct Corps { u: Handle<ShaderBuffer>, base: Vec<u8>, sp: usize, t: f32, gait: f32, g: Mat4, legs: [bool; 2], mort: Option<morts::Mort>, pieces: [Mat4; 6], cache: bool, plaie: Plaie } // gait: 0 standing … 1 walking; cache: out of the world
// its wounds in the game (heros/jeu.rs from tirs/coups.rs): its pieces as they leave them, the pieces lost, its hits' rows (neuf: to send), how many changes seen
#[derive(Default)]
struct Plaie { vif: Option<[Mat4; 6]>, lost: u32, rangs: Option<blessures::Rangs>, neuf: bool, n: u32, mats: Option<[Handle<materiau::Heros>; 2]>, vols: Vec<(usize, Mat4)>, ame: bool, teinte: Option<[[f32; 4]; 6]> } // mats: living, dying (the game swaps them); vols: its cut pieces flying and lying, in the world; ame: this death's essence born
// an essence drawn on its own (its species' dying shader, no body), unless its species is dying: that hero's pass draws it, as heros.js
#[derive(Component)]
pub struct Essence { pub a: ames::Ame, u: Handle<ShaderBuffer>, base: Vec<u8>, pub jeu: bool } // jeu: the game's (heros/jeu.rs keeps its clock), else the studio's
// one of the walker's paws in the eye (slot j), in its species' living shader, seen by its bake alone (pattes.rs); the JS's sun
#[derive(Component)]
struct Vue1 { p: pattes::Pattes, j: usize, sun: Vec3, u: Handle<ShaderBuffer>, base: Vec<u8>, moignon: u32 } // moignon: its arm lost (Vie::lost's bits): its stump in the eye, always cut there (corps.js c = 1)
#[derive(Resource)]
pub(crate) struct Especes(pub(crate) Vec<Espece>);
// the assets a hero is made of
#[derive(bevy::ecs::system::SystemParam)]
pub struct Fabrique<'w> { meshes: ResMut<'w, Assets<Mesh>>, mats: ResMut<'w, Assets<Heros>>, images: ResMut<'w, Assets<Image>>, buffers: ResMut<'w, Assets<ShaderBuffer>>, affiches: ResMut<'w, Assets<pattes::Affiche>> }
// what every hero's material shares: the box, the empty shadow map and SDF, the hits' texture
#[derive(Resource, Clone)]
pub struct Outils { cube: Handle<Mesh>, sm: Handle<Image>, ht: Handle<Image>, sdf: Handle<Image> }
// TOHU_FIGE: the clocks held at the JS frame's (its time), to compare pictures
#[derive(Resource)]
struct Fige(Option<f32>);

pub struct HerosPlugin;
impl Plugin for HerosPlugin {
    fn build(&self, app: &mut App) {
        if !jeu::actif() { return; }
        pattes::brancher(app);
        jeu::brancher(app);
        app.add_plugins(MaterialPlugin::<Heros>::default())
            .add_systems(PostUpdate, (pattes::bras, pattes::cuire, dessiner, ombres::placer).chain().after(TransformSystems::Propagate));
    }
}

// every frame, written in place (the buffer stays, nothing re-specialised): the eye, the screen and the depth's near plane, Bevy's; each hero's pose or death, and its box round its balls.
// The blood pools all go to the first dying hero's pass (heros.js: the first dying pass draws them), its box round them too.
fn dessiner(lay: Res<Lay>, esp: Res<Especes>, fige: Res<Fige>, time: Res<Time>, mut buffers: ResMut<Assets<ShaderBuffer>>, outils: Option<Res<Outils>>, mut images: ResMut<Assets<Image>>, cam: Query<(&GlobalTransform, &Camera, &Projection), With<crate::camera::Oeil>>, mut corps: Query<(&mut Corps, &mut Transform, Option<&poupee::Regard>)>, mut ames: Query<(&mut Essence, &mut Transform), Without<Corps>>, mut vue1: Query<(&Vue1, &pattes::Cuisson, &mut Transform), (Without<Corps>, Without<Essence>)>) {
    let Ok((t, c, Projection::Perspective(p))) = cam.single() else { return };
    let Some(r) = c.physical_target_size() else { return };
    let m = Mat3::from_quat(t.rotation());
    let (now, dt) = match fige.0 { Some(t) => (t, 0.0), None => (time.elapsed_secs(), time.delta_secs()) };
    let live = corps.iter().filter(|(k, _, regard)| k.mort.is_none() && regard.is_none()).fold(0, |a, (k, ..)| a | 1 << k.sp); // the walker dead: its species dying (its paws hidden, theirs alone live); never the doll's, alive the walker's species: its corpse masked out, unseen
    let mut dying: Vec<_> = corps.iter().filter_map(|(k, ..)| k.mort.as_ref().map(|m| (k.sp, m.clone()))).collect();
    dying.sort_by_key(|d| d.0);
    for (_, m) in &mut dying { advance(m, dt); }
    let pools: Vec<_> = dying.iter().flat_map(|(_, m)| morts::flaques(m)).take(12).collect(); // shortcut: 12 stains at most, as the JS
    let owner = dying.first().map(|d| d.0);
    let mut feux = [None; 8];
    for (mut e, _) in &mut ames { if !e.jeu { ames::avancer(&mut e.a, dt); } feux[e.a.sp] = ames::feu(&e.a, now); }
    let eye = t.translation();
    // what every pass shares: the screen, the eye, the clock
    let commun = |d: &mut [u8], live: u32| {
        lay.0.put(d, "R", 0, &[r.x as f32, r.y as f32]);
        lay.0.put(d, "eye", 0, &eye.to_array());
        lay.0.put(d, "cam", 0, &m.to_cols_array());
        lay.0.put(d, "fov", 0, &[(p.fov / 2.0).tan()]);
        lay.0.put(d, "CN", 0, &[p.near]);
        lay.0.put(d, "T", 0, &[now]);
        lay.0.put(d, "LIVE", 0, &[live as f32]);
    };
    let fire = |d: &mut [u8], sp: usize, f: Option<ames::Feu>| {
        lay.0.put(d, "FH", sp * 4, &f.map_or([0.0; 4], |f| f.fh));
        lay.0.put(d, "FW", sp * 4, &f.map_or([0.0; 4], |f| f.fw));
    };
    for (e, mut boite) in &mut ames {
        let sp = e.a.sp;
        let f = feux[sp].filter(|_| !dying.iter().any(|d| d.0 == sp));
        *boite = aabb(&f.map_or(vec![], |f| ames::boules(&f, eye)));
        let Some(mut b) = buffers.get_mut(&e.u) else { continue };
        let Some(d) = b.cast_slice_mut::<u8>() else { continue };
        d.copy_from_slice(&e.base);
        commun(d, 255); // no body: only its fire
        lay.0.put(d, "HB", sp * 16, &[0.0; 16]);
        lay.0.put(d, "npud", 0, &[0.0]);
        fire(d, sp, f);
    }
    for (v, cu, mut boite) in &mut vue1 {
        let sp = v.p.sp;
        let sl = &v.p.slots[v.j];
        let key = cu.en_cours().unwrap_or((pattes::T, 0)); // the pose its camera bakes this frame (pattes.rs cuire)
        let (pose, pc) = (pattes::poser(&v.p, sl, now, v.p.corps.u, &pattes::cuit(key)), pattes::piece(sl, key));
        let q = pattes::fpv(&v.p, &esp.0[sp], t.to_matrix(), (p.fov / 2.0).tan(), p.aspect_ratio, p.near, &[(sl, pc, pose)]);
        *boite = aabb(&q.hb.chunks(4).filter(|b| b[3] > 0.0).map(|b| (Vec3::new(b[0], b[1], b[2]), b[3])).collect::<Vec<_>>());
        let Some(mut b) = buffers.get_mut(&v.u) else { continue };
        let Some(d) = b.cast_slice_mut::<u8>() else { continue };
        d.copy_from_slice(&v.base);
        commun(d, live | 1 << sp);
        for (pc, r) in &q.f { lay.0.put(d, "F", sp * 72 + pc * 12, r); }
        lay.0.put(d, "HB", sp * 16, &q.hb);
        lay.0.put(d, "fly", sp, &[(q.fly | if v.moignon != 0 { 1 << (8 + pc) } else { 0 }) as f32]); // 8 + pc: a lost arm, its stump (heros.js)
        lay.0.put(d, "R", 0, &pattes::demi(r).as_vec2().to_array()); // its bake's picture, half the screen
        lay.0.put(d, "FPW", 0, &[v.p.wk]);
        lay.0.put(d, "SUN", 0, &(t.rotation() * v.sun).to_array()); // as facing north, whichever way the eye looks (the bake stays)
        lay.0.put(d, "ua", sp, &[now]);
    }
    for (mut k, mut boite, regard) in &mut corps {
        if k.cache { *boite = aabb(&[]); continue; }
        let e = &esp.0[k.sp];
        let (sp, g) = (k.sp, k.g);
        let pieces = k.plaie.vif.unwrap_or_else(|| pose(&e.at, k.t, k.gait, k.legs));
        k.pieces = pieces;
        let mut q = uniformes(e, k.g, &pieces);
        let lost = k.plaie.lost;
        if let Some(mo) = &mut k.mort { advance(mo, dt); morts::uniformes(sp, e, g, &pieces, mo, lost, &mut q); } else { k.t += dt; }
        let mut fly = 0;
        if let Some(gb) = &e.morts && !k.plaie.vols.is_empty() { // heros.js flyA: its flung pieces, their frames in F, a ball each (four balls at most, the rest hulled into the last)
            let gi = g.inverse();
            let mut wb: Vec<(Vec3, f32)> = q.hb.chunks(4).filter(|b| b[3] > 0.0).map(|b| (Vec3::new(b[0], b[1], b[2]), b[3])).collect();
            for &(pc, w) in &k.plaie.vols {
                let mut m = (gi * w).inverse();
                if pc == 4 { m = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)) * m; }
                q.f[pc * 12..][..12].copy_from_slice(&pose::rows(m));
                fly |= 1 << pc;
                wb.push((w.w_axis.truncate(), (gb.ar[pc] + 0.3) * e.s));
            }
            if wb.len() > 4 { let h = blessures::hull(&wb[3..]); wb.truncate(3); wb.push(h); }
            q.hb = [0.0; 16];
            for (j, (c, r)) in wb.iter().enumerate() { q.hb[j * 4..][..4].copy_from_slice(&[c.x, c.y, c.z, *r]); }
        }
        if std::mem::take(&mut k.plaie.neuf) && let (Some(r), Some(o)) = (&k.plaie.rangs, &outils) && let Some(mut img) = images.get_mut(&o.ht) && let Some(px) = img.data.as_mut() {
            px[sp * MAXHIT * 48..][..MAXHIT * 48].copy_from_slice(&r.ht.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>()); // its species' row of the hits' texture
        }
        // the box: round its balls (and the pools it draws)
        let mut bs: Vec<(Vec3, f32)> = q.hb.chunks(4).filter(|b| b[3] > 0.0).map(|b| (Vec3::new(b[0], b[1], b[2]), b[3])).collect();
        if owner == Some(sp) { bs.extend(pools.iter().map(|(a, _)| (Vec3::new(a[0], a[1], a[2]), a[3] * 1.5 + 0.05))); }
        let f = feux[sp].filter(|_| k.mort.is_some()); // its essence's fire, the dying's pass draws it
        if let Some(f) = &f { bs.extend(ames::boules(f, eye)); }
        *boite = aabb(&bs);
        let Some(mut b) = buffers.get_mut(&k.u) else { continue };
        let Some(d) = b.cast_slice_mut::<u8>() else { continue };
        d.copy_from_slice(&k.base);
        commun(d, if regard.is_some() { live | 1 << sp } else { live }); // the doll lives on, its own pass
        if let Some(g) = regard { // the doll's: traced from its own camera, into its own picture
            lay.0.put(d, "R", 0, &poupee::TAILLE.as_vec2().to_array());
            lay.0.put(d, "eye", 0, &g.eye.to_array());
            lay.0.put(d, "cam", 0, &g.cam.to_cols_array());
            lay.0.put(d, "fov", 0, &[g.fov]);
            lay.0.put(d, "CN", 0, &[g.near]);
            if let Some(t) = &k.plaie.teinte { lay.0.put(d, "TP", sp * 24, t.as_flattened()); }
        }
        lay.0.put(d, "F", sp * 72, &q.f);
        lay.0.put(d, "HM", sp * 12, &q.hm);
        lay.0.put(d, "HB", sp * 16, &q.hb);
        lay.0.put(d, "ua", sp, &[now]);
        lay.0.put(d, "lost", sp, &[lost as f32]);
        lay.0.put(d, "fly", sp, &[fly as f32]);
        if let Some(r) = &k.plaie.rangs {
            lay.0.put(d, "hR", sp * 6, &r.hr.map(|x| x as f32));
            lay.0.put(d, "HS", sp * 24, &r.hs);
            lay.0.put(d, "hN", sp, &[r.hn as f32]);
        }
        if let (Some(mo), Some(gb)) = (&k.mort, &e.morts) {
            lay.0.put(d, "die", sp * 4, &morts::die(gb, mo));
            lay.0.put(d, "BT", sp * 24, &mo.bt.as_ref().map_or([0.0; 24], |bt| std::array::from_fn(|i| bt[i / 4][i % 4])));
            lay.0.put(d, "KD", sp * 3, &[0.0; 3]); // shortcut: no killer yet (the eyes left behind follow it), lot 4
            let n = if owner == Some(sp) { pools.len() } else { 0 };
            lay.0.put(d, "pud", 0, &pools.iter().flat_map(|(a, _)| *a).collect::<Vec<_>>());
            lay.0.put(d, "pq", 0, &pools.iter().flat_map(|(_, b)| *b).collect::<Vec<_>>());
            lay.0.put(d, "npud", 0, &[n as f32]);
            fire(d, sp, f);
        }
    }
}
// a box round some balls (none: drawn nowhere)
fn aabb(bs: &[(Vec3, f32)]) -> Transform {
    if bs.is_empty() { return Transform::from_scale(Vec3::ZERO); }
    let lo = bs.iter().fold(Vec3::INFINITY, |a, (c, r)| a.min(c - *r));
    let hi = bs.iter().fold(Vec3::NEG_INFINITY, |a, (c, r)| a.max(c + *r));
    Transform::from_translation((lo + hi) / 2.0).with_scale((hi - lo) / 2.0)
}
// a death's clock, as the debug studio plays them: on to the end of its burning and a little after, then again
fn advance(m: &mut morts::Mort, dt: f32) { m.t = (m.t + dt) % (m.still + 1.6); }
