// The heroes' material: one fragment shader per species, living or dying (assets/heros/, converted from the JS game's by outils/heros-wgsl.py),
// drawn on the back faces of a box round the hero; its uniforms in one storage buffer, laid out as disposition.json says.
use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        render_resource::{AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError},
        storage::ShaderBuffer,
    },
};
use serde::Deserialize;
use std::{collections::HashMap, sync::OnceLock};
// one uniform's place in the shader's buffer (std430, as heros-wgsl.py checked it against naga): n elements, each cols columns of rows values, columns 16 bytes apart
#[derive(Deserialize)]
pub struct Membre { pub o: usize, pub n: usize, pub stride: usize, pub cols: usize, pub rows: usize, pub int: bool }
#[derive(Deserialize)]
pub struct Disposition { pub size: usize, pub members: HashMap<String, Membre> }

impl Disposition {
    // a uniform's values in WebGL's order (matrices by columns), as the JS set them, from its from-th value on
    pub fn put(&self, b: &mut [u8], name: &str, from: usize, v: &[f32]) {
        let Some(m) = self.members.get(name) else { return };
        for (i, x) in (from..).zip(v).take_while(|(i, _)| *i < m.n * m.cols * m.rows) {
            let (e, c, r) = (i / (m.cols * m.rows), i / m.rows % m.cols, i % m.rows);
            let at = m.o + e * m.stride + c * 16 + r * 4;
            b[at..at + 4].copy_from_slice(&if m.int { (*x as i32).to_le_bytes() } else { x.to_le_bytes() });
        }
    }
}

// the 16 shaders, dying * 8 + species: specialize() has no world to look them up in
pub static SHADERS: OnceLock<Vec<Handle<Shader>>> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cle(pub u8);

#[derive(Asset, TypePath, AsBindGroup, Clone)]
#[bind_group_data(Cle)]
pub struct Heros {
    #[storage(0, read_only)]
    pub u: Handle<ShaderBuffer>,
    // read texel by texel, no sampler (Bevy refuses a non-filtering one where the GPU filters 32-bit floats, as the Mac's)
    // the sun's view and the grid (SDF): the POC's, unused in the game but still in the shader
    #[texture(1, sample_type = "float", filterable = false)]
    pub sm: Handle<Image>,
    // the hits: MAXHIT × 3 texels a hero, a row each
    #[texture(3, sample_type = "float", filterable = false)]
    pub ht: Handle<Image>,
    #[texture(5, dimension = "3d")]
    #[sampler(6)]
    pub sdf: Handle<Image>,
    pub v: u8,
}
impl From<&Heros> for Cle {
    fn from(h: &Heros) -> Self { Cle(h.v) }
}
impl Material for Heros {
    // the dying: their essences' fires blended over the world (premultiplied, as heros.js's ONE, ONE_MINUS_SRC_ALPHA); their bodies opaque all the same
    fn alpha_mode(&self) -> AlphaMode { if self.v >= 8 { AlphaMode::Premultiplied } else { AlphaMode::Opaque } }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, key: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        if let (Some(f), Some(s)) = (d.fragment.as_mut(), SHADERS.get()) { f.shader = s[key.bind_group_data.0 as usize].clone(); }
        d.primitive.cull_mode = Some(Face::Front); // the box's far side: drawn with the eye inside it too
        if let Some(z) = d.depth_stencil.as_mut() { z.depth_write_enabled = Some(true); } // the dying's bodies hide what's behind, as heros.js (its fires write their plane's depth, too)
        Ok(())
    }
}
