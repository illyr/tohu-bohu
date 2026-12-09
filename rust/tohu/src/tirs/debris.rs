// vignette.js's leftovers of a blow: the ice chunks a shattered or iced limb bursts into (shards: splinters and 5 chunks flung, bouncing, 8 s),
// the puddles fire and acid leave (puddle: a flat stain spreading and fading over 3 s).
use bevy::{light::{NotShadowCaster, NotShadowReceiver}, prelude::*};
use super::{coups::Vol, etincelles::Etincelles};
use crate::marche::sol::Sol;

#[derive(Resource)]
pub struct Debris { chunk: Handle<Mesh>, icy: Handle<StandardMaterial>, disc: Handle<Mesh> }
#[derive(Component)]
pub struct Glacon(Vol);
#[derive(Component)]
pub struct Flaque { t: f32, k: f32 }

pub fn preparer(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let chunk = meshes.add(Sphere::new(0.07).mesh().ico(0).unwrap().with_duplicated_vertices().with_computed_flat_normals()); // three's IcosahedronGeometry(0.07, 0)
    let icy = mats.add(StandardMaterial { base_color: Srgba::hex("d6f2ffd9").unwrap().into(), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.8, ..default() }); // kit.paint, 0.85 opaque
    let disc = meshes.add(Circle::new(0.6).mesh().resolution(10));
    commands.insert_resource(Debris { chunk, icy, disc });
}

// vignette.js shards: n·4 splinters and n chunks off at (nothing at the eye)
pub fn eclats(commands: &mut Commands, d: &Debris, sparks: &mut Etincelles, at: Vec3, n: usize) {
    if !sparks.loin(at) { return; }
    sparks.jaillir(at, 0xdff8ff, n * 4, 4.0);
    for _ in 0..n {
        commands.spawn((Glacon(Vol::jete(at, &mut || sparks.f())), Mesh3d(d.chunk.clone()), MeshMaterial3d(d.icy.clone()), Transform::from_translation(at), NotShadowCaster));
    }
}

// vignette.js puddle: a stain of colour hex, r m wide at first, on the ground under (x, z)
pub fn flaque(commands: &mut Commands, d: &Debris, mats: &mut Assets<StandardMaterial>, sol: &Sol, x: f32, z: f32, hex: u32, r: f32) {
    let m = mats.add(StandardMaterial { base_color: Srgba::rgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8).with_alpha(0.8).into(), unlit: true, alpha_mode: AlphaMode::Blend, ..default() });
    let k = r / 0.6;
    commands.spawn((Flaque { t: 0.0, k }, Mesh3d(d.disc.clone()), MeshMaterial3d(m), Transform::from_xyz(x, sol.floor(x, z) + 0.03, z).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)).with_scale(Vec3::splat(k)), NotShadowCaster, NotShadowReceiver));
}

pub fn animer(mut commands: Commands, time: Res<Time>, sol: Res<Sol>, mut mats: ResMut<Assets<StandardMaterial>>, mut glacons: Query<(Entity, &mut Glacon, &mut Transform), Without<Flaque>>, mut flaques: Query<(Entity, &mut Flaque, &mut Transform, &MeshMaterial3d<StandardMaterial>)>) {
    let dt = time.delta_secs().min(0.1);
    for (e, mut g, mut tr) in &mut glacons {
        if !g.0.tick(dt, |x, z| sol.floor(x, z)) { commands.entity(e).despawn(); continue; }
        *tr = Transform::from_matrix(g.0.monde());
    }
    for (e, mut f, mut tr, m) in &mut flaques {
        f.t += dt;
        if f.t > 3.0 { mats.remove(&m.0); commands.entity(e).despawn(); continue; }
        tr.scale = Vec3::splat(f.k * (1.0 + f.t * 0.3));
        if let Some(mut m) = mats.get_mut(&m.0) { m.base_color.set_alpha(0.8 * (1.0 - f.t / 3.0)); }
    }
}
