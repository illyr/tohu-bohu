// The snow (vignette.js flakes), its strength set by the weather (meteo.rs).
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

// the snow (vignette.js flakes): 12000 flakes in a 50 m box that follows the eye, each a quad the vertex shader turns to the screen and sizes as three's points
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Neige {
    #[uniform(0)]
    pub amount: Vec4, // x: how much of it falls (0–1)
}
impl Material for Neige {
    fn vertex_shader() -> ShaderRef { "embedded://tohu/monde/neige.wesl".into() }
    fn fragment_shader() -> ShaderRef { "embedded://tohu/monde/neige.wesl".into() }
    fn alpha_mode(&self) -> AlphaMode { AlphaMode::Blend }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        Ok(())
    }
}
#[derive(Component)]
pub struct NeigeTag;

// carte.js hash, as the JS's flakes are laid
pub fn hash(i: i32, j: i32) -> f32 {
    let h = i.wrapping_mul(374761393).wrapping_add(j.wrapping_mul(668265263));
    let h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    ((h ^ ((h as u32) >> 16) as i32) as u32) as f32 / 4294967296.0
}

pub fn neige(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<Neige>>) {
    const N: u32 = 12000;
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    let p: Vec<[f32; 3]> = (0..N as i32).flat_map(|k| { let v = [hash(3 * k, 90) * 50.0, hash(3 * k + 1, 90) * 50.0, hash(3 * k + 2, 90) * 50.0]; [v; 4] }).collect();
    let uv: Vec<[f32; 2]> = (0..N).flat_map(|_| [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]).collect();
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32((0..N).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|i| 4 * k + i)).collect()));
    commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(mats.add(Neige { amount: Vec4::ZERO })), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, NotShadowReceiver, NeigeTag));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comme_carte_js() {
        for (k, v) in [(0, 0.9083364594262093), (7, 0.8654287338722497), (35999, 0.5164365952368826)] { assert!((hash(k, 90) - v).abs() < 1e-6, "{k}: {}", hash(k, 90)); } // carte.js hash(k, 90), from node
    }
}
