// The heroes' shadows, as heros.js: their old three.js bodies, unseen but still in the sun's view (hide), a mesh a piece in that piece's frame (the exporter's),
// on the layer of what moves (monde/ombre.rs: its own map, drawn every frame), set on the piece each frame. The dying cast none (heros.js: the old body lies still).
use bevy::{asset::RenderAssetUsages, camera::visibility::RenderLayers, light::NotShadowReceiver, mesh::{Indices, PrimitiveTopology}, prelude::*};
use serde::Deserialize;
use crate::monde::ombre::MOBILE;
use super::Corps;

#[derive(Deserialize, Default, Clone)]
pub struct Morceau { pub v: Vec<f32>, pub i: Vec<u32> }

#[derive(Component)]
pub struct Ombre { corps: Entity, pc: usize }

// a species' pieces as meshes (none for an empty piece)
pub fn formes(meshes: &mut Assets<Mesh>, ms: &[Morceau]) -> Vec<Option<Handle<Mesh>>> {
    ms.iter().map(|m| (!m.i.is_empty()).then(|| meshes.add(
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, m.v.chunks(3).map(|p| [p[0], p[1], p[2]]).collect::<Vec<_>>())
            .with_inserted_indices(Indices::U32(m.i.clone()))
            .with_computed_smooth_normals(),
    ))).collect()
}

pub fn semer(commands: &mut Commands, corps: Entity, formes: &[Option<Handle<Mesh>>], mat: &Handle<StandardMaterial>) {
    for (pc, f) in formes.iter().enumerate() {
        let Some(f) = f else { continue };
        commands.spawn((Mesh3d(f.clone()), MeshMaterial3d(mat.clone()), RenderLayers::layer(MOBILE), NotShadowReceiver, Transform::default(), Ombre { corps, pc }));
    }
}

// after the poses (dessiner): straight into the GlobalTransform, the propagation is past (no parent: it leaves it be while the Transform holds still)
pub fn placer(mut commands: Commands, corps: Query<&Corps>, mut ombres: Query<(Entity, &Ombre, &mut GlobalTransform, &mut Visibility)>) {
    for (e, o, mut g, mut v) in &mut ombres {
        let Ok(k) = corps.get(o.corps) else { commands.entity(e).despawn(); continue }; // its body gone (a fake puffed out)
        let on = k.mort.is_none() && !k.cache && (o.pc < 4 || k.legs[o.pc - 4]);
        *v = if on { Visibility::Inherited } else { Visibility::Hidden };
        if on { *g = GlobalTransform::from(k.g * k.pieces[o.pc]); }
    }
}
