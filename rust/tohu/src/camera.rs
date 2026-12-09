// The eye: Bevy's camera set as three.js's (AgX, exposure 1, the world's field of view), at one of the JS audit's views (TOHU_VUE, keys 1–8).
use crate::{monde::Fov, reglages::{lire, off}, ASSETS};
use bevy::{camera::Exposure, core_pipeline::tonemapping::Tonemapping, prelude::*};
use serde::Deserialize;

// the player's eye (the paws' bakes, heros/pattes.rs, are cameras too)
#[derive(Component)]
pub struct Oeil;

#[derive(Deserialize, Clone, Copy)]
pub struct Vue { pos: [f32; 3], quat: [f32; 4] }
#[derive(Resource)]
pub struct Vues(pub Vec<Vue>);
impl Vue { pub fn transform(&self) -> Transform { Transform::from_translation(Vec3::from(self.pos)).with_rotation(Quat::from_array(self.quat)) } }

pub struct CameraPlugin;
impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, poser.after(crate::monde::charger)).add_systems(Update, keys.run_if(|| !crate::marche::actif()));
    }
}

pub fn poser(mut commands: Commands, fov: Res<Fov>) {
    let vues: Vec<Vue> = serde_json::from_str(&std::fs::read_to_string(format!("{ASSETS}/vues.json")).unwrap()).unwrap();
    commands.spawn((
        Camera3d::default(),
        Oeil,
        IsDefaultUiCamera, // the HUD (hud/) over this eye, not the paws' bake cameras
        Projection::Perspective(PerspectiveProjection { fov: fov.0, near: 0.1, far: 1000.0, ..default() }),
        Tonemapping::AgX,
        Exposure { ev100: -(1.2f32).log2() }, // Bevy divides by 1.2 · 2^ev100: this makes it 1, as three.js's exposure 1
        if off("TOHU_MSAA") { Msaa::Off } else { Msaa::Sample4 },
        if off("TOHU_GAUSS") { bevy::light::ShadowFilteringMethod::Hardware2x2 } else { bevy::light::ShadowFilteringMethod::Gaussian },
        vues[lire("TOHU_VUE").unwrap_or(0)].transform(),
        bevy::camera::visibility::RenderLayers::from_layers(&[0, crate::monde::ombre::VUE]), // the moving things' light (monde/ombre.rs)
    ));
    commands.insert_resource(Vues(vues));
}

pub const TOUCHES: [KeyCode; 8] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8];
// 1–5: the JS audit's views (Dieu, Rue, Porte, Campagne, Combat); 6–8: the désert, the froid, the montagne
fn keys(input: Res<ButtonInput<KeyCode>>, vues: Res<Vues>, mut cam: Query<&mut Transform, With<Oeil>>) {
    for (i, k) in TOUCHES.iter().enumerate() {
        if input.just_pressed(*k) && let (Some(v), Ok(mut t)) = (vues.0.get(i), cam.single_mut()) { *t = v.transform(); }
    }
}
