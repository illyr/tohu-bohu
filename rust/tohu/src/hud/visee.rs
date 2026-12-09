// The crosshair and the blow's wedge (vignette.js #aim, #coup, screen()): a ring that fills again as the weapon comes back (the boomerangs out: empty),
// a dot; a red cross when it has nothing to throw (dead: none at all); four marks when a shot of the walker's strikes (0.3 s), red on a kill (0.6 s);
// a red wedge at the screen's edge toward who hit the walker, 1.5 s, fading over the last one.
// shortcut: no sniper's scope (#lunette) nor lobbed shots' landing ring, with the walrus's zoom (lot 4)
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}, ui::UiTransform};
use super::{anneau::Anneau, hex, Hud};
use crate::{bots::Bot, marche::Moi, tirs::{coups::Vie, Armes, Main}};

// written by tirs/ and regles/: the hit marker's time left and whether it killed, who hit the walker last (where it threw from) and its time left
#[derive(Resource, Default)]
pub struct Visee { pub touche: f32, pub tue: bool, pub vient: Option<(Vec2, f32)> }

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum A { Oui, Non, Coup, Anneau, Marque, Coin }

pub(super) fn poser(mut commands: Commands, mut rings: ResMut<Assets<Anneau>>, mut images: ResMut<Assets<Image>>, root: Query<Entity, With<Hud>>) {
    let Ok(root) = root.single() else { return };
    let aim = commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: Val::Px(48.0), height: Val::Px(48.0), margin: UiRect::all(Val::Px(-24.0)), ..default() }, ChildOf(root))).id();
    let plein = |c| Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..c };
    let oui = commands.spawn((A::Oui, plein(default()), ChildOf(aim))).id();
    commands.spawn((MaterialNode(rings.add(Anneau::new(1.0, 13.25 / 24.0, 16.75 / 24.0, hex("#00000066")))), plein(default()), ChildOf(oui)));
    commands.spawn((A::Anneau, MaterialNode(rings.add(Anneau::new(1.0, 14.1 / 24.0, 15.9 / 24.0, Color::WHITE))), plein(default()), ChildOf(oui)));
    commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(21.0), top: Val::Px(21.0), width: Val::Px(6.0), height: Val::Px(6.0), border: UiRect::all(Val::Px(0.5)), border_radius: BorderRadius::MAX, ..default() },
        BackgroundColor(Color::WHITE), BorderColor::all(hex("#00000088")), ChildOf(oui)));
    // a stroke from its middle, its length and width, turned
    let trait_ = |commands: &mut Commands, at: Vec2, l: f32, w: f32, deg: f32, c: Color, p: Entity, a: Option<A>| {
        let mut e = commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(24.0 + at.x - l / 2.0), top: Val::Px(24.0 + at.y - w / 2.0), width: Val::Px(l), height: Val::Px(w), border_radius: BorderRadius::MAX, ..default() },
            BackgroundColor(c), UiTransform { rotation: Rot2::degrees(deg), ..default() }, ChildOf(p)));
        if let Some(a) = a { e.insert(a); }
    };
    let non = commands.spawn((A::Non, plein(default()), Visibility::Hidden, ChildOf(aim))).id();
    for d in [45.0, -45.0] { trait_(&mut commands, Vec2::ZERO, 18.0 * 2f32.sqrt() + 2.5, 2.5, d, hex("#E05050"), non, None); }
    let coup = commands.spawn((A::Coup, plein(default()), Visibility::Hidden, ChildOf(aim))).id();
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { trait_(&mut commands, Vec2::new(x, y) * 16.0, 8.0 * 2f32.sqrt() + 2.0, 2.0, if x * y > 0.0 { 45.0 } else { -45.0 }, Color::WHITE, coup, Some(A::Marque)); }
    // the wedge: a triangle 52 wide, 30 high, pointing at the centre from 32 % of the screen's height above it, the whole turned toward the thrower
    let (w, h) = (52u32, 30u32);
    let mut px = vec![0u8; (w * h * 4) as usize];
    for y in 0..h { for x in 0..w { let (u, v) = (x as f32 + 0.5 - w as f32 / 2.0, y as f32 + 0.5); let a = ((v / h as f32 * w as f32 / 2.0 - u.abs()) + 0.5).clamp(0.0, 1.0); px[((y * w + x) * 4) as usize..][..4].copy_from_slice(&[255, 255, 255, (a * 255.0) as u8]); } }
    let tri = images.add(Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD));
    let coin = commands.spawn((A::Coin, Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), width: Val::Px(0.0), height: Val::Px(0.0), ..default() }, UiTransform::default(), Visibility::Hidden, ChildOf(root))).id();
    commands.spawn((ImageNode { image: tri, color: hex("#E03030b0"), ..default() }, Node { position_type: PositionType::Absolute, left: Val::Px(-26.0), top: Val::Vh(-32.0), width: Val::Px(52.0), height: Val::Px(30.0), ..default() }, ChildOf(coin)));
}

#[allow(clippy::type_complexity)]
pub(super) fn tenir(time: Res<Time>, me: Res<Moi>, main: Res<Main>, armes: Res<Armes>, mut v: ResMut<Visee>, mut rings: ResMut<Assets<Anneau>>, bots: Query<(&Bot, &Vie)>,
    mut nodes: Query<(&A, Option<&mut Visibility>, Option<&MaterialNode<Anneau>>, Option<&mut BackgroundColor>, Option<&mut UiTransform>, Option<&Children>)>, mut imgs: Query<&mut ImageNode>) {
    let dt = time.delta_secs().min(0.1);
    let corps = me.corps.and_then(|m| bots.iter().find(|(b, _)| b.hors && b.sp == m.sp));
    let dead = corps.is_some_and(|(_, v)| v.dead.is_some());
    let armed = corps.is_none_or(|(b, v)| v.dead.is_none() && ((2..4).any(|k| v.has[k] && v.bouts[k].gone.is_none()) || armes.especes[b.sp].shot.mouth)); // an arm to throw with, or a mouth
    let ring = if main.away >= 3 { 0.0 } else if main.plein > 0.0 { 1.0 - main.ready / main.plein } else { 1.0 }; // full when it can throw again
    if v.touche > 0.0 { v.touche -= dt; if v.touche <= 0.0 { v.tue = false; } }
    let vient = v.vient.as_mut().and_then(|(at, t)| { *t -= dt; (*t > 0.0).then_some((*at, *t)) });
    if vient.is_none() { v.vient = None; }
    let show = |vis: Option<Mut<Visibility>>, on: bool| if let Some(mut vis) = vis { vis.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden }); };
    for (a, vis, mat, bg, tr, kids) in &mut nodes {
        match a {
            A::Oui => show(vis, armed),
            A::Non => show(vis, !armed && !dead),
            A::Anneau => if let Some(m) = mat && let Some(mut m) = rings.get_mut(&m.0) && m.p.x != ring { m.p.x = ring; },
            A::Coup => show(vis, v.touche > 0.0),
            A::Marque => if let Some(mut bg) = bg { bg.0 = if v.tue { hex("#FF4A4A") } else { Color::WHITE }; },
            A::Coin => {
                show(vis, vient.is_some());
                if let (Some((at, t)), Some(mut tr)) = (vient, tr) {
                    tr.rotation = Rot2::radians(me.yaw - (me.x - at.x).atan2(me.z - at.y));
                    for k in kids.into_iter().flatten() { if let Ok(mut i) = imgs.get_mut(*k) { i.color.set_alpha(t.min(1.0) * 0.69); } }
                }
            }
        }
    }
}
