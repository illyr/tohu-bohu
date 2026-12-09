// Top right under the world map, the kills (vignette.js #morts, note(), slain()): a line per death, 5 at most, sliding in, gone after 9 s: the killer's face and nick
// (« Toi » for the walker), the way it died, the victim's face greyed, where (FATE: no killer) or how (MORTS) it died, its points; gold when the
// walker killed, red when it died. Top centre, the news (#annonce, announce()): big gold words, a line under, 6 s.
// Anyone can say something: hud::ligne() and hud::annonce() queue it, as sons::joue() (no resource to carry through every system).
// The kills hang under the world map (cartes.rs lays them), the news under the monument's panel (haut.rs).
// shortcut: the announce goes at once (no 0.5 s fade); its outline is 8 dark copies of its words (bevy_text has no stroke)
use bevy::{prelude::*, ui::UiTransform};
use std::sync::Mutex;
use super::{hex, mix, Cartes, Look, GOLD};
use crate::marche::Moi;

// a kill line: who killed (a species, none for the world), the way (HOW's key: cut, lava…; drapeau, orbe), the victim (none: a monument taken,
// a monster woken), its death (morts.js, 0 none), the place said instead (the monument's, the monster's name), its points
pub struct Ligne { pub qui: Option<usize>, pub how: String, pub victime: Option<usize>, pub mort: u8, pub lieu: String, pub em: String }

static LIGNES: Mutex<Vec<Ligne>> = Mutex::new(Vec::new());
// news: words (big, small, their colour or "" for gold), or a boon taken by a species (said to it only, in the boons' own words)
pub enum Dit { Mots(String, String, String), Don(usize, usize) }
static ANNONCE: Mutex<Option<Dit>> = Mutex::new(None);
pub fn ligne(l: Ligne) { if let Ok(mut q) = LIGNES.lock() && q.len() < 8 { q.push(l); } } // bounded: nobody reads them without the HUD
pub fn annonce(big: impl Into<String>, small: impl Into<String>, couleur: &str) { dire(Dit::Mots(big.into(), small.into(), couleur.into())); }
pub fn don(sp: usize, sorte: usize) { dire(Dit::Don(sp, sorte)); }
fn dire(d: Dit) { if let Ok(mut a) = ANNONCE.lock() { *a = Some(d); } }

#[derive(Component)]
pub(super) struct Morts;
#[derive(Component)]
pub(super) struct Kill(f32, Color, Color); // its age, its glass and edge
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum N { Boite, Ombre, Big, Small }

pub(super) const OUTLINE: [(f32, f32); 8] = [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0), (-1.5, -1.5), (1.5, -1.5), (-1.5, 1.5), (1.5, 1.5)];

pub(super) fn poser(mut commands: Commands, look: Res<Look>, haut: Query<Entity, With<super::haut::Haut>>) {
    let Ok(haut) = haut.single() else { return };
    let boite = commands.spawn((N::Boite, Node { max_width: Val::Px(340.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }, UiTransform::default(), Visibility::Hidden, ChildOf(haut))).id();
    let mots = commands.spawn((Node { ..default() }, ChildOf(boite))).id();
    let big = |c: Color, n: N| (Text::default(), look.lilita(32.0), TextColor(c), TextLayout::justify(Justify::Center), n);
    for (x, y) in OUTLINE { commands.spawn((big(hex("#2a1c0a"), N::Ombre), Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), width: Val::Percent(100.0), ..default() }, ChildOf(mots))); }
    commands.spawn((big(hex(GOLD), N::Big), TextShadow { offset: Vec2::new(0.0, 3.0), color: hex("#00000099") }, ChildOf(mots)));
    commands.spawn((N::Small, Text::default(), look.fredoka(20.0, 500), TextColor::WHITE, TextLayout::justify(Justify::Center), TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#000000cc") }, Node { margin: UiRect::top(Val::Px(4.0)), ..default() }, ChildOf(boite)));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn tenir(mut commands: Commands, time: Res<Time>, me: Res<Moi>, c: Res<Cartes>, look: Res<Look>, morts: Query<(Entity, Option<&Children>), With<Morts>>,
    mut kills: Query<(Entity, &mut Kill, &mut UiTransform, &mut BackgroundColor, &mut BorderColor), Without<N>>, mut annonce: Query<(&N, Option<&mut Text>, Option<&mut TextColor>, Option<&mut Visibility>, Option<&mut UiTransform>)>, mut said: Local<f32>) {
    let dt = time.delta_secs().min(0.1);
    let Ok((morts, kids)) = morts.single() else { return };
    // the lines: sliding in over 0.45 s (overshooting), out over their last 0.8 s
    for (e, mut k, mut tr, mut bg, mut bd) in &mut kills {
        k.0 += dt;
        if k.0 >= 9.0 { commands.entity(e).despawn(); continue; }
        let u = (k.0 / 0.45).min(1.0);
        let s = 1.0 - (1.0 - u).powi(3) * (1.0 + 3.6 * u); // cubic-bezier(0.3, 1.6, 0.5, 1), near enough
        let out = ((k.0 - 8.2) / 0.8).clamp(0.0, 1.0);
        tr.translation = Val2::px(60.0 * (1.0 - s) + 30.0 * out, 0.0);
        tr.scale = Vec2::splat(0.8 + 0.2 * s);
        let a = u.min(1.0) * (1.0 - out);
        bg.0 = k.1.with_alpha(k.1.alpha() * a);
        *bd = BorderColor::all(k.2.with_alpha(k.2.alpha() * a));
    }
    let nouvelles: Vec<Ligne> = LIGNES.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
    let mut n = kids.map_or(0, |k| k.len());
    let moi = me.corps.map(|m| m.sp);
    let big = |px: f32| (look.fredoka(px, 600), TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#000000aa") });
    for l in nouvelles {
        if n >= 5 && let Some(first) = kids.and_then(|k| k.first()) { commands.entity(*first).despawn(); } else { n += 1; }
        let (fond, bord) = if l.victime.is_some() && moi == l.victime { ("#6a1e1eb0", "#ff6a5aaa") } else if l.qui.is_some() && l.qui == moi { ("#5a4418b0", "#FFD84Aaa") } else { ("#1c1626a8", "#ffffff2e") };
        let line = commands.spawn((Kill(0.0, hex(fond), hex(bord)), Node { height: Val::Px(34.0), padding: UiRect::new(Val::Px(3.0), Val::Px(8.0), Val::ZERO, Val::ZERO), column_gap: Val::Px(6.0), align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() },
            BackgroundColor(hex(fond).with_alpha(0.0)), BorderColor::all(hex(bord).with_alpha(0.0)), UiTransform { translation: Val2::px(60.0, 0.0), scale: Vec2::splat(0.8), ..default() }, ChildOf(morts))).id();
        let chip = |commands: &mut Commands, sp: usize, mort: bool| {
            let hue = c.hue(sp);
            let nick = if moi == Some(sp) { "Toi".to_string() } else { c.especes[sp].nick.clone() };
            commands.spawn((Node { column_gap: Val::Px(5.0), align_items: AlignItems::Center, ..default() }, ChildOf(line))).with_children(|q| {
                let tint = if mort { Color::srgb(0.62, 0.6, 0.62) } else { Color::WHITE }; // grayscale(0.8) brightness(0.8), near enough
                q.spawn((ImageNode { image: look.tete(&c, sp), color: tint, ..default() }, Node { width: Val::Px(28.0), height: Val::Px(28.0), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::MAX, ..default() },
                    BorderColor::all(hue), BackgroundColor(if mort { mix(hue, Color::srgb(0.5, 0.5, 0.5), 0.2) } else { mix(hue, Color::WHITE, 0.35) })));
                q.spawn((Text::new(nick), big(17.0), TextColor(mix(hue, Color::WHITE, 0.45))));
            });
        };
        if let Some(k) = l.qui.filter(|&k| !(Some(k) == l.victime && moi == Some(k)) && l.how != "titre") { chip(&mut commands, k, false); }
        let titre = l.how == "titre"; // « Te voilà … » and its meaning, small (vignette.js retitrer)
        if titre { commands.spawn((ImageNode::new(look.img("couronne")), Node { width: Val::Px(18.0), height: Val::Px(18.0), margin: UiRect::left(Val::Px(4.0)), ..default() }, ChildOf(line))); } // no ✦ in the fonts: the crown else { commands.spawn((ImageNode::new(look.img(&format!("how-{}", l.how))), Node { width: Val::Px(24.0), height: Val::Px(24.0), ..default() }, ChildOf(line))); }
        if let Some(v) = l.victime { chip(&mut commands, v, true); }
        let lieu = if !l.lieu.is_empty() { l.lieu } else if l.qui.is_none() && let Some(f) = c.fate.get(&l.how) { f.clone() } else if l.mort > 0 { c.morts.get(l.mort as usize).cloned().unwrap_or_default() } else { String::new() };
        if !lieu.is_empty() { commands.spawn((Text::new(lieu), big(16.0), ChildOf(line))); }
        if titre { commands.spawn((Text::new(l.em), look.fredoka(13.0, 400), TextColor(hex("#ffffffcc")), ChildOf(line))); } else if !l.em.is_empty() {
            commands.spawn((Node { padding: UiRect::axes(Val::Px(6.0), Val::ZERO), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() }, BackgroundColor(hex("#ffcf4a")), ChildOf(line)))
                .with_child((Text::new(l.em), look.fredoka(13.0, 600), TextColor(hex("#4a2a08"))));
        }
    }
    // the news: 6 s, swelling in (pop)
    let neuf = ANNONCE.lock().ok().and_then(|mut a| a.take()).and_then(|d| match d {
        Dit::Mots(b, s, k) => Some((b, s, k)),
        Dit::Don(sp, s) => (moi == Some(sp)).then(|| { let (nick, css, say, now) = &c.bonus[s]; (nick.clone(), if *now { say.clone() } else { format!("{say} pendant 2 min") }, css.clone()) }), // bonus/ LAST
    });
    if neuf.is_some() { *said = 6.0; } else { *said -= dt; }
    let age = 6.0 - *said;
    for (k, text, color, vis, tr) in &mut annonce {
        match k {
            N::Boite => {
                if let Some(mut v) = vis { v.set_if_neq(if *said > 0.0 { Visibility::Inherited } else { Visibility::Hidden }); }
                if let Some(mut tr) = tr { let u = age / 0.5; tr.scale = Vec2::splat(if u < 0.3 { 1.0 + 0.08 * u / 0.3 } else if u < 0.6 { 1.08 - 0.1 * (u - 0.3) / 0.3 } else if u < 1.0 { 0.98 + 0.02 * (u - 0.6) / 0.4 } else { 1.0 }); }
            }
            N::Ombre | N::Big | N::Small => if let (Some((b, s, col)), Some(mut tx)) = (&neuf, text) {
                tx.0 = if *k == N::Small { s.clone() } else { b.clone() };
                if *k == N::Big && let Some(mut c) = color { c.0 = hex(if col.is_empty() { GOLD } else { col }); }
            },
        }
    }
}
