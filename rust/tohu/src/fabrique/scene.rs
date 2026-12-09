// The generator's scene, what three's scene was to the JS: meshes and instanced meshes with their world matrix, their geometry and materials shared by
// reference (Rc), then written as monde.bin's head and blob (outils/exporter-monde.mjs's format) for monde/ to load.
use super::formes::{Forme, Mat4};
use super::sol::Sol;
use super::textures::Dessin;
use crate::monde::fichier::{self, Fichier, Monde};
use std::collections::HashMap;
use std::rc::Rc;

// three's sRGB → linear (Color.setHex under ColorManagement), each channel
pub fn lin(hex: u32) -> [f32; 3] { lin64(hex).map(|c| c as f32) }
pub fn lin64(hex: u32) -> [f64; 3] {
    let c = |v: u32| { let c = (v & 255) as f64 / 255.0; if c < 0.04045 { c * 0.0773993808 } else { (c * 0.9478672986 + 0.0521327014).powf(2.4) } };
    [c(hex >> 16), c(hex >> 8), c(hex)]
}

/// a texture: its picture, how it repeats (wrap 1000 repeat, 1001 clamp), sRGB or not; flow its slide in uv a second (kit.flowing: the water's)
#[derive(Clone)]
pub struct Texture { pub dessin: Rc<Dessin>, pub repeat: [f32; 2], pub offset: [f32; 2], pub wrap: [u32; 2], pub srgb: bool, pub flow: Option<[f32; 2]> }
impl Texture { pub fn new(d: Rc<Dessin>) -> Rc<Texture> { Rc::new(Texture { dessin: d, repeat: [1.0; 2], offset: [0.0; 2], wrap: [1000; 2], srgb: true, flow: None }) } }
// shortcut: flow is not written to monde.bin, nor slid by monde/ (the Rust water stands still, as it did from the JS's export); write it when monde/ animates the water
pub fn flowing(t: &Texture, du: f64, dv: f64) -> Rc<Texture> { Rc::new(Texture { flow: Some([du as f32, dv as f32]), ..t.clone() }) } // canvasTexture: sRGB, repeating

/// a material as three's: kind its class name; colour and emissive linear
#[derive(Clone)]
pub struct Materiau {
    pub kind: &'static str, pub name: String, pub color: [f32; 3], pub rough: f32, pub metal: f32, pub emissive: [f32; 3], pub opacity: f32, pub transparent: bool, pub side: u8,
    pub flat: bool, pub vcol: bool, pub depth_write: bool, pub alpha_test: f32, pub map: Option<Rc<Texture>>, pub fog: bool, pub no_ao: bool, pub vent: u8, pub sol: Option<Rc<Sol>>, pub uniforms: Option<HashMap<String, serde_json::Value>>,
    pub own_fog: bool, // the fog patched in its shader (kit.thinFog, froid's flatFog: an onBeforeCompile), so kit.batch keeps it to itself; not in monde.bin
}
pub const DOUBLE: u8 = 2;
// kit.paint: a flat-shaded standard material, rough 0.9; the caller changes what the JS's `extra` changed
pub fn paint(hex: u32) -> Materiau {
    Materiau { kind: "MeshStandardMaterial", name: String::new(), color: lin(hex), rough: 0.9, metal: 0.0, emissive: [0.0; 3], opacity: 1.0, transparent: false, side: 0, flat: true, vcol: false, depth_write: true, alpha_test: 0.0, map: None, fog: true, no_ao: false, vent: 0, sol: None, uniforms: None, own_fog: false }
}

/// an object as the export saw it: its world matrix, instances (their matrices, colours, seeds) when instanced; cat its top's (decor, veg, eau, ciel)
pub struct Objet {
    pub name: String, pub cat: &'static str, pub geo: Rc<Forme>, pub mats: Vec<Rc<Materiau>>, pub matrix: Mat4, pub cast: bool, pub recv: bool,
    pub inst: Option<Vec<Mat4>>, pub inst_col: Option<Vec<[f32; 3]>>, pub inst_seed: Option<Vec<f32>>, pub lod: u8, pub shadow_only: bool, pub hidden: bool, pub pont: Option<usize>,
}
pub const ID: Mat4 = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
impl Objet {
    pub fn mesh(geo: Rc<Forme>, mat: Rc<Materiau>) -> Objet { Objet { name: String::new(), cat: "decor", geo, mats: vec![mat], matrix: ID, cast: false, recv: false, inst: None, inst_col: None, inst_seed: None, lod: 0, shadow_only: false, hidden: false, pont: None } }
}

#[derive(Default)]
pub struct Scene { pub objets: Vec<Objet>, pub ao: Option<fichier::Ao>, pub ao_data: Vec<u16>, pub sun: Option<fichier::Sun>, pub hemi: Option<fichier::Hemi>, pub fog: Option<fichier::Fog>, pub fov: f32 }
impl Scene {
    pub fn add(&mut self, o: Objet) -> &mut Objet { self.objets.push(o); self.objets.last_mut().unwrap() }
    // monde.bin's head and blob: each geometry, material, texture and ground once, as the JS's exporter does
    pub fn fichier(&self) -> Fichier<Monde> {
        let mut blob: Vec<u8> = vec![];
        let mut put = |b: &[u8], n: usize| -> fichier::Span { let o = blob.len(); blob.extend_from_slice(b); blob.resize(blob.len().div_ceil(4) * 4, 0); Some((o, n)) };
        let f32s = |v: &[f32]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
        let (mut geos, mut mats, mut texs, mut sols) = (HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
        let mut m = Monde { geometries: vec![], materials: vec![], textures: vec![], sols: vec![], objects: vec![], ao: None, scene: fichier::Scene { sun: None, hemi: None, fog: None, fov: self.fov } };
        for o in &self.objets {
            let g = *geos.entry(Rc::as_ptr(&o.geo)).or_insert_with(|| {
                let f = &o.geo;
                let span = |v: Vec<f32>, put: &mut dyn FnMut(&[u8], usize) -> fichier::Span| if v.is_empty() { None } else { put(&f32s(&v), v.len()) };
                let geo = fichier::Geo {
                    pos: span(f.pos.concat(), &mut put), nor: span(f.nor.concat(), &mut put), col: span(f.col.concat(), &mut put), col_size: if f.col.is_empty() { 0 } else { 3 }, uv: span(f.uv.concat(), &mut put),
                    idx: f.idx.as_ref().and_then(|i| put(&i.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>(), i.len())), groups: f.groups.clone(),
                };
                m.geometries.push(geo);
                m.geometries.len() - 1
            });
            let ms = o.mats.iter().map(|mt| *mats.entry(Rc::as_ptr(mt)).or_insert_with(|| {
                let map = mt.map.as_ref().map(|t| *texs.entry(Rc::as_ptr(t)).or_insert_with(|| { m.textures.push(fichier::Tex { png: t.dessin.png(), repeat: t.repeat, offset: t.offset, wrap: t.wrap, srgb: t.srgb }); m.textures.len() - 1 }));
                let sol = mt.sol.as_ref().map(|s| *sols.entry(Rc::as_ptr(s)).or_insert_with(|| {
                    let data = put(&s.data, s.data.len());
                    m.sols.push(fichier::SolData { data, w: s.w as u32, h: s.h as u32, x0: s.x0 as f32, z0: s.z0 as f32, ppm: s.ppm as f32, rosettes: s.rosettes.iter().map(|r| [r[0] as f32, r[1] as f32]).collect() });
                    m.sols.len() - 1
                }));
                m.materials.push(fichier::Mat { kind: mt.kind.into(), name: mt.name.clone(), color: mt.color, rough: mt.rough, metal: mt.metal, emissive: mt.emissive, opacity: mt.opacity, transparent: mt.transparent, side: mt.side,
                    flat: mt.flat, vcol: mt.vcol, depth_write: mt.depth_write, alpha_test: mt.alpha_test, map, fog: mt.fog, no_ao: mt.no_ao, vent: mt.vent, sol, uniforms: mt.uniforms.clone().map(|mut u| { if let (Some(i), Some(v)) = (map, u.get_mut("map")) { *v = serde_json::json!({ "tex": i }); } u }) }); // a ShaderMaterial's map uniform: its texture's index, known only here
                m.materials.len() - 1
            })).collect();
            let inst = o.inst.as_ref().and_then(|v| { let f: Vec<f32> = v.iter().flat_map(|m| m.map(|x| x as f32)).collect(); put(&f32s(&f), f.len()) });
            let inst_col = o.inst_col.as_ref().and_then(|v| put(&f32s(&v.concat()), v.len() * 3));
            let inst_seed = o.inst_seed.as_ref().and_then(|v| put(&f32s(v), v.len()));
            m.objects.push(fichier::Obj { name: o.name.clone(), pont: o.pont, cat: o.cat.into(), lod: o.lod, shadow_only: o.shadow_only, geo: g, mats: ms, matrix: o.matrix.map(|x| x as f32), cast: o.cast, recv: o.recv, inst, inst_col, inst_seed, hidden: o.hidden });
        }
        if let Some(a) = &self.ao {
            let data = put(&self.ao_data.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>(), self.ao_data.len());
            m.ao = Some(fichier::Ao { data, ..*a });
        }
        let copy = |x: &Option<fichier::Sun>| x.as_ref().map(|s| fichier::Sun { dir: s.dir, color: s.color, intensity: s.intensity });
        m.scene.sun = copy(&self.sun);
        m.scene.hemi = self.hemi.as_ref().map(|h| fichier::Hemi { sky: h.sky, ground: h.ground, intensity: h.intensity });
        m.scene.fog = self.fog.as_ref().map(|f| fichier::Fog { color: f.color, near: f.near, far: f.far });
        Fichier { monde: m, blob }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ecrit_ce_que_le_chargeur_lit() {
        // two meshes sharing a geometry and a material, one instanced with colours, a textured one: each written once, read back as written
        let geo = Rc::new(Forme::cuboid(1.0, 2.0, 3.0, 1, 1, 1));
        let (rouge, tex) = (Rc::new(paint(0xC8643C)), Texture::new(Rc::new(super::super::textures::tile())));
        let mut s = Scene { fov: 50.0, ..Default::default() };
        s.add(Objet::mesh(geo.clone(), rouge.clone()));
        let o = s.add(Objet::mesh(geo.clone(), rouge.clone()));
        o.inst = Some(vec![ID, ID]);
        o.inst_col = Some(vec![[1.0, 0.5, 0.0], [0.0, 1.0, 1.0]]);
        s.add(Objet::mesh(geo, Rc::new(Materiau { map: Some(tex), ..paint(0xffffff) })));
        let f = s.fichier();
        let p = std::env::temp_dir().join(format!("tohu-scene-essai.bin-{}", std::process::id()));
        fichier::ecrire(p.to_str().unwrap(), &f);
        let g = fichier::lire::<Monde>(p.to_str().unwrap());
        let _ = std::fs::remove_file(&p);
        assert_eq!((g.monde.geometries.len(), g.monde.materials.len(), g.monde.textures.len(), g.monde.objects.len()), (1, 2, 1, 3));
        assert_eq!(g.f32s(g.monde.geometries[0].pos).len(), 24 * 3);
        assert_eq!(g.f32s(g.monde.objects[1].inst_col), vec![1.0, 0.5, 0.0, 0.0, 1.0, 1.0]);
        assert!((g.monde.materials[0].color[0] - 0.5776).abs() < 1e-3); // 0xC8 in linear
    }
}
