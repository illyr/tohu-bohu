// The walrus' scope (vignette.js zoomed, #lunette): the right button held, the view narrows to 20° in an eighth of a second, the mouse slower as much
// (souris), the paws out of it past half (heros/pattes.rs), a dark ring round a clear disc with a thin cross over the screen. The other seven act on it (pouvoirs/).
use super::Moi;
use crate::{camera::Oeil, monde::Fov};
use bevy::{prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};

const LARGE: f32 = 20.0 * std::f32::consts::PI / 180.0;

#[derive(Component)]
pub(super) struct Lunette;
#[derive(Component)]
pub(super) struct Fil;

pub(super) fn poser(mut commands: Commands) {
    let plein = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
    let root = commands.spawn((Lunette, GlobalZIndex(-1), Visibility::Hidden, bevy::ui::FocusPolicy::Pass, plein, anneau(1.0))).id();
    for (w, h) in [(Val::Px(1.0), Val::VMin(62.0)), (Val::VMin(62.0), Val::Px(1.0))] {
        commands.spawn((Fil, Node { position_type: PositionType::Absolute, width: w, height: h, ..default() }, BackgroundColor(Color::NONE), ChildOf(root)));
    }
}

// #lunette: clear to 31 vmin, dark from 32, darker at 70
fn anneau(a: f32) -> BackgroundGradient {
    let c = |h: &str| { let c = crate::hud::hex(h); c.with_alpha(c.alpha() * a) };
    BackgroundGradient::from(RadialGradient::new(UiPosition::CENTER, RadialGradientShape::FarthestCorner,
        vec![ColorStop::new(Color::NONE, Val::VMin(31.0)), ColorStop::new(c("#0a1418d0"), Val::VMin(32.0)), ColorStop::new(c("#050a0cf0"), Val::VMin(70.0))]))
}

/// the walker's sight: 0 open, 1 through the scope
#[derive(Resource, Default)]
pub struct Zoom(pub f32);

#[allow(clippy::too_many_arguments)]
pub(super) fn viser(time: Res<Time>, clic: Res<ButtonInput<MouseButton>>, me: Res<Moi>, fov: Res<Fov>, mut z: ResMut<Zoom>, w: Query<&CursorOptions, With<PrimaryWindow>>,
    mut cam: Query<&mut Projection, With<Oeil>>, mut l: Query<(&mut Visibility, &mut BackgroundGradient), With<Lunette>>, mut fils: Query<&mut BackgroundColor, With<Fil>>) {
    let morse = me.corps.is_some_and(|c| c.sp == 0) && me.mort.is_none() && !me.fly;
    let pris = w.single().is_ok_and(|c| c.grab_mode == CursorGrabMode::Locked);
    if morse && pris && clic.just_pressed(MouseButton::Right) { crate::sons::joue("zoom", None); }
    let held = morse && ((pris && clic.pressed(MouseButton::Right)) || crate::reglages::lire::<u8>("TOHU_ZOOM") == Some(1)); // TOHU_ZOOM=1: held, the captures
    let k = (z.0 + (if held { 8.0 } else { -8.0 }) * time.delta_secs().min(0.1)).clamp(0.0, 1.0);
    if k == z.0 { return; }
    z.0 = k;
    if let Ok(mut p) = cam.single_mut() && let Projection::Perspective(p) = &mut *p { p.fov = fov.0 + (LARGE - fov.0) * k; }
    if let Ok((mut v, mut g)) = l.single_mut() { *v = if k > 0.0 { Visibility::Inherited } else { Visibility::Hidden }; *g = anneau(k); }
    for mut f in &mut fils { f.0 = crate::hud::hex("#0a1418b0").with_alpha(0.69 * k); }
}
