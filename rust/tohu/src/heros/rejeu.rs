// One frame of the JS game replayed (TOHU_HEROS=<folder of outils/exporter-heros.mjs>): the eye where the JS one stood, the dummies where they were,
// the JS frame's uniforms as the base each hero's buffer starts from.
use bevy::{
    asset::RenderAssetUsages,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        storage::ShaderBuffer,
    },
};
use serde::Deserialize;
use std::collections::HashMap;
use super::{ames::Ame, blessures::{rangs, toucher, Touche, MAXHIT}, materiau::*, morts::Mort, pose::{pose, Espece}, Corps, Especes, Essence, Fige, Lay};

#[derive(Deserialize)]
pub struct Passe { pub dead: u8, pub sp: u8, pub u: HashMap<String, Vec<f32>> }
#[derive(Deserialize)]
#[allow(dead_code)] // the JS's, for the tests
pub struct Touches { pub w: u32, pub h: u32, pub data: Vec<f32> }
#[derive(Deserialize)]
pub struct Image1 { pub passes: Vec<Passe>, #[allow(dead_code)] pub ht: Option<Touches>, #[serde(default)] pub t: f32 }
#[derive(Deserialize, Clone)]
pub struct Mannequin { pub sp: usize, pub u: f32, pub pos: [f32; 3], pub rot: [f32; 3], pub scale: [f32; 3], pub legs: [bool; 2], #[serde(default)] pub marques: Vec<Marque>, #[allow(dead_code)] #[serde(default)] pub hits: Vec<Touche>, #[serde(default)] pub mort: Option<Mort> }
// a wound the exporter dealt: on which piece, its marks, where in the world and along what
#[derive(Deserialize, Clone)]
pub struct Marque { pub pc: usize, pub ks: Vec<u8>, pub at: [f32; 3], pub dir: [f32; 3] }
#[derive(Deserialize)]
pub struct Rig { pub especes: Vec<Espece>, pub corps: Vec<Mannequin>, #[serde(default)] pub ames: Vec<Ame>, #[serde(default)] pub pattes: Option<super::pattes::Pattes> }
impl Mannequin {
    // its place in the world (three's b.g: Euler XYZ)
    pub fn g(&self) -> Mat4 { Mat4::from_scale_rotation_translation(Vec3::from(self.scale), Quat::from_rotation_x(self.rot[0]) * Quat::from_rotation_y(self.rot[1]) * Quat::from_rotation_z(self.rot[2]), Vec3::from(self.pos)) }
    // the exporter's wounds dealt again, on the pose it stood in (t0 long ago: settled)
    pub fn touches(&self, e: &Espece) -> Vec<Touche> {
        let pieces = pose(&e.at, self.u, 0.0, self.legs);
        let mut hits = vec![];
        for (n, m) in self.marques.iter().enumerate() { toucher(&mut hits, self.g() * pieces[m.pc], m.pc, &m.ks, Vec3::from(m.at), Vec3::from(m.dir), -100.0, e.torso_w, n as f32 * 0.37 % 1.0); }
        hits
    }
}
fn json<T: serde::de::DeserializeOwned>(path: &str) -> T { serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path} : {e}"))).unwrap_or_else(|e| panic!("{path} : {e}")) }

pub fn rejouer(mut commands: Commands, assets: Res<AssetServer>, mut a: super::Fabrique, mut std_mats: ResMut<Assets<StandardMaterial>>, windows: Query<&Window>, mut cam: Query<(Entity, &mut Transform, &mut Projection), With<crate::camera::Oeil>>) {
    let dir = std::env::var("TOHU_HEROS").unwrap();
    let lay: Disposition = json(&format!("{}/heros/disposition.json", crate::ASSETS));
    let img: Image1 = json(&format!("{dir}/image.json"));
    let rig: Rig = json(&format!("{dir}/rig.json"));
    let _ = SHADERS.set((0..16).map(|v| assets.load(format!("heros/heros-dead{}-sp{}.wesl", v / 8, v % 8))).collect());
    let tex = |images: &mut Assets<Image>, w: u32, h: u32, d: u32, dim, fmt, px: &[u8]| images.add(Image::new_fill(Extent3d { width: w, height: h, depth_or_array_layers: d }, dim, px, fmt, RenderAssetUsages::RENDER_WORLD));
    let sm = tex(&mut a.images, 1, 1, 1, TextureDimension::D2, TextureFormat::Rgba32Float, &[0; 16]);
    let sdf = tex(&mut a.images, 1, 1, 1, TextureDimension::D3, TextureFormat::R16Float, &[0; 2]);
    // the wounds: a row of the hits' texture per species (the shader's HI), and each hero's ranges and balls in its buffer
    let mut rows = vec![0f32; MAXHIT * 12 * 8];
    let wounds: Vec<_> = rig.corps.iter().map(|c| { let r = rangs(&c.touches(&rig.especes[c.sp])); rows[c.sp * MAXHIT * 12..][..MAXHIT * 12].copy_from_slice(&r.ht); r }).collect();
    let ht = a.images.add(Image::new(Extent3d { width: MAXHIT as u32 * 3, height: 8, depth_or_array_layers: 1 }, TextureDimension::D2, rows.iter().flat_map(|x| x.to_le_bytes()).collect(), TextureFormat::Rgba32Float, RenderAssetUsages::RENDER_WORLD));
    let cube = a.meshes.add(Cuboid::new(2.0, 2.0, 2.0));
    let formes: Vec<_> = rig.especes.iter().map(|e| super::ombres::formes(&mut a.meshes, &e.ombre)).collect(); // their shadows
    let gris = std_mats.add(StandardMaterial::default());
    let mut last = HashMap::new(); // the capture holds a frame or two: each pass's last
    for p in &img.passes { last.insert(p.dead * 8 + p.sp, p); }
    let sans = std::env::var("TOHU_SANS").unwrap_or_default(); // TOHU_SANS=heros,pattes: these left out, to measure what they cost
    for (m, w) in rig.corps.iter().zip(&wounds).filter(|_| !sans.contains("heros")) {
        let v = if m.mort.is_some() { 8 } else { 0 } + m.sp as u8; // its shader: the living or the dying one of its species
        let Some(p) = last.get(&v).copied().or(img.passes.last()) else { continue };
        let mut base = vec![0u8; lay.size];
        for (k, x) in &p.u { lay.put(&mut base, k, 0, x); }
        lay.put(&mut base, "hR", m.sp * 6, &w.hr.map(|x| x as f32));
        lay.put(&mut base, "HS", m.sp * 24, &w.hs);
        lay.put(&mut base, "hN", m.sp, &[w.hn as f32]);
        let u = a.buffers.add(ShaderBuffer::new(base.clone(), RenderAssetUsages::default()));
        let c = commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(a.mats.add(Heros { u: u.clone(), sm: sm.clone(), ht: ht.clone(), sdf: sdf.clone(), v })),
            Transform::default(), // round its ball, each frame
            NotShadowCaster, NotShadowReceiver,
            Corps { u, base, sp: m.sp, t: m.u, gait: crate::reglages::lire("TOHU_ALLURE").unwrap_or(0.0), g: m.g(), legs: m.legs, mort: m.mort.clone(), pieces: [Mat4::IDENTITY; 6], cache: false, plaie: default() }, // TOHU_ALLURE: 0 standing … 1 walking on the spot
        )).id();
        super::ombres::semer(&mut commands, c, &formes[m.sp], &gris);
    }
    // the essences, each on its own box (its species' dying shader; its owner's pass draws it while that one is dying)
    for am in &rig.ames {
        let v = 8 + am.sp as u8;
        let Some(p) = last.get(&v).copied().or(img.passes.last()) else { continue };
        let mut base = vec![0u8; lay.size];
        for (k, x) in &p.u { lay.put(&mut base, k, 0, x); }
        let u = a.buffers.add(ShaderBuffer::new(base.clone(), RenderAssetUsages::default()));
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(a.mats.add(Heros { u: u.clone(), sm: sm.clone(), ht: ht.clone(), sdf: sdf.clone(), v })),
            Transform::default(),
            NotShadowCaster, NotShadowReceiver,
            Essence { a: am.clone(), u, base, jeu: false },
        ));
    }
    // the eye where the JS one stood
    let u = &img.passes[0].u;
    let Ok((eye, mut t, mut proj)) = cam.single_mut() else { return };
    *t = Transform::from_xyz(u["eye"][0], u["eye"][1], u["eye"][2]).with_rotation(Quat::from_mat3(&Mat3::from_cols_slice(&u["cam"])));
    if let Projection::Perspective(p) = &mut *proj { p.fov = 2.0 * u["fov"][0].atan(); }
    // the walker's paws in the eye (PATTES=1)
    if let Some(pt) = rig.pattes.as_ref().filter(|_| !sans.contains("pattes")) && let Some(p) = last.get(&(pt.sp as u8)).copied() {
        let size = windows.single().map_or(UVec2::ONE, |w| w.physical_size());
        super::pattes::incarner(&mut commands, &mut a, &super::Outils { cube, sm, ht, sdf }, &lay, pt, &p.u, eye, &proj, size);
    }
    commands.insert_resource(Lay(lay));
    commands.insert_resource(Fige(crate::reglages::lire::<u8>("TOHU_FIGE").map(|_| img.t)));
    commands.insert_resource(Especes(rig.especes));
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::pose::{pose, uniformes};

    // the dummies of the JS studio (TOHU_HEROS: a folder of outils/exporter-heros.mjs): the Rust poses (pose.rs) give the shader the same numbers
    #[test]
    fn comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_HEROS") else { return };
        let rig: Rig = json(&format!("{dir}/rig.json"));
        let img: Image1 = json(&format!("{dir}/image.json"));
        let u = &img.passes.last().unwrap().u;
        let mut worst: f32 = 0.0;
        for c in &rig.corps {
            let e = &rig.especes[c.sp];
            let r = uniformes(e, c.g(), &pose(&e.at, c.u, 0.0, c.legs));
            for (name, mine, n) in [("F", &r.f[..], 72), ("HM", &r.hm[..], 12), ("HB", &r.hb[..], 16)] {
                let js = &u[name][c.sp * n..][..n];
                for (k, (a, b)) in mine.iter().zip(js).enumerate() {
                    let d = (a - b).abs() / b.abs().max(1.0);
                    assert!(d < 1e-4, "espèce {} {name}[{k}]: rust {a} js {b}", c.sp);
                    worst = worst.max(d);
                }
            }
        }
        println!("{} héros, écart max {worst:e}", rig.corps.len());
    }

    // the exporter's wounds dealt again in Rust land where the JS ones did, and give the shader the JS's rows, ranges and balls
    #[test]
    fn blessures_comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_HEROS") else { return };
        let rig: Rig = json(&format!("{dir}/rig.json"));
        let img: Image1 = json(&format!("{dir}/image.json"));
        let (u, ht) = (&img.passes.last().unwrap().u, img.ht.as_ref().unwrap());
        let mut worst: f32 = 0.0;
        for c in &rig.corps {
            let mine = c.touches(&rig.especes[c.sp]);
            assert_eq!(mine.len(), c.hits.len(), "espèce {}", c.sp);
            for (a, b) in mine.iter().zip(&c.hits) {
                assert_eq!((a.pc, a.kind, a.sz), (b.pc, b.kind, b.sz));
                let two = mine.iter().filter(|t| t.pc == a.pc).count() == 2; // the owl's blades: 3 cm aside, along a random turn
                let gap = Vec3::from(a.p).distance(Vec3::from(b.p));
                let (u, d) = (Vec3::from(a.u), Vec3::from(a.d));
                assert!((u.length() - 1.0).abs() < 1e-5 && u.dot(d).abs() < 1e-5);
                assert!(gap < if two { 0.061 } else { 2e-4 } && d.distance(Vec3::from(b.d)) < 2e-4, "espèce {} pc {}: p {:?} js {:?}, d {:?} js {:?}", c.sp, a.pc, a.p, b.p, a.d, b.d);
                if !two { worst = worst.max(gap); }
            }
            let r = rangs(&c.hits);
            let row = &ht.data[c.sp * MAXHIT * 12..][..MAXHIT * 12];
            assert_eq!(r.ht.as_slice(), row, "espèce {} HT", c.sp);
            assert_eq!(r.hr.map(|x| x as f32).as_slice(), &u["hR"][c.sp * 6..][..6]);
            assert_eq!(r.hn as f32, u["hN"][c.sp]);
            for (k, (a, b)) in r.hs.iter().zip(&u["HS"][c.sp * 24..][..24]).enumerate() { assert!((a - b).abs() < 1e-5, "espèce {} HS[{k}]: rust {a} js {b}", c.sp); }
        }
        println!("{} héros blessés, écart max {worst:e} m", rig.corps.len());
    }

    // the debug studio's deaths (TOHU_MORTS: a folder of exporter-heros.mjs with MORTS=…, one frame per t<k>/): the Rust dying uniforms are the JS ones
    #[test]
    fn morts_comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_MORTS") else { return };
        let mut seen = 0;
        for k in 0.. {
            let d = format!("{dir}/t{k}");
            if !std::path::Path::new(&d).exists() { break; }
            let rig: Rig = json(&format!("{d}/rig.json"));
            let img: Image1 = json(&format!("{d}/image.json"));
            let Some(last) = img.passes.last() else { continue }; // all burnt away: nothing drawn
            let u = &last.u;
            let near = |what: &str, mine: &[f32], js: &[f32], tol: f32| for (i, (a, b)) in mine.iter().zip(js).enumerate() { assert!((a - b).abs() <= tol * b.abs().max(1.0), "t{k} {what}[{i}]: rust {a} js {b}"); };
            let mut pools = vec![];
            for c in rig.corps.iter().filter(|c| c.mort.is_some()) {
                let (e, m) = (&rig.especes[c.sp], c.mort.as_ref().unwrap());
                let pieces = pose(&e.at, c.u, 0.0, c.legs);
                let mut q = uniformes(e, c.g(), &pieces);
                super::super::morts::uniformes(c.sp, e, c.g(), &pieces, m, 0, &mut q);
                let sp = c.sp;
                near(&format!("mort {} F", m.dk), &q.f, &u["F"][sp * 72..][..72], 1e-4);
                near(&format!("mort {} HB", m.dk), &q.hb, &u["HB"][sp * 16..][..16], 1e-4);
                near(&format!("mort {} die", m.dk), &super::super::morts::die(e.morts.as_ref().unwrap(), m), &u["die"][sp * 4..][..4], 1e-5);
                if let Some(bt) = &m.bt { near("BT", &bt.concat(), &u["BT"][sp * 24..][..24], 1e-6); }
                assert_eq!(u["lost"][sp], 0.0);
                pools.extend(super::super::morts::flaques(m));
                seen += 1;
            }
            let pass = img.passes.iter().rev().find(|p| p.u.get("npud").is_some_and(|n| n[0] > 0.0));
            let n = pass.map_or(0, |p| p.u["npud"][0] as usize);
            assert_eq!(pools.len(), n, "t{k} flaques");
            if let Some(p) = pass {
                near("pud", &pools.iter().flat_map(|(a, _)| *a).collect::<Vec<_>>(), &p.u["pud"][..n * 4], 1e-4);
                near("pq", &pools.iter().flat_map(|(_, b)| *b).collect::<Vec<_>>(), &p.u["pq"][..n * 4], 1e-5);
            }
        }
        println!("{seen} morts comparées");
    }

    // the walker embodied as each species (TOHU_PATTES: a folder of exporter-heros.mjs with PATTES=1, one species per t<k>/): the Rust paws give the shader the JS's numbers
    #[test]
    fn pattes_comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_PATTES") else { return };
        let mut seen = 0;
        for k in 0.. {
            let d = format!("{dir}/t{k}");
            if !std::path::Path::new(&d).exists() { break; }
            let rig: Rig = json(&format!("{d}/rig.json"));
            let img: Image1 = json(&format!("{d}/image.json"));
            let pt = rig.pattes.as_ref().unwrap();
            let sp = pt.sp;
            let u = &img.passes.iter().rev().find(|p| p.dead == 0 && p.sp as usize == sp).unwrap().u;
            let near = |what: &str, mine: &[f32], js: &[f32], tol: f32| for (i, (a, b)) in mine.iter().zip(js).enumerate() { assert!((a - b).abs() <= tol * b.abs().max(1.0), "espèce {sp} {what}[{i}]: rust {a} js {b}"); };
            for sl in &pt.slots { // the JS poses them on the frame before's clock: its breath a step behind (0.012 m/s at most)
                let (pos, r) = super::super::pattes::poser(pt, sl, img.t, pt.corps.u, &Default::default());
                near("place", &pos.to_array(), &sl.pos, 2e-4);
                near("tour", &r.to_array(), &sl.rot, 1e-6);
            }
            let paws: Vec<_> = pt.slots.iter().map(|sl| (sl, (Vec3::from(sl.pos), Vec3::from(sl.rot)))).collect();
            let cam = Mat4::from_rotation_translation(Quat::from_mat3(&Mat3::from_cols_slice(&u["cam"])), Vec3::from_slice(&u["eye"]));
            let q = super::super::pattes::fpv(pt, &rig.especes[sp], cam, u["fov"][0], 1280.0 / 720.0, u["CN"][0], &paws);
            for (pc, r) in &q.f { near(&format!("F{pc}"), r, &u["F"][sp * 72 + pc * 12..][..12], 1e-4); }
            near("HB", &q.hb, &u["HB"][sp * 16..][..16], 1e-4);
            assert_eq!(q.fly as f32, u["fly"][sp], "espèce {sp} fly");
            seen += 1;
        }
        assert!(seen > 0);
        println!("{seen} espèces incarnées comparées");
    }

    // the essences the exporter laid at the dummies' feet (TOHU_AMES, AMES=1): the Rust fire (ames.rs) as the JS's, in the dying pass of each species
    #[test]
    fn ames_comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_AMES") else { return };
        let rig: Rig = json(&format!("{dir}/rig.json"));
        let img: Image1 = json(&format!("{dir}/image.json"));
        assert!(!rig.ames.is_empty());
        for a in &rig.ames {
            let f = super::super::ames::feu(a, img.t);
            let Some(p) = img.passes.iter().rev().find(|p| p.dead == 1 && p.sp as usize == a.sp) else { assert!(f.is_none(), "{a:?}"); continue };
            let f = f.unwrap();
            for (what, mine, js) in [("FH", f.fh, &p.u["FH"]), ("FW", f.fw, &p.u["FW"])] {
                for (i, (x, y)) in mine.iter().zip(&js[a.sp * 4..][..4]).enumerate() { assert!((x - y).abs() <= 1e-4 * y.abs().max(1.0), "{a:?} {what}[{i}]: rust {x} js {y}"); }
            }
        }
        println!("{} essences comparées", rig.ames.len());
    }
}
