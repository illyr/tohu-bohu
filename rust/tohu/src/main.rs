// Tohu-Bohu in Rust (Bevy): the conversion of the JavaScript game at the repo's root, which stays as it is. README: the lots, the measures, the switches.
// This file only puts the domains together, each its own plugin: the world (lot 1), the eye, the walk and the bots (lot 3), the heroes (lot 2), the measures.
use bevy::{prelude::*, window::{PresentMode, WindowLevel}};

mod bonus;
mod bouclier;
mod dangers;
mod etourdi;
mod monstres;
mod dieu;
mod equilibre;
#[allow(dead_code)] // shortcut: the generator is built lot by lot, nothing reads it yet but its tests; drop once monde/ loads what it makes
mod fabrique;
mod pouvoirs;
mod armes2;
mod bots;
mod camera;
mod heros;
mod hud;
mod marche;
mod mesure;
mod monde;
mod reglages;
mod regles;
mod reseau;
mod pages;
mod salle;
mod sons;
mod tirs;

const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets"); // shortcut: next to the sources, fine while we run with cargo; beside the binary when we ship

fn main() {
    if let Ok(d) = std::env::var("TOHU_FABRIQUE") { return fabrique::fabriquer(if d.is_empty() || d == "1" { ASSETS } else { &d }); }
    let equilibre = equilibre::actif();
    if equilibre {
        // SAFETY: before the App and its threads, nothing else reads the environment yet. The duels need no HUD nor room, no sound, no body walked, the game's bots
        unsafe { for (k, v) in [("TOHU_SANS", "hud"), ("TOHU_MUET", "1"), ("TOHU_JEU", "1"), ("TOHU_ESPECE", "0")] { std::env::set_var(k, v); } }
    }
    let res = std::env::var("TOHU_RES").ok().and_then(|v| v.split_once('x').and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))).unwrap_or((1280, 720));
    let capture = std::env::var("TOHU_CAPTURE").is_ok(); // macOS stops drawing a hidden window (its capture comes out black): a capture's stays on top, on the second screen, without taking the focus
    let vsync = if capture { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync }; // a capture measures past the screen's 60 Hz
    let mut app = App::new();
    if equilibre { // no window nor GPU: each update 1/60 s of the game, as fast as the CPU goes
        app.add_plugins(DefaultPlugins.set(AssetPlugin { file_path: ASSETS.into(), ..default() }).set(WindowPlugin { primary_window: None, exit_condition: bevy::window::ExitCondition::DontExit, ..default() })
            .set(bevy::render::RenderPlugin { render_creation: bevy::render::settings::WgpuSettings { backends: None, ..default() }.into(), ..default() }).disable::<bevy::winit::WinitPlugin>())
            .add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(std::time::Duration::ZERO))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(1.0 / 60.0)));
    } else {
        app.add_plugins(DefaultPlugins.set(AssetPlugin { file_path: ASSETS.into(), ..default() }).set(bevy::log::LogPlugin { filter: format!("{},symphonia_core=error", bevy::log::DEFAULT_FILTER), ..default() }) // the mp3s' ID3 tags: « skipped 45 bytes of junk »
           .set(WindowPlugin { primary_window: Some(Window { title: "Tohu-Bohu".into(), resolution: res.into(), present_mode: vsync, focused: !capture, visible: !capture, window_level: if capture { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal }, ..default() }), ..default() }));
    }
    app.add_plugins((monde::MondePlugin, camera::CameraPlugin, marche::MarchePlugin, bots::BotsPlugin, tirs::TirsPlugin, regles::ReglesPlugin, bonus::BonusPlugin, monstres::MonstresPlugin, dangers::DangersPlugin, pouvoirs::PouvoirsPlugin, armes2::Armes2Plugin, (dieu::DieuPlugin, bouclier::BouclierPlugin, etourdi::EtourdiPlugin, hud::HudPlugin, salle::SallePlugin, reseau::ReseauPlugin, pages::PagesPlugin, equilibre::EquilibrePlugin), sons::SonsPlugin, heros::HerosPlugin, mesure::MesurePlugin))
        .run();
}
