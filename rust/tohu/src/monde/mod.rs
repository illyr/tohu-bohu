// The world, lot 1: read from assets/monde.bin (exported from the JS game) and spawned (fichier, construire), drawn by its own materials (materiaux,
// textures), each region's weather and snow (meteo, neige), the sun's shadow map kept while nothing moves in it (ombre).
pub(crate) mod construire;
pub(crate) mod fichier;
pub mod gris;
pub(crate) mod materiaux;
mod meteo;
mod neige;
pub mod ombre;
mod textures;

use crate::{reglages::{lire, off}, ASSETS};
use bevy::{light::CascadeShadowConfigBuilder, prelude::*, render::storage::ShaderBuffer};
use materiaux::{Ciel, Eau};
pub use materiaux::MondeMat;
pub use neige::hash; // carte.js hash, for what lays things as the JS does

/// the world's field of view (three's camera), for the eye
#[derive(Resource)]
pub struct Fov(pub f32);

pub struct MondePlugin;
impl Plugin for MondePlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "monde.wesl"); // the shaders inside the binary: nothing to ship beside it
        bevy::asset::embedded_asset!(app, "vent.wesl");
        bevy::asset::embedded_asset!(app, "ciel.wesl");
        bevy::asset::embedded_asset!(app, "eau.wesl");
        app.add_plugins((
            MaterialPlugin::<MondeMat>::default(),
            MaterialPlugin::<Ciel>::default(),
            MaterialPlugin::<Eau>::default(),
            meteo::MeteoPlugin,
        ))
        .add_systems(Startup, charger)
        .add_systems(PostUpdate, gris::griser.run_if(resource_exists::<materiaux::MeteoBuf>).after(meteo::meteo));
        if !off("TOHU_OMBRE_CACHE") { app.add_plugins(ombre::OmbreFixe); } // =0: Bevy's cascades, drawn every frame (TOHU_CASCADES, TOHU_OMBRE_M)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn charger(mut commands: Commands, mut buffers: ResMut<Assets<ShaderBuffer>>, mut meshes: ResMut<Assets<Mesh>>, mut mondes: ResMut<Assets<MondeMat>>, mut ciel: ResMut<Assets<Ciel>>, mut eau: ResMut<Assets<Eau>>, mut images: ResMut<Assets<Image>>) {
    let t0 = std::time::Instant::now();
    let f = fichier::lire(&format!("{ASSETS}/monde.bin"));
    let lu = t0.elapsed().as_millis();
    construire::construire(&f, &mut commands, &mut meshes, construire::Mats { buffers: &mut buffers, monde: &mut mondes, ciel: &mut ciel, eau: &mut eau }, &mut images);
    info!("monde lu en {lu} ms, construit en {} ms", t0.elapsed().as_millis() - lu);
    let s = &f.monde.scene;
    let lin = |c: [f32; 3]| Color::linear_rgb(c[0], c[1], c[2]);
    // three.js lights are physical: a directional light of intensity I lights like I lux; the hemisphere light and the fog are the world's material's (monde.wesl), so no ambient and no Bevy fog
    if let Some(sun) = &s.sun {
        let n: usize = lire("TOHU_CASCADES").unwrap_or(1);
        let d: f32 = lire("TOHU_OMBRE_M").unwrap_or(56.0); // ombre.rs's box reaches 34 m + 8 m of lag ahead, × its diagonal
        commands.insert_resource(bevy::light::DirectionalLightShadowMap { size: 4096 });
        commands.spawn((
            DirectionalLight { color: lin(sun.color), illuminance: sun.intensity, shadow_maps_enabled: !off("TOHU_OMBRES"), ..default() },
            Transform::from_translation(Vec3::from(sun.dir)).looking_at(Vec3::ZERO, Vec3::Y),
            bevy::camera::visibility::RenderLayers::from_layers(&[0, construire::SHADOW_ONLY]), // the stones' boxes cast for them
            CascadeShadowConfigBuilder { num_cascades: n, maximum_distance: d, first_cascade_far_bound: 15.0, ..default() }.build(),
        ));
        if !off("TOHU_OMBRES") { // what moves: its shadows on their own map, every frame (ombre.rs)
            commands.spawn((
                DirectionalLight { illuminance: 0.0, shadow_maps_enabled: true, ..default() },
                Transform::from_translation(Vec3::from(sun.dir)).looking_at(Vec3::ZERO, Vec3::Y),
                bevy::camera::visibility::RenderLayers::from_layers(&[ombre::VUE, ombre::MOBILE]),
                CascadeShadowConfigBuilder { num_cascades: n, maximum_distance: d, first_cascade_far_bound: 15.0, ..default() }.build(),
                ombre::Mobile,
            ));
        }
    }
    commands.insert_resource(GlobalAmbientLight::NONE);
    commands.insert_resource(ClearColor(s.fog.as_ref().map(|f| lin(f.color)).unwrap_or(Color::WHITE)));
    commands.insert_resource(Fov(s.fov.to_radians()));
}
