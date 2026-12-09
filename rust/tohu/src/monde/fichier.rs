// assets/monde.bin, the world as the JS game built it (outils/exporter-monde.mjs writes it): a JSON head (meshes, materials, textures,
// every object and instance where it stands, the sun, the sky light, the fog) and a blob of numbers; and its meshes and pictures made Bevy's.
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageAddressMode, ImageSampler, ImageSamplerDescriptor, ImageType},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use base64::Engine;

#[derive(Deserialize, Serialize)]
pub struct Monde {
    pub geometries: Vec<Geo>,
    pub materials: Vec<Mat>,
    pub textures: Vec<Tex>,
    pub sols: Vec<SolData>,
    pub objects: Vec<Obj>,
    pub ao: Option<Ao>,
    pub scene: Scene,
}
pub type Span = Option<(usize, usize)>; // [offset in the blob, count of items]
#[derive(Deserialize, Serialize)]
pub struct Geo { pub pos: Span, pub nor: Span, pub col: Span, #[serde(rename = "colSize")] pub col_size: usize, pub uv: Span, pub idx: Span, pub groups: Vec<(usize, usize, usize)> }
#[derive(Deserialize, Serialize)]
#[allow(dead_code)] // name: for reading the file, not drawn
pub struct Mat {
    pub kind: String, pub name: String, pub color: [f32; 3], pub rough: f32, pub metal: f32, pub emissive: [f32; 3], pub opacity: f32, pub transparent: bool, pub side: u8,
    pub flat: bool, pub vcol: bool, #[serde(rename = "depthWrite")] pub depth_write: bool, #[serde(rename = "alphaTest")] pub alpha_test: f32, pub map: Option<usize>, pub fog: bool, #[serde(rename = "noAO")] pub no_ao: bool, #[serde(default)] pub vent: u8, pub sol: Option<usize>, pub uniforms: Option<HashMap<String, serde_json::Value>>,
}
#[derive(Deserialize, Serialize)]
pub struct Ao { pub data: Span, pub w: u32, pub h: u32, pub r#box: [f32; 4], pub k: f32, pub tint: [f32; 3], pub cold: [f32; 4] } // kit.bakeAO's texture (rg half floats) and uniforms
#[derive(Deserialize, Serialize)]
pub struct SolData { pub data: Span, pub w: u32, pub h: u32, pub x0: f32, pub z0: f32, pub ppm: f32, pub rosettes: Vec<[f32; 2]> }
#[derive(Deserialize, Serialize)]
pub struct Tex { pub png: String, pub repeat: [f32; 2], pub offset: [f32; 2], pub wrap: [u32; 2], pub srgb: bool }
#[derive(Deserialize, Serialize)]
pub struct Obj { pub name: String, #[serde(default)] pub pont: Option<usize>, #[serde(default)] pub cat: String, #[serde(default)] pub lod: u8, #[serde(default, rename = "shadowOnly")] pub shadow_only: bool, pub geo: usize, pub mats: Vec<usize>, pub matrix: [f32; 16], pub cast: bool, pub recv: bool, pub inst: Span, #[serde(rename = "instCol")] pub inst_col: Span, #[serde(default, rename = "instSeed")] pub inst_seed: Span, #[serde(default)] pub hidden: bool }
#[derive(Deserialize, Serialize)]
pub struct Scene { pub sun: Option<Sun>, pub hemi: Option<Hemi>, pub fog: Option<Fog>, pub fov: f32 }
#[derive(Deserialize, Serialize)]
pub struct Sun { pub dir: [f32; 3], pub color: [f32; 3], pub intensity: f32 }
#[derive(Deserialize, Serialize)]
pub struct Hemi { pub sky: [f32; 3], pub ground: [f32; 3], pub intensity: f32 }
#[derive(Deserialize, Serialize)]
pub struct Fog { pub color: [f32; 3], pub near: f32, pub far: f32 }

pub struct Fichier<T = Monde> { pub monde: T, pub blob: Vec<u8> } // T: the head (monde.bin's, or monstres.bin's: monstres/)

pub fn lire<T: serde::de::DeserializeOwned>(path: &str) -> Fichier<T> {
    let b = std::fs::read(path).unwrap_or_else(|e| panic!("{path} : {e} (le créer : TOHU_FABRIQUE=1 cargo run --release -p tohu)"));
    let word = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize;
    assert_eq!(word(0), 0x55484f54, "pas un monde Tohu-Bohu");
    assert_eq!(word(4), 1, "version du monde inconnue");
    let n = word(8);
    let monde: T = serde_json::from_slice(&b[12..12 + n]).expect("JSON du monde");
    let start = (12 + n).div_ceil(4) * 4;
    Fichier { monde, blob: b[start..].to_vec() }
}
// the other way, for what fabrique/ builds: the same file, the head and its blob
pub fn ecrire<T: Serialize>(path: &str, f: &Fichier<T>) {
    let mut head = serde_json::to_vec(&f.monde).expect("JSON du monde");
    let n = head.len();
    head.resize((12 + n).div_ceil(4) * 4 - 12, b' ');
    let mut b = [0x55484f54u32, 1, n as u32].iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
    b.extend(head); b.extend(&f.blob);
    std::fs::write(path, b).unwrap_or_else(|e| panic!("{path} : {e}"));
}

impl<T> Fichier<T> {
    pub fn f32s(&self, s: Span) -> Vec<f32> {
        s.map_or(vec![], |(o, n)| self.blob[o..o + 4 * n].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect())
    }
    pub fn u8s(&self, s: Span) -> &[u8] { s.map_or(&[], |(o, n)| &self.blob[o..o + n]) }
    pub fn u32s(&self, s: Span) -> Vec<u32> {
        s.map_or(vec![], |(o, n)| self.blob[o..o + 4 * n].chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect())
    }
}

pub fn v3(f: &[f32]) -> Vec<[f32; 3]> { f.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect() }

// one Bevy mesh per geometry, group and vertex-colour use (three.js ignores a geometry's colours when its material has vertexColors off)
pub fn mesh<T>(f: &Fichier<T>, g: &Geo, range: Option<(usize, usize)>, vcol: bool, flat: bool) -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, v3(&f.f32s(g.pos)));
    if g.nor.is_some() { m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, v3(&f.f32s(g.nor))); }
    if g.uv.is_some() { m.insert_attribute(Mesh::ATTRIBUTE_UV_0, f.f32s(g.uv).chunks_exact(2).map(|c| [c[0], c[1]]).collect::<Vec<_>>()); }
    if vcol && g.col.is_some() {
        let c = f.f32s(g.col);
        let cols: Vec<[f32; 4]> = c.chunks_exact(g.col_size).map(|c| [c[0], c[1], c[2], if g.col_size == 4 { c[3] } else { 1.0 }]).collect();
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, cols);
    }
    let n = m.count_vertices();
    let all: Vec<u32> = if g.idx.is_some() { f.u32s(g.idx) } else { (0..n as u32).collect() };
    let (s, c) = range.unwrap_or((0, all.len()));
    m.insert_indices(Indices::U32(all[s..(s + c).min(all.len())].to_vec()));
    if flat || g.nor.is_none() {
        m.duplicate_vertices();
        m.compute_flat_normals();
    }
    m
}

pub fn image(t: &Tex) -> Image {
    let data = t.png.split_once(',').map(|(_, d)| d).unwrap_or("");
    let bytes = base64::engine::general_purpose::STANDARD.decode(data).expect("PNG en base64");
    let wrap = |w: u32| match w { 1000 => ImageAddressMode::Repeat, 1002 => ImageAddressMode::MirrorRepeat, _ => ImageAddressMode::ClampToEdge };
    let sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: wrap(t.wrap[0]), address_mode_v: wrap(t.wrap[1]), ..ImageSamplerDescriptor::linear() });
    Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, t.srgb, sampler, RenderAssetUsages::RENDER_WORLD).expect("PNG")
}
