// What a frame costs: in the window's title, and TOHU_CAPTURE's run (the mean, each pass's GPU and CPU time, a picture), to check each lot on the laptop.
use crate::reglages::lire;
use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot},
};

pub struct MesurePlugin;
impl Plugin for MesurePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default()).add_systems(Update, (frame_time, capture, ecrans));
        // each pass's GPU time: the frame's cost is capped at the screen's 60 Hz under XWayland, the passes' are not (TOHU_GPU=0 without: Metal can run out of counter buffers)
        if lire::<u8>("TOHU_GPU") != Some(0) { app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin); }
    }
}

// the frame's cost in the title, as the JS game's perf panel gives it (ms, not fps)
fn frame_time(diag: Res<DiagnosticsStore>, mut windows: Query<&mut Window>) {
    if let (Some(ms), Ok(mut w)) = (diag.get(&FrameTimeDiagnosticsPlugin::FRAME_TIME).and_then(|d| d.smoothed()), windows.single_mut()) {
        w.title = format!("Tohu-Bohu · {ms:.1} ms");
    }
}

// TOHU_CAPTURE=<file.png>: after TOHU_SECONDES s (default 8: the heroes' shaders build first, ~20 s cold on the laptop), prints the last 2 s' frame cost
// and each pass's GPU and CPU time, saves a picture and quits (to check a lot on the laptop, as the JS game's pw scripts do)
fn capture(mut commands: Commands, time: Res<Time<Real>>, diag: Res<DiagnosticsStore>, mut exit: MessageWriter<AppExit>, mut dts: Local<Vec<(f32, f32)>>, mut done: Local<Option<f32>>) {
    let Ok(file) = std::env::var("TOHU_CAPTURE") else { return };
    let (now, at) = (time.elapsed_secs(), lire::<f32>("TOHU_SECONDES").unwrap_or(8.0));
    dts.push((now, time.delta_secs()));
    if time.delta_secs() > 0.05 && now > 1.0 { println!("saccade à {now:.2} s : {:.0} ms", time.delta_secs() * 1000.0); } // the long frames (the recette: none > 50 ms in a game)
    dts.retain(|(t, _)| now - t < 2.0);
    match *done {
        None if now >= at => {
            println!("image {:.1} ms (moyenne sur 2 s, {} images)", 1000.0 * dts.iter().map(|d| d.1).sum::<f32>() / dts.len() as f32, dts.len());
            for kind in ["elapsed_gpu", "elapsed_cpu"] {
                let mut passes: Vec<_> = diag.iter().filter(|d| d.path().as_str().ends_with(kind)).filter_map(|d| Some((d.path().as_str().to_string(), d.smoothed()?))).collect();
                passes.sort_by(|a, b| b.1.total_cmp(&a.1));
                println!("  {kind} : {:.2} ms en tout", passes.iter().map(|p| p.1).sum::<f64>());
                for (p, ms) in passes.iter().take(5) { println!("    {p} {ms:.2} ms"); }
            }
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(file));
            *done = Some(now);
        }
        Some(t) if now - t > 3.0 => { exit.write(AppExit::Success); }
        _ => {}
    }
}

// a capture's window centred on the second screen, once the screens are known. macOS gives the screens' places in points, and winit takes the window's
// in pixels of the screen it is on: Bevy's Centered lands half-way on a Retina main screen, so the place is scaled by hand
// It is made hidden (main.rs) and shown once there, the frame after: no flash on the main screen. One screen only (none more after 30 frames): shown where it is
fn ecrans(ms: Query<&bevy::window::Monitor, Without<bevy::window::PrimaryMonitor>>, mut w: Query<&mut Window>, mut n: Local<u32>, mut moved: Local<bool>) {
    if std::env::var("TOHU_CAPTURE").is_err() || w.iter().all(|w| w.visible) { return; }
    *n += 1;
    let second = ms.iter().next(); // not the main one: their order changes from a run to the next
    for mut w in &mut w {
        if *moved || (second.is_none() && *n > 30) { w.visible = true; continue; }
        let Some(m) = second else { continue };
        let size = Vec2::new(m.physical_width as f32, m.physical_height as f32) / m.scale_factor as f32;
        let at = m.physical_position.as_vec2() + (size - Vec2::new(w.width(), w.height())) / 2.0;
        w.position = WindowPosition::At((at * w.scale_factor()).as_ivec2());
        *moved = true;
    }
}
