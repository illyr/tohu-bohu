// Lot 4c, top centre and the death (vignette.js #haut, #prise, #orbe, #retour, #hud.mortcam): the column where the news also hangs (fil.rs);
// by a monument (14 m, 6 m of height) its panel: the holder's or taker's face, its name, the gauge (the taking, or the hold toward its +1), what
// goes on (« Tu prends… 7 s », « Contesté ! » blinking, « À ton équipe · +1 dans 42 s », « Libre · … »); carrying the orb, what to do with it;
// dead, « Retour dans N » and its gold bar at the bottom, the ranking and the kills away. Above all, the time left (#temps: red its last minute, « Mort subite »).
// shortcut: the orb's line has the orb's picture, not « ✦ » (Fredoka has no such glyph), and no gold glow pulsing
use bevy::prelude::*;
use super::{classement::Score, edge, fil::Morts, glass, hex, mix, ombre, Cartes, Hud, Look};
use crate::{bots::Bot, marche::Moi, monstres::{Monstres, Orbe}, regles::{Regles, CAP, HOLD}, tirs::coups::{Vie, MORT}};

#[derive(Component)]
pub(super) struct Haut;
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum H { Temps, Prise, Tete, Visage, Lieu, Jauge, Etat, Orbe, OrbeMot, Retour, RetourMot, RetourBarre }

pub(super) fn poser(mut commands: Commands, look: Res<Look>, root: Query<Entity, With<Hud>>) {
    let Ok(root) = root.single() else { return };
    let haut = commands.spawn((Haut, Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(14.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(10.0), ..default() }, ChildOf(root))).id();
    let panel = |n: Node| (n, glass(), edge(), ombre());
    commands.spawn((H::Temps, Text::default(), look.lilita(26.0), TextColor::WHITE, TextShadow { offset: Vec2::new(0.0, 2.0), color: hex("#00000088") }, ChildOf(haut)));
    let prise = commands.spawn((H::Prise, panel(Node { display: Display::None, align_items: AlignItems::Center, column_gap: Val::Px(12.0), padding: UiRect::new(Val::Px(8.0), Val::Px(18.0), Val::Px(8.0), Val::Px(8.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() }), ChildOf(haut))).id();
    commands.spawn((H::Tete, Node { width: Val::Px(46.0), height: Val::Px(46.0), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::NONE), BorderColor::all(Color::NONE), ChildOf(prise)))
        .with_child((H::Visage, ImageNode::default(), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() }));
    commands.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), min_width: Val::Px(240.0), ..default() }, ChildOf(prise))).with_children(|t| {
        t.spawn((H::Lieu, Text::default(), look.fredoka(19.0, 600), TextColor::WHITE, TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#000000b3") }));
        t.spawn((Node { height: Val::Px(8.0), border_radius: BorderRadius::all(Val::Px(5.0)), overflow: Overflow::clip(), ..default() }, BackgroundColor(hex("#ffffff1f"))))
            .with_child((H::Jauge, Node { height: Val::Percent(100.0), border_radius: BorderRadius::right(Val::Px(5.0)), ..default() }, BackgroundColor(Color::NONE)));
        t.spawn((H::Etat, Text::default(), look.fredoka(13.0, 500), TextColor(hex("#e6dcf2"))));
    });
    commands.spawn((H::Orbe, Node { display: Display::None, max_width: Val::Px(330.0), align_items: AlignItems::Center, column_gap: Val::Px(6.0), padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(12.0)), ..default() },
        BorderColor::all(hex("#d8b4ff")), BackgroundColor(hex("#6a3ac8a0")), ChildOf(haut))).with_children(|o| {
        o.spawn((ImageNode::new(look.img("carte-orbe")), Node { width: Val::Px(14.0), height: Val::Px(14.0), ..default() }));
        o.spawn((H::OrbeMot, Text::default(), look.fredoka(14.0, 500), TextColor::WHITE));
    });
    commands.spawn((H::Retour, panel(Node { display: Display::None, position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), bottom: Val::Px(34.0), margin: UiRect::horizontal(Val::Auto), width: Val::Px(210.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::new(Val::Px(20.0), Val::Px(20.0), Val::Px(6.0), Val::Px(9.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() }), ChildOf(root))).with_children(|r| {
        r.spawn((H::RetourMot, Text::default(), look.lilita(24.0), TextColor::WHITE, TextShadow { offset: Vec2::new(0.0, 2.0), color: hex("#00000088") }));
        r.spawn((Node { width: Val::Px(170.0), height: Val::Px(4.0), margin: UiRect::top(Val::Px(6.0)), border_radius: BorderRadius::all(Val::Px(2.0)), overflow: Overflow::clip(), ..default() }, BackgroundColor(hex("#ffffff2e"))))
            .with_child((H::RetourBarre, Node { height: Val::Percent(100.0), ..default() }, BackgroundColor(hex(super::GOLD))));
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn tenir(time: Res<Time>, me: Res<Moi>, c: Res<Cartes>, look: Res<Look>, r: Res<Regles>, mo: Option<Res<Monstres>>, bots: Query<(&Bot, &Vie)>,
    mut hs: Query<(&H, &mut Node, Option<&mut Text>, Option<&mut TextColor>, Option<&mut BackgroundColor>, Option<&mut BorderColor>, Option<&mut ImageNode>), Without<Score>>,
    mut caches: Query<&mut Node, (Or<(With<Score>, With<Morts>)>, Without<H>)>) {
    let corps = me.corps.and_then(|m| bots.iter().find(|(b, _)| b.hors && b.sp == m.sp));
    let moi = corps.map(|(b, _)| b.sp);
    let mort = corps.and_then(|(_, v)| v.dead.as_ref().map(|d| d.t));
    // the monument it stands by, the nearest
    let near = r.anneaux.iter().map(|m| (m, (me.x - m.x).hypot(me.z - m.z))).filter(|(m, d)| *d < 14.0 && (me.y - m.y).abs() < 6.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(m, _)| m);
    let near = near.filter(|_| moi.is_some() && !me.fly);
    let porte = moi.is_some_and(|s| mo.as_ref().is_some_and(|m| matches!(m.orbe, Orbe::Portee(p) if p == s)));
    let bat = (time.elapsed_secs() * 4.0) as i32 % 2 == 1; // steps(2) over 0.5 s
    let show = |n: &mut Node, on: bool, d: Display| { let want = if on { d } else { Display::None }; if n.display != want { n.display = want; } };
    for mut n in &mut caches { show(&mut n, mort.is_none(), Display::Flex); }
    for (h, mut node, mut text, col, bg, bd, img) in &mut hs {
        if *h == H::Temps { // vignette.js chrono
            let left = (r.duree - r.t).max(0.0);
            let s = if r.subite { "Mort subite".to_string() } else if !r.temps { String::new() } else { let n = left.ceil() as i32; format!("{}:{:02}", n / 60, n % 60) }; // « aux points »: none
            if let Some(tx) = text.as_mut() && tx.0 != s { tx.0 = s; }
            if let Some(mut cl) = col { cl.0 = if r.subite { if bat { hex(super::GOLD) } else { Color::NONE } } else if left < 60.0 { hex("#ff8a6a") } else { Color::WHITE }; }
            continue;
        }
        match h {
            H::Prise => show(&mut node, near.is_some(), Display::Flex),
            H::Orbe => show(&mut node, porte, Display::Flex),
            H::Retour => show(&mut node, mort.is_some(), Display::Flex),
            _ => {}
        }
        if let Some(t) = mort {
            let left = (MORT - t).max(0.0);
            match h {
                H::RetourMot => if let Some(tx) = text.as_mut() { let s = if left > 0.4 { format!("Retour dans {}", left.ceil() as i32) } else { "Retour !".into() }; if tx.0 != s { tx.0 = s; } },
                H::RetourBarre => node.width = Val::Percent(100.0 * (1.0 - left / MORT)),
                _ => {}
            }
        }
        if porte && *h == H::OrbeMot && let (Some(tx), Some(s)) = (text.as_mut(), moi) {
            let home = &c.especes[s].home;
            let mot = if mo.as_ref().is_some_and(|m| m.fureur.is_some()) { "Un monstre est déjà réveillé : attends" }
                else if r.anneaux.iter().any(|m| m.owner.is_some_and(|o| &c.especes[o].home == home)) { "Tu portes l'orbe : va dans un anneau à toi" } else { "Tu portes l'orbe : prends d'abord un monument" };
            if tx.0 != mot { tx.0 = mot.into(); }
            continue;
        }
        let (Some(m), Some(s)) = (near, moi) else { continue };
        let who = m.by.or(m.owner);
        match h {
            H::Tete => {
                let hue = who.map_or(hex("#8a7aa0"), |w| c.hue(w));
                if let Some(mut b) = bg { b.0 = mix(hue, Color::WHITE, 0.65); }
                if let Some(mut b) = bd { *b = BorderColor::all(hue); }
            }
            H::Visage => if let Some(mut im) = img { match who { Some(w) => { let t = look.tete(&c, w); if im.image != t { im.image = t; } im.color = Color::WHITE; } None => im.color = Color::NONE } },
            H::Lieu => if let Some(tx) = text.as_mut() && tx.0 != m.name { tx.0 = m.name.clone(); },
            H::Jauge => {
                node.width = Val::Percent(100.0 * if m.by.is_some() || m.contest { m.prog } else if m.owner.is_some() { m.held / HOLD } else { 0.0 });
                if let Some(mut b) = bg { b.0 = who.map_or(hex("#e8e0f0"), |w| c.hue(w)); }
            }
            H::Etat => {
                let mot = if m.contest { "Contesté ! Chasse les autres de l'anneau".to_string() }
                    else if let Some(b) = m.by { format!("{} {}… {} s", if b == s { "Tu" } else { &c.especes[b].nick }, if b == s { "prends" } else { "prend" }, ((1.0 - m.prog) * CAP).ceil() as i32) }
                    else if let Some(o) = m.owner { format!("{} · +1 dans {} s", if c.especes[o].home == c.especes[s].home { "À ton équipe".to_string() } else { format!("À l'équipe {}", c.equipe(o).0) }, (HOLD - m.held).ceil() as i32) }
                    else { "Libre · reste seul dans l'anneau 10 s".into() };
                if let Some(tx) = text.as_mut() && tx.0 != mot { tx.0 = mot; }
                if let Some(mut cl) = col { cl.0 = if m.contest { if bat { hex("#ffc8b4") } else { hex("#ff8a6a") } } else { hex("#e6dcf2") }; }
            }
            _ => {}
        }
    }
}
