// Lot 4b, the maps (vignette.js world(), maps(), sites(), gem(), #grande): top right the world map (440 units, ~145 px) with the kills under it
// and the close map (720 units = 120 m round the walker, ~306 px); on M, while the shield holds, the big world map in the middle.
// The ground is carte.js's rounded picture (assets/hud/carte-sol.png, 4 px a metre), the close map a window cut out of it.
// The marks are nodes from pools, placed at 20 Hz as the JS draws its canvases: monuments (a flag, the owner's face close up, the taking's arc),
// hearts and boons, everyone (a dot far, a face and a name close, a pointer on the edge for one out of it; a mirage's fakes too, for its foes),
// the orb, the walker's arrow with its gold pulse; the regions' names on the big map.
// shortcut: names wear a shadow, not the canvas's dark stroke; the big map's blue glow does not breathe; the orb has no purple halo
use bevy::{prelude::*, ui::UiTransform};
use super::{anneau::Anneau, fil::Morts, hex, Cartes, Hud, Look};
use crate::{bonus::Bonus, bots::Bot, bouclier::Bouclier, marche::Moi, monstres::{Monstres, Orbe}, pouvoirs::Leurre, regles::Regles, tirs::coups::Vie};

const HALF: f32 = 165.0; // the box shown, the cells' edges (index.html data-box)
const NEAR_R: f32 = 60.0; // the close map: 120 m a side
const RING_R: f32 = 4.0;
const DARK: &str = "#241a2c";

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Plan { Monde, Pres, Grande }
impl Plan {
    fn w(self) -> f32 { if self == Plan::Pres { 720.0 } else { 440.0 } } // the canvas's own units
}
#[derive(Clone, Copy, PartialEq)]
enum K { Site, Prog, Proprio, Region, Coeur, Don, Pointe, Tete, Nom, Pouls, Fleche, Orbe }
const POOLS: [(K, usize); 12] = [(K::Site, 6), (K::Prog, 6), (K::Proprio, 6), (K::Region, 5), (K::Coeur, 16), (K::Don, 16), (K::Pointe, 16), (K::Tete, 16), (K::Nom, 16), (K::Pouls, 1), (K::Fleche, 1), (K::Orbe, 1)];
#[derive(Component)]
pub(super) struct Mq(Plan, K, usize);
#[derive(Component)]
pub(super) struct Cadre(Plan);
#[derive(Component)]
pub(super) struct Grande;
#[derive(Component)]
pub(super) struct Temps;
#[derive(Component)]
pub(super) struct Mot; // a name's words, in its mark's box

// where a mark goes, in its map's units: centre, size, turn, and what it shows
#[derive(Default)]
struct Pose { c: Vec2, d: Vec2, rot: f32, tint: Option<Color>, fond: Option<Color>, bord: Option<(f32, Color)>, out: Option<(f32, Color)>, img: Option<Handle<Image>>, mot: Option<(String, f32, f32)>, arc: Option<(f32, f32, f32, Color)> }

pub(super) fn poser(mut commands: Commands, look: Res<Look>, mut rings: ResMut<Assets<Anneau>>, root: Query<Entity, With<Hud>>) {
    let Ok(root) = root.single() else { return };
    let edge = BorderColor::all(hex("#ffffff4d"));
    let droite = commands.spawn((Node { position_type: PositionType::Absolute, right: Val::Px(12.0), top: Val::Px(12.0), column_gap: Val::Px(8.0), align_items: AlignItems::FlexStart, ..default() }, ChildOf(root))).id();
    let gauche = commands.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, row_gap: Val::Px(8.0), ..default() }, ChildOf(droite))).id();
    // 15 % smaller (vignette.js #droite zoom 0.85: the orb's line ran over them)
    let frame = |w: f32, max: f32| Node { width: Val::Vh(w * 0.85), max_width: Val::Px(max * 0.85), aspect_ratio: Some(1.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(12.0)), overflow: Overflow::clip(), ..default() };
    let monde = commands.spawn((Cadre(Plan::Monde), frame(21.0, 170.0), ImageNode::new(look.img("carte-sol")), edge.clone(), ChildOf(gauche))).id();
    commands.spawn((Morts, Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, row_gap: Val::Px(6.0), ..default() }, ChildOf(gauche)));
    let pres = commands.spawn((Cadre(Plan::Pres), frame(44.0, 360.0), ImageNode::new(look.img("carte-sol")), BackgroundColor(hex("#1a1220")), edge.clone(), ChildOf(droite))).id();
    // the big map: a veil, a box with its title and the shield's seconds, the map, a word under it
    let voile = commands.spawn((Grande, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
        BackgroundColor(hex("#1c162680")), BoxShadow::new(hex("#4ab0ffc0"), Val::ZERO, Val::ZERO, Val::ZERO, Val::Px(160.0)), GlobalZIndex(5), Visibility::Hidden, ChildOf(root))).id();
    let boite = commands.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(8.0), padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(12.0), Val::Px(10.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() },
        BackgroundColor(hex("#1c1626d0")), edge.clone(), BoxShadow::new(hex("#00000088"), Val::ZERO, Val::Px(10.0), Val::ZERO, Val::Px(40.0)), ChildOf(voile))).id();
    commands.spawn((Node { width: Val::Percent(100.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(16.0), ..default() }, ChildOf(boite))).with_children(|h| {
        h.spawn((Text::new("Carte du monde"), look.fredoka(26.0, 600), TextColor(hex(super::GOLD)), TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#000000b3") }));
        h.spawn((Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(12.0)), ..default() }, BackgroundColor(hex("#4ab0ff"))))
            .with_child((Temps, Text::default(), look.fredoka(17.0, 600), TextColor(hex("#0e2a44"))));
    });
    let grande = commands.spawn((Cadre(Plan::Grande), Node { width: Val::Vh(80.0), max_width: Val::Vw(88.0), aspect_ratio: Some(1.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(12.0)), overflow: Overflow::clip(), ..default() },
        ImageNode::new(look.img("carte-sol")), edge, ChildOf(boite))).id();
    commands.spawn((Text::new("Intouchable mais immobile tant que la carte est ouverte"), look.fredoka(14.0, 500), TextColor(hex("#c9bfdc")), ChildOf(boite)));
    // the pools, in drawing order
    for (plan, p) in [(Plan::Monde, monde), (Plan::Pres, pres), (Plan::Grande, grande)] {
        for (k, n) in POOLS {
            for i in 0..n {
                let mut e = commands.spawn((Mq(plan, k, i), Node { position_type: PositionType::Absolute, ..default() }, Visibility::Hidden, ChildOf(p)));
                match k {
                    K::Prog => { e.insert(MaterialNode(rings.add(Anneau::new(0.0, 0.7, 1.0, Color::WHITE)))); }
                    // a box centred on the spot, its words in the middle (bevy_text centres lines on the longest, not on the node)
                    K::Region | K::Nom => { e.insert(Node { position_type: PositionType::Absolute, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                        .with_child((Mot, Text::default(), look.fredoka(13.0, 600), TextColor::WHITE, TextLayout::no_wrap(), TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#241a2cdd") })); }
                    K::Pouls => { e.insert((BorderColor::all(Color::NONE), BackgroundColor(Color::NONE))); }
                    K::Tete | K::Proprio => { e.insert((ImageNode::default(), BackgroundColor(Color::NONE), BorderColor::all(Color::NONE), Outline::default())); }
                    _ => { e.insert((ImageNode::default(), UiTransform::default())); }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn tenir(time: Res<Time>, me: Res<Moi>, c: Res<Cartes>, look: Res<Look>, r: Res<Regles>, (mo, bonus, bouclier): (Option<Res<Monstres>>, Option<Res<Bonus>>, Option<Res<Bouclier>>),
    bots: Query<(&Bot, &Vie)>, leurres: Query<&Leurre>, mut rings: ResMut<Assets<Anneau>>, mut t: Local<f32>,
    mut cadres: Query<(&Cadre, &ComputedNode, &mut ImageNode), Without<Mq>>, mut grande: Query<&mut Visibility, (With<Grande>, Without<Mq>)>, mut temps: Query<&mut Text, (With<Temps>, Without<Mq>, Without<Mot>)>, mut mots: Query<(&ChildOf, &mut Text, &mut TextFont), (With<Mot>, Without<Temps>)>,
    mut mqs: Query<(Entity, &Mq, &mut Node, &mut Visibility, Option<&mut ImageNode>, Option<&mut UiTransform>, Option<&mut BackgroundColor>, Option<&mut BorderColor>, Option<&mut Outline>, Option<&MaterialNode<Anneau>>), (Without<Cadre>, Without<Grande>, Without<Temps>)>) {
    let ouverte = bouclier.as_ref().is_some_and(|b| b.on);
    if let Ok(mut v) = grande.single_mut() { v.set_if_neq(if ouverte { Visibility::Inherited } else { Visibility::Hidden }); }
    *t += time.delta_secs();
    if *t < 0.05 { return; } // 20 Hz, as the JS: nobody sees more on a map
    *t = 0.0;
    if let (Some(b), Ok(mut tx)) = (&bouclier, temps.single_mut()) && b.on { tx.0 = format!("Bouclier · {} s", b.t.ceil() as i32); }
    let moi = me.corps.map(|m| m.sp);
    let mates = |a: usize, b: usize| c.especes[a].home == c.especes[b].home;
    let pulse = (time.elapsed_secs() / 0.9).fract();
    let (cx, cz) = (me.x.clamp(-HALF + NEAR_R, HALF - NEAR_R), me.z.clamp(-HALF + NEAR_R, HALF - NEAR_R));
    // everyone shown: the bodies (not the walker's own, its arrow says it), a mirage's fakes for its foes
    let mut gens: Vec<(usize, f32, f32, bool)> = bots.iter().filter(|(b, _)| !b.hors).map(|(b, v)| (b.sp, b.x, b.z, v.dead.is_some())).collect();
    gens.extend(leurres.iter().filter(|l| !l.moi && !moi.is_some_and(|m| mates(m, l.sp))).map(|l| (l.sp, l.p.x, l.p.z, false)));
    let orbe = mo.as_ref().filter(|m| matches!(m.orbe, Orbe::Libre | Orbe::Portee(_))).map(|m| (m.at.x, m.at.z, m.u));

    let mut poses: std::collections::HashMap<(u8, u8, usize), Pose> = Default::default();
    for plan in [Plan::Monde, Plan::Pres, Plan::Grande] {
        if plan == Plan::Grande && !ouverte { continue; }
        let pres = plan == Plan::Pres;
        let k = if pres { 360.0 / NEAR_R } else { 440.0 / (2.0 * HALF) };
        let at = |x: f32, z: f32| if pres { Vec2::new(360.0 + (x - cx) * k, 360.0 + (z - cz) * k) } else { Vec2::new((x + HALF) * k, (z + HALF) * k) };
        let w = plan.w();
        let mut put = |kk: K, i: usize, p: Pose| { poses.insert((plan as u8, kk as u8, i), p); };
        // the monuments: a flag on the world maps, the owner's face close up; the taking's arc in the taker's colour
        for (i, m) in r.anneaux.iter().enumerate() {
            let p = at(m.x, m.z);
            if p.x < -40.0 || p.x > w + 40.0 || p.y < -40.0 || p.y > w + 40.0 { continue; }
            let rr = if pres { (RING_R * k).max(16.0) } else { 11.0 };
            let hue = m.owner.map_or(hex("#e8e0f0"), |o| c.hue(o));
            put(K::Site, i, Pose { c: p, d: Vec2::splat(rr * 2.4), tint: Some(hue), img: Some(look.img(if pres && m.owner.is_some() { "carte-octo" } else { "carte-site" })), ..default() });
            if pres && let Some(o) = m.owner { put(K::Proprio, i, Pose { c: p, d: Vec2::splat(rr * 1.7), img: Some(look.tete(&c, o)), ..default() }); }
            if m.prog > 0.0 {
                let (lw, rp) = if pres { (7.0, rr + 7.0) } else { (4.0, rr + 5.0) };
                let half = rp + lw / 2.0;
                put(K::Prog, i, Pose { c: p, d: Vec2::splat(2.0 * half), arc: Some((m.prog, (rp - lw / 2.0) / half, 1.0, m.by.map_or(Color::WHITE, |b| c.hue(b)))), ..default() });
            }
        }
        if plan == Plan::Grande {
            for (i, (z, s)) in c.spots.iter().enumerate() {
                let name = c.regions.get(z).map_or(z.as_str(), |n| n.0.as_str());
                put(K::Region, i, Pose { c: at(s[0], s[1]), d: Vec2::new(200.0, 18.0), mot: Some((name.to_string(), 13.0, 1.0)), ..default() });
            }
        }
        // hearts and boons: on the close map and the big one, a taken one not shown
        if plan != Plan::Monde && let Some(b) = &bonus {
            let near = |p: Vec2| !pres || (p.x > -20.0 && p.x < 740.0 && p.y > -20.0 && p.y < 740.0);
            for (i, h) in b.coeurs.iter().enumerate().filter(|(_, h)| h.gone <= 0.0) {
                let p = at(h.p.x, h.p.z);
                if near(p) { put(K::Coeur, i, Pose { c: p, d: Vec2::splat(if pres { 40.0 } else { 9.0 }), img: Some(look.img("coeur")), ..default() }); }
            }
            for (i, o) in b.dons.iter().enumerate().filter(|(_, o)| o.gone <= 0.0) {
                let (p, Some(s)) = (at(o.p.x, o.p.z), o.sorte) else { continue };
                if near(p) { put(K::Don, i, Pose { c: p, d: if pres { Vec2::new(24.0, 28.0) } else { Vec2::new(10.0, 12.0) }, tint: Some(hex(&c.bonus[s as usize].1)), img: Some(look.img("carte-losange")), ..default() }); }
            }
        }
        // everyone: a dot ringed on the world map, a face on the big one, on the close map a face and its name, one off it on the edge toward it
        let wv = at(me.x, me.z);
        for (i, &(sp, x, z, dead)) in gens.iter().enumerate() {
            let p = at(x, z);
            let hue = if dead { hex("#777777") } else { c.hue(sp) };
            match plan {
                Plan::Monde => put(K::Tete, i, Pose { c: p, d: Vec2::splat(35.5), fond: Some(hue), bord: Some((3.5, Color::WHITE)), out: Some((1.75, hex(DARK))), ..default() }),
                Plan::Grande => {
                    let mate = moi.is_some_and(|m| mates(m, sp));
                    let (lw, col) = if mate { (3.0, Color::WHITE) } else { (1.5, hex(DARK)) };
                    put(K::Tete, i, Pose { c: p, d: Vec2::splat(18.0 + lw), fond: Some(hue), bord: Some((lw, col)), img: (!dead).then(|| look.tete(&c, sp)), ..default() });
                }
                Plan::Pres => {
                    let (d, out) = (p - wv, p.x < 0.0 || p.x > 720.0 || p.y < 0.0 || p.y > 720.0);
                    let rr = if out { 40.0 } else { 58.0 };
                    let q = if out { // on the line from the walker to it
                        let m = rr + 12.0;
                        let tx = if d.x != 0.0 { ((if d.x > 0.0 { 720.0 - m } else { m }) - wv.x) / d.x } else { f32::INFINITY };
                        let ty = if d.y != 0.0 { ((if d.y > 0.0 { 720.0 - m } else { m }) - wv.y) / d.y } else { f32::INFINITY };
                        (wv + d * tx.min(ty)).clamp(Vec2::splat(m), Vec2::splat(720.0 - m))
                    } else { Vec2::new(p.x.clamp(rr + 4.0, 720.0 - rr - 4.0), p.y.clamp(rr + 4.0, 720.0 - rr - 30.0)) };
                    let a = if dead { 0.6 } else { 1.0 };
                    if out {
                        let ang = d.y.atan2(d.x);
                        put(K::Pointe, i, Pose { c: q + Vec2::from_angle(ang) * (rr + 4.5), d: Vec2::new(13.0, 2.0 * (rr - 2.0) * 0.5f32.sin()), rot: ang, tint: Some(if dead { hex("#8a8a8a") } else { c.hue(sp) }.with_alpha(a)), img: Some(look.img("carte-pointe")), ..default() });
                    }
                    let face = if dead { Color::srgba(0.55, 0.55, 0.55, 0.6) } else { Color::WHITE };
                    put(K::Tete, i, Pose { c: q, d: Vec2::splat(2.0 * rr + 3.0), fond: Some(hex("#3b3049").with_alpha(a)), bord: Some((3.0, if dead { Color::srgba(0.5, 0.5, 0.5, 0.6) } else { c.hue(sp) })), tint: Some(face), img: Some(look.tete(&c, sp)), ..default() });
                    if !out { put(K::Nom, i, Pose { c: q + Vec2::new(0.0, rr + 13.0), d: Vec2::new(260.0, 34.0), mot: Some((c.especes[sp].nick.clone(), 24.0, a)), ..default() }); }
                }
            }
        }
        // the walker, over all: its arrow (twice as big on the small world map), a gold ring pulsing
        let kk = match plan { Plan::Monde => 1.6, Plan::Grande => 0.6, Plan::Pres => 1.25 };
        let rp = kk * (18.0 + 22.0 * pulse);
        put(K::Pouls, 0, Pose { c: wv, d: Vec2::splat(2.0 * rp + kk * 3.0), bord: Some((kk * 3.0, Color::srgba(1.0, 224.0 / 255.0, 64.0 / 255.0, (1.0 - pulse) * 0.9))), ..default() });
        put(K::Fleche, 0, Pose { c: wv + Vec2::new(0.0, 0.0), d: Vec2::splat(52.0 * kk), rot: -me.yaw, img: Some(look.img("carte-fleche")), ..default() });
        if let Some((x, z, u)) = orbe {
            let rr = if plan == Plan::Monde { 9.0 } else { 13.0 } * (1.0 + 0.12 * (u * 5.0).sin());
            put(K::Orbe, 0, Pose { c: at(x, z), d: Vec2::splat(rr * 2.4), img: Some(look.img("carte-orbe")), ..default() });
        }
    }
    // the frames' scale (logical px a unit), the close map's window in the ground (4 px a metre)
    let mut s = [0.0f32; 3];
    for (cadre, cn, mut img) in &mut cadres {
        s[cadre.0 as usize] = cn.size().x * cn.inverse_scale_factor() / cadre.0.w();
        if cadre.0 == Plan::Pres { let o = Vec2::new(cx - NEAR_R + HALF, cz - NEAR_R + HALF) * 4.0; img.rect = Some(Rect::from_corners(o, o + Vec2::splat(8.0 * NEAR_R))); }
    }
    let mut dits = std::collections::HashMap::new();
    for (e, mq, mut node, mut vis, img, tr, fond, bord, out, mat) in &mut mqs {
        let Some(p) = poses.remove(&(mq.0 as u8, mq.1 as u8, mq.2)) else { vis.set_if_neq(Visibility::Hidden); continue };
        let k = s[mq.0 as usize];
        vis.set_if_neq(Visibility::Inherited);
        let (c0, d) = (p.c * k, p.d * k);
        node.left = Val::Px(c0.x - d.x / 2.0); node.top = Val::Px(c0.y - d.y / 2.0); node.width = Val::Px(d.x); node.height = Val::Px(d.y);
        if p.bord.is_some() || p.fond.is_some() { node.border_radius = BorderRadius::MAX; }
        if let Some((b, _)) = p.bord { node.border = UiRect::all(Val::Px(b * k)); }
        if let Some(mut im) = img {
            if let Some(h) = p.img { if im.image != h { im.image = h; } im.color = p.tint.unwrap_or(Color::WHITE); } else { im.color = Color::NONE; }
        }
        if let Some(mut tr) = tr { tr.rotation = Rot2::radians(p.rot); }
        if let (Some(mut f), Some(col)) = (fond, p.fond) { f.0 = col; }
        if let (Some(mut b), Some((_, col))) = (bord, p.bord) { *b = BorderColor::all(col); }
        if let Some(mut o) = out { *o = p.out.map_or(Outline::default(), |(w, col)| Outline::new(Val::Px(w * k), Val::ZERO, col)); }
        if let Some((m, px, _)) = p.mot { dits.insert(e, (m, bevy::text::FontSize::Px((px * k).round().max(6.0)))); } // shortcut: a dead one's name keeps full white (its face greys)
        if let (Some(h), Some((v, r0, r1, col))) = (mat, p.arc) && let Some(mut m) = rings.get_mut(&h.0) { *m = Anneau::new(v, r0, r1, col); }
    }
    for (p, mut tx, mut f) in &mut mots {
        let Some((m, px)) = dits.remove(&p.parent()) else { continue };
        if tx.0 != m { tx.0 = m; }
        if f.font_size != px { f.font_size = px; }
    }
}
