// Bottom left, the walker's card (vignette.js #vie, card(), the E and R lines): its doll in the medal (heros/poupee.rs), its nick and « Espèce · build », the heart,
// the life bar (lost life pale a moment then draining, a notch every 10, green / orange / red blinking), « 123 / 180 », the E action and the R weapon
// with their wait as a dark pie and its seconds (a gold pulse when ready), where it stands (home ×1,25 / far ×0,85) and its boon with its time left.
// A blow shakes the card (ouch). Hidden without a body.
use bevy::{prelude::*, ui::UiTransform};
use super::{anneau::Anneau, edge, glass, hex, mix, ombre, Cartes, Hud, Look};
use crate::{armes2::{Recharge, ARME2}, bonus::Don, bots::Bot, marche::{sol::Sol, Moi}, pouvoirs::{Pouvoir, ACTS}, regles::{Regles, ZONES}, tirs::{coups::Vie, Armes}};

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum V { Panel, Medal, Nick, Tag, Heart, Bar, Fill, Lag, Num, Max, Btn(u8), Ico(u8), Pie(u8), Sec(u8), Label(u8), Terre, Boon }

const PX: f32 = 1.7; // the bar's pixels per life point

pub(super) fn poser(mut commands: Commands, look: Res<Look>, mut pies: ResMut<Assets<Anneau>>, root: Query<Entity, With<Hud>>) {
    let Ok(root) = root.single() else { return };
    let big = |px: f32| (look.fredoka(px, 600), TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#000000b3") });
    let panel = commands.spawn((V::Panel, Node { position_type: PositionType::Absolute, left: Val::Px(16.0), bottom: Val::Px(16.0), column_gap: Val::Px(12.0), align_items: AlignItems::FlexEnd,
        padding: UiRect::new(Val::Px(6.0), Val::Px(18.0), Val::Px(10.0), Val::Px(12.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() },
        glass(), edge(), ombre(), UiTransform::default(), Visibility::Hidden, ChildOf(root))).id();
    // the medal (vignette.js .medal 104 × 118), the doll overflowing it upward (#doll 142 × 181, bottom −4); the face when there is no doll (no heroes)
    commands.spawn((Node { width: Val::Px(104.0), height: Val::Px(118.0), flex_shrink: 0.0, ..default() }, ChildOf(panel)))
        .with_child((V::Medal, ImageNode::default(), Node { position_type: PositionType::Absolute, left: Val::Px(-19.0), bottom: Val::Px(-4.0), width: Val::Px(142.0), height: Val::Px(181.0), ..default() }));
    let info = commands.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), padding: UiRect::bottom(Val::Px(2.0)), ..default() }, ChildOf(panel))).id();
    let nom = commands.spawn((Node { column_gap: Val::Px(10.0), align_items: AlignItems::Baseline, ..default() }, ChildOf(info))).id();
    commands.spawn((V::Nick, Text::default(), big(26.0), ChildOf(nom)));
    commands.spawn((V::Tag, Text::default(), look.fredoka(11.0, 500), Node { padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() }, BorderColor::default(), BackgroundColor::default(), ChildOf(nom)));
    let pv = commands.spawn((Node { column_gap: Val::Px(8.0), align_items: AlignItems::Center, ..default() }, ChildOf(info))).id();
    commands.spawn((V::Heart, ImageNode::new(look.img("coeur")), Node { width: Val::Px(22.0), height: Val::Px(22.0), ..default() }, UiTransform::default(), ChildOf(pv)));
    let bar = commands.spawn((V::Bar, Node { height: Val::Px(10.0), border_radius: BorderRadius::all(Val::Px(6.0)), overflow: Overflow::clip(), ..default() }, BackgroundColor(hex("#ffffff1f")), ChildOf(pv))).id();
    let piece = |w: f32| Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), width: Val::Percent(w), border_radius: BorderRadius::right(Val::Px(6.0)), ..default() };
    commands.spawn((V::Lag, piece(100.0), BackgroundColor(hex("#ffe9a0")), ChildOf(bar)));
    commands.spawn((V::Fill, piece(100.0), BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::auto(hex("#a6f590")), ColorStop::auto(hex("#4fc94a"))])), ChildOf(bar)));
    for i in 1..40 { commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(i as f32 * 10.0 * PX - 1.0), top: Val::Px(0.0), bottom: Val::Px(0.0), width: Val::Px(1.0), ..default() }, BackgroundColor(hex("#1c162680")), ChildOf(bar))); } // a notch every 10 life
    commands.spawn((V::Num, Text::default(), big(24.0), Node { margin: UiRect::left(Val::Px(4.0)), ..default() }, ChildOf(pv))).with_child((V::Max, TextSpan::default(), look.fredoka(13.0, 500), TextColor(hex("#cfc6dc"))));
    let bas = commands.spawn((Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, flex_wrap: FlexWrap::Wrap, row_gap: Val::Px(6.0), ..default() }, ChildOf(info))).id();
    for k in 0..2u8 { // E, then R
        let line = commands.spawn((Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() }, ChildOf(bas))).id();
        let btn = commands.spawn((V::Btn(k), Node { width: Val::Px(40.0), height: Val::Px(40.0), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::MAX, ..default() }, BorderColor::default(), BackgroundColor::default(), BoxShadow::default(), ChildOf(line))).id();
        commands.spawn((V::Ico(k), ImageNode::default(), Node { position_type: PositionType::Absolute, left: Val::Px(5.5), top: Val::Px(5.5), width: Val::Px(26.0), height: Val::Px(26.0), ..default() }, ChildOf(btn)));
        commands.spawn((V::Pie(k), MaterialNode(pies.add(Anneau::new(0.0, -1.0, 1.0, hex("#1c1626c0")))), Node { position_type: PositionType::Absolute, left: Val::Px(-1.5), top: Val::Px(-1.5), width: Val::Px(40.0), height: Val::Px(40.0), ..default() }, ChildOf(btn)));
        commands.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, ChildOf(btn)))
            .with_child((V::Sec(k), Text::default(), big(17.0)));
        commands.spawn((V::Label(k), Text::default(), look.fredoka(15.0, 500), TextColor::WHITE, ChildOf(line)));
    }
    let pill = || (Text::default(), look.fredoka(11.0, 500), Node { padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(8.0)), display: Display::None, ..default() }, BorderColor::default(), BackgroundColor::default());
    commands.spawn((V::Terre, pill(), ChildOf(bas)));
    commands.spawn((V::Boon, pill(), ChildOf(bas)));
}

// what card() keeps from frame to frame: the life shown pale (lag), its hold, the last life, the card's species and build, the shake
#[derive(Default)]
pub(super) struct Etat { lag: f32, hold: f32, last: f32, sp: Option<usize>, ouch: f32 }

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn tenir(time: Res<Time>, me: Res<Moi>, c: Res<Cartes>, look: Res<Look>, armes: Res<Armes>, sol: Res<Sol>, regles: Option<Res<Regles>>, mut pies: ResMut<Assets<Anneau>>, poupee: Option<Res<crate::heros::Poupee>>,
    bots: Query<(&Bot, &Vie, Option<&Pouvoir>, Option<&Recharge>, Option<&Don>)>, mut e: Local<Etat>,
    mut nodes: Query<(&V, Option<&mut Node>, Option<&mut Text>, Option<&mut TextSpan>, Option<&mut TextColor>, Option<&mut BackgroundColor>, Option<&mut BorderColor>, Option<&mut ImageNode>, Option<&mut UiTransform>, Option<&mut Visibility>, Option<&mut BoxShadow>, Option<&MaterialNode<Anneau>>, Option<&mut BackgroundGradient>)>) {
    let dt = time.delta_secs().min(0.1);
    let t = time.elapsed_secs();
    let corps = me.corps.and_then(|m| bots.iter().find(|(b, ..)| b.hors && b.sp == m.sp));
    let Some((b, v, pouvoir, recharge, don)) = corps else {
        for (n, .., vis, _, _, _) in &mut nodes { if *n == V::Panel && let Some(mut vis) = vis { vis.set_if_neq(Visibility::Hidden); } }
        e.sp = None;
        return;
    };
    let sp = b.sp;
    let a = &armes.especes[sp];
    let (life, full) = (v.life.max(0.0), a.build.life);
    let k = life / full;
    let nouveau = e.sp != Some(sp);
    if nouveau { (e.sp, e.lag, e.last) = (Some(sp), k, life); }
    if life < e.last - 0.01 { e.hold = 0.5; e.ouch = 0.3; }
    e.last = life;
    if k >= e.lag { e.lag = k; } else { e.hold -= dt; if e.hold < 0.0 { e.lag = k.max(e.lag - dt * 0.7); } } // the lost life stays pale a moment, then drains
    e.ouch = (e.ouch - dt).max(0.0);
    let etat = if k > 0.5 { 0 } else if k > 0.25 { 1 } else { 2 };
    let hue = c.hue(sp);
    let acted = pouvoir.map_or(0.0, |p| p.acted);
    let r2 = recharge.map_or(0.0, |r| r.0);
    let waits = [(acted, ACTS[sp]), (r2, ARME2[sp].every)];
    let turf = regles.as_ref().map_or(0, |r| r.turf(&sol, sp, Vec2::new(b.x, b.z)));
    let pris = turf == 1 && sol.zone(b.x, b.z) != Some(ZONES[sp]); // a region its team took
    let boon = don.and_then(|d| d.sorte.filter(|_| d.t > 0.0).map(|s| (s as usize, d.t.ceil() as i32)));
    for (n, node, text, span, color, bg, border, img, tr, vis, shadow, pie, grad) in &mut nodes {
        match *n {
            V::Panel => {
                if let Some(mut vis) = vis { vis.set_if_neq(Visibility::Inherited); }
                if let Some(mut tr) = tr { // vignette.js @keyframes ouch, 0.3 s
                    let u = 1.0 - e.ouch / 0.3;
                    let (x, y, r) = if e.ouch <= 0.0 { (0.0, 0.0, 0.0) } else if u < 0.2 { (-5.0 * u / 0.2, 2.0 * u / 0.2, -u / 0.2) } else if u < 0.5 { let w = (u - 0.2) / 0.3; (-5.0 + 9.0 * w, 2.0 - 4.0 * w, -1.0 + 2.0 * w) } else if u < 0.8 { let w = (u - 0.5) / 0.3; (4.0 - 6.0 * w, -2.0 + 3.0 * w, 1.0 - w) } else { let w = (u - 0.8) / 0.2; (-2.0 + 2.0 * w, 1.0 - w, 0.0) };
                    tr.translation = Val2::px(x, y); tr.rotation = Rot2::degrees(r);
                }
            }
            V::Medal => if nouveau && let Some(mut img) = img { img.image = poupee.as_ref().map_or_else(|| look.tete(&c, sp), |p| p.img.clone()); },
            V::Nick => if nouveau && let Some(mut tx) = text { tx.0 = c.especes[sp].nick.clone(); },
            V::Tag => if nouveau {
                if let Some(mut tx) = text { tx.0 = format!("{} · {}", c.especes[sp].name, a.build.name).to_uppercase(); }
                if let Some(mut bd) = border { *bd = BorderColor::all(mix(hue, Color::WHITE, 0.7)); }
                if let Some(mut bg) = bg { bg.0 = hue.with_alpha(0.3); }
            },
            V::Heart => if let Some(mut tr) = tr { // @keyframes beat, 0.6 s, when low
                let u = (t / 0.6).fract();
                let s = if etat < 2 { 1.0 } else if u < 0.15 { 1.0 + 0.25 * u / 0.15 } else if u < 0.3 { 1.25 - 0.25 * (u - 0.15) / 0.15 } else if u < 0.45 { 1.0 + 0.15 * (u - 0.3) / 0.15 } else { 1.15 - 0.15 * ((u - 0.45) / 0.55).min(1.0) };
                tr.scale = Vec2::splat(s);
            },
            V::Bar => if nouveau && let Some(mut node) = node { node.width = Val::Px(full * PX); },
            V::Fill => {
                if let Some(mut node) = node { node.width = Val::Percent(k * 100.0); }
                if let Some(mut g) = grad {
                    let (a0, a1) = [("#a6f590", "#4fc94a"), ("#ffd08a", "#f29a2e"), ("#ff9a8a", "#e0443a")][etat];
                    let flash = if etat == 2 && (t / 0.25) as i32 % 2 == 1 { 1.5 } else { 1.0 }; // @keyframes bat, steps(2)
                    let lit = |s: &str| { let c = hex(s).to_linear(); Color::from(LinearRgba::rgb(c.red * flash, c.green * flash, c.blue * flash)) };
                    *g = BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::auto(lit(a0)), ColorStop::auto(lit(a1))]));
                }
            }
            V::Lag => if let Some(mut node) = node { node.width = Val::Percent(e.lag * 100.0); },
            V::Num => if let Some(mut tx) = text { let s = format!("{}", life.ceil() as i32); if tx.0 != s { tx.0 = s; } },
            V::Max => if nouveau && let Some(mut s) = span { s.0 = format!(" / {full}"); },
            V::Btn(i) => {
                if nouveau {
                    if let Some(mut bd) = border { *bd = BorderColor::all(mix(hue, Color::WHITE, 0.55)); }
                    if let Some(mut bg) = bg { bg.0 = hue.with_alpha(0.55); }
                }
                if let Some(mut sh) = shadow { // @keyframes ready, 1.4 s: a gold ring and glow
                    let g = if waits[i as usize].0 <= 0.0 { (1.0 - (((t / 1.4).fract() - 0.5).abs() * 2.0)).max(0.0) } else { 0.0 };
                    *sh = if g > 0.0 { BoxShadow(vec![ShadowStyle { color: hex("#FFD84A").with_alpha(0.4 * g), spread_radius: Val::Px(3.0 * g), ..default() }, ShadowStyle { color: hex("#FFD84A").with_alpha(0.6 * g), blur_radius: Val::Px(14.0 * g), ..default() }]) } else { BoxShadow::default() };
                }
            }
            V::Ico(i) => if nouveau && let Some(mut img) = img { img.image = look.img(&if i == 0 { format!("e-{}", c.especes[sp].name.to_lowercase()) } else { format!("r-{}", ARME2[sp].w) }); },
            V::Pie(i) => if let Some(m) = pie && let Some(mut m) = pies.get_mut(&m.0) { let (w, all) = waits[i as usize]; let f = (w / all).clamp(0.0, 1.0); if m.p.x != f { m.p.x = f; } },
            V::Sec(i) => if let Some(mut tx) = text { let w = waits[i as usize].0; let s = if w > 0.0 { format!("{}", w.ceil() as i32) } else { String::new() }; if tx.0 != s { tx.0 = s; } },
            V::Label(i) => {
                if nouveau && let Some(mut tx) = text { tx.0 = if i == 0 { c.especes[sp].action.clone() } else { ARME2[sp].nom.to_string() }; }
                if let Some(mut col) = color { col.0 = if waits[i as usize].0 > 0.0 { hex("#a99cba") } else { Color::WHITE }; }
            }
            V::Terre => {
                if let Some(mut node) = node { node.display = if turf == 0 { Display::None } else { Display::Flex }; }
                if let Some(mut tx) = text { let s = match turf { 1 if pris => "Conquis · ×1,25", 1 => "Chez soi · ×1,25", _ => "Terre adverse · ×0,85" }; if tx.0 != s { tx.0 = s.into(); } }
                let (b0, b1) = if turf == 1 { ("#7fe08a", "#3a9a4659") } else { ("#ff8a76", "#c0402e59") };
                if let Some(mut bd) = border { *bd = BorderColor::all(hex(b0)); }
                if let Some(mut bg) = bg { bg.0 = hex(b1); }
            }
            V::Boon => {
                if let Some(mut node) = node { node.display = if boon.is_some() { Display::Flex } else { Display::None }; }
                if let Some((s, left)) = boon {
                    let (nick, css, ..) = &c.bonus[s];
                    if let Some(mut tx) = text { let s = format!("{nick} · {}:{:02}", left / 60, left % 60); if tx.0 != s { tx.0 = s; } }
                    if let Some(mut bd) = border { *bd = BorderColor::all(hex(css)); }
                    if let Some(mut bg) = bg { bg.0 = hex(css).with_alpha(0.35); }
                }
            }
        }
    }
}
