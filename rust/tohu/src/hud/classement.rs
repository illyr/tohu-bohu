// Top left, the ranking (vignette.js #score, board(), terres()): « Classement » and the goal; by team, the best first (the walker's on a tie), each
// under its line « Équipe de la Grelotte » and total; its members with their face, their rank among the teams (gold, silver, bronze), their nick
// and points, the walker's ringed in gold, the leading team's first crowned once it scored; who just scored swells and its « +n » rises.
// Under it a pill per home region in its holder's colour, the taker's leer when another team took it.
// Under each nick its live title (regles/titres.rs). shortcut: no aliases (no network); its meaning on hover not shown (the JS's tooltip)
use bevy::{prelude::*, ui::UiTransform};
use super::{edge, glass, hex, mix, ombre, Cartes, Hud, Look, GOLD};
use crate::{marche::Moi, regles::{Regles, GOAL}};

#[derive(Component)]
pub struct Score; // the panel, away while the walker is dead
#[derive(Component)]
pub(super) struct Liste;
#[derive(Component)]
pub(super) struct Terres;
#[derive(Component)]
pub(super) struct Pop(f32); // swelling, its time
#[derive(Component)]
pub(super) struct Monte(f32); // the « +n » rising, its time

const HOMES: [&str; 4] = ["Froid", "Désert", "Montagne", "Campagne"];
const ZONE: [&str; 4] = ["froid", "desert", "montagne", "campagne"];

pub(super) fn poser(mut commands: Commands, look: Res<Look>, root: Query<Entity, With<Hud>>) {
    let Ok(root) = root.single() else { return };
    let panel = commands.spawn((Score, Node { position_type: PositionType::Absolute, left: Val::Px(16.0), top: Val::Px(16.0), width: Val::Px(228.0), flex_direction: FlexDirection::Column,
        padding: UiRect::new(Val::Px(20.0), Val::Px(10.0), Val::Px(46.0), Val::Px(10.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() }, glass(), edge(), ombre(), ChildOf(root))).id();
    let titre = commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(14.0), right: Val::Px(12.0), top: Val::Px(9.0), column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() }, ChildOf(panel))).id();
    commands.spawn((ImageNode::new(look.img("couronne")), Node { width: Val::Px(18.0), height: Val::Px(18.0), ..default() }, ChildOf(titre)));
    commands.spawn((Text::new("CLASSEMENT"), look.fredoka(13.0, 600), TextColor(hex(GOLD)), TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#000000b3") }, ChildOf(titre)));
    commands.spawn((Node { margin: UiRect::left(Val::Auto), padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() }, BorderColor::all(hex("#FFD84A66")), ChildOf(titre)))
        .with_child((But, Text::new("Objectif "), look.fredoka(12.0, 600), children![(TextSpan::new(GOAL.to_string()), look.fredoka(12.0, 600), TextColor(hex(GOLD)))]));
    commands.spawn((Liste, Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(5.0), ..default() }, ChildOf(panel)));
    commands.spawn((Terres, Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::flex(2, 1.0), column_gap: Val::Px(5.0), row_gap: Val::Px(5.0), margin: UiRect::new(Val::Px(-10.0), Val::ZERO, Val::Px(10.0), Val::ZERO), padding: UiRect::top(Val::Px(8.0)), border: UiRect::top(Val::Px(1.0)), ..default() },
        BorderColor::all(hex("#ffffff24")), ChildOf(panel)));
}

#[derive(Component)]
pub(super) struct But; // « Objectif 100 », or « Au temps »

// what the board was last drawn from: the points, the walker's species, the regions' holders
#[derive(Default, PartialEq, Clone)]
pub(super) struct Vu { points: [i32; 8], moi: Option<usize>, owners: [Option<usize>; 4], joue: [bool; 8], titres: [&'static str; 8] }

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn tenir(mut commands: Commands, time: Res<Time>, me: Res<Moi>, c: Res<Cartes>, look: Res<Look>, regles: Option<Res<Regles>>, mut vu: Local<Option<Vu>>,
    liste: Query<Entity, With<Liste>>, terres: Query<Entity, With<Terres>>, mut pops: Query<(Entity, &mut Pop, &mut UiTransform), Without<Monte>>, mut montes: Query<(Entity, &mut Monte, &mut UiTransform, &mut TextColor)>,
    mut but: Query<(&mut Text, &Children), With<But>>, mut spans: Query<&mut TextSpan>) {
    let dt = time.delta_secs().min(0.1);
    for (e, mut p, mut tr) in &mut pops { // @keyframes pop, 0.5 s
        p.0 += dt;
        let u = p.0 / 0.5;
        tr.scale = Vec2::splat(if u < 0.3 { 1.0 + 0.08 * u / 0.3 } else if u < 0.6 { 1.08 - 0.1 * (u - 0.3) / 0.3 } else { 0.98 + 0.02 * ((u - 0.6) / 0.4).min(1.0) });
        if u >= 1.0 { commands.entity(e).remove::<Pop>(); }
    }
    for (e, mut m, mut tr, mut col) in &mut montes { // @keyframes rise, 1.4 s
        m.0 += dt;
        let u = (m.0 / 1.4).min(1.0);
        tr.translation = Val2::px(0.0, -26.0 * u);
        col.0.set_alpha(1.0 - u);
        if u >= 1.0 { commands.entity(e).despawn(); }
    }
    let Some(r) = regles else { return };
    if let Ok((mut t, kids)) = but.single_mut() { // vignette.js #score .but
        let goal = GOAL.to_string();
        let (a, b) = if r.temps { ("Au temps", "") } else { ("Objectif ", goal.as_str()) };
        if t.0 != a { t.0 = a.into(); }
        if let Some(mut s) = kids.first().and_then(|&k| spans.get_mut(k).ok()) && s.0 != b { s.0 = b.into(); }
    }
    let now = Vu { points: r.points, moi: me.corps.map(|m| m.sp), owners: std::array::from_fn(|i| r.anneaux.iter().find(|a| a.zone == ZONE[i]).and_then(|a| a.owner)), joue: r.joue, titres: r.titres };
    if vu.as_ref() == Some(&now) { return; }
    let (Ok(liste), Ok(terres)) = (liste.single(), terres.single()) else { return };
    // who just scored, and how much (the biggest gain since the last drawing)
    let gain = vu.as_ref().and_then(|v| (0..8).map(|k| (k, now.points[k] - v.points[k])).filter(|g| g.1 > 0).max_by_key(|g| g.1));
    *vu = Some(now.clone());
    let home = |sp: usize| c.especes[sp].home.as_str();
    let team = |h: &str| (0..8).filter(|&k| home(k) == h).map(|k| now.points[k]).sum::<i32>();
    let mine = |sp: usize| now.moi.is_some_and(|m| home(m) == home(sp));
    let mut all: Vec<usize> = (0..8).filter(|&k| now.joue[k]).collect(); // the ones in the game (salle/)
    all.sort_by(|&p, &q| team(home(q)).cmp(&team(home(p))).then(mine(q).cmp(&mine(p))).then(home(p).cmp(home(q))).then(now.points[q].cmp(&now.points[p])));
    commands.entity(liste).despawn_children();
    let big = |px: f32| (look.fredoka(px, 600), TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#000000b3") });
    for (i, &sp) in all.iter().enumerate() {
        let t = team(home(sp));
        let rank = 1 + { let mut h: Vec<&str> = all.iter().filter(|&&o| team(home(o)) > t).map(|&o| home(o)).collect(); h.dedup(); h.len() };
        let head = i == 0 || home(all[i - 1]) != home(sp);
        if head { // the team's line
            let (nom, hue) = c.equipe(sp);
            let hue = hex(hue);
            commands.spawn((Node { height: Val::Px(20.0), margin: UiRect::top(Val::Px(3.0)), padding: UiRect::new(Val::Px(4.0), Val::Px(6.0), Val::ZERO, Val::ZERO), align_items: AlignItems::Center, ..default() }, ChildOf(liste))).with_children(|l| {
                l.spawn((Text::new(format!("ÉQUIPE {}", nom.to_uppercase())), look.fredoka(12.0, 600), TextColor(mix(hue, Color::WHITE, 0.6)), Node { flex_grow: 1.0, overflow: Overflow::clip(), ..default() }, TextLayout::no_wrap()));
                l.spawn((Node { min_width: Val::Px(30.0), height: Val::Px(20.0), padding: UiRect::axes(Val::Px(6.0), Val::ZERO), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(Val::Px(12.0)), ..default() }, BackgroundColor(hex("#ffcf4a"))))
                    .with_child((Text::new(t.to_string()), look.fredoka(15.0, 600), TextColor(hex("#4a2a08"))));
                l.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(4.0), right: Val::Px(40.0), bottom: Val::ZERO, height: Val::Px(1.0), ..default() },
                    BackgroundGradient::from(LinearGradient::to_right(vec![ColorStop::auto(hue.with_alpha(0.7)), ColorStop::auto(hue.with_alpha(0.0))]))));
            });
        }
        let hue = c.hue(sp);
        let moi = now.moi == Some(sp);
        let mut li = commands.spawn((Node { height: Val::Px(32.0), padding: UiRect::new(Val::Px(38.0), Val::Px(5.0), Val::ZERO, Val::ZERO), align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(20.0)), ..default() },
            BorderColor::all(if moi { hex(GOLD) } else { hue.with_alpha(0.5) }), BackgroundGradient::from(LinearGradient::to_right(vec![ColorStop::auto(hue.with_alpha(0.45)), ColorStop::percent(hue.with_alpha(0.0), 85.0)])),
            if moi { BoxShadow::new(hex("#FFD84A55"), Val::ZERO, Val::ZERO, Val::ZERO, Val::Px(10.0)) } else { BoxShadow::default() }, UiTransform::default(), ChildOf(liste)));
        if gain.is_some_and(|g| g.0 == sp) { li.insert(Pop(0.0)); }
        li.with_children(|l| {
            l.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(-12.0), top: Val::Px(-7.0), width: Val::Px(44.0), height: Val::Px(44.0), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::MAX, ..default() },
                BorderColor::all(hue), BackgroundColor(mix(hue, Color::WHITE, 0.35)), BoxShadow::new(hex("#00000077"), Val::ZERO, Val::Px(2.0), Val::ZERO, Val::Px(6.0)))).with_children(|f| {
                f.spawn((ImageNode::new(look.tete(&c, sp)), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() }));
                if rank == 1 && head && t > 0 { f.spawn((ImageNode::new(look.img("couronne")), Node { position_type: PositionType::Absolute, left: Val::Px(10.0), top: Val::Px(-12.0), width: Val::Px(22.0), height: Val::Px(22.0), ..default() }, UiTransform { rotation: Rot2::degrees(-12.0), ..default() })); }
                let (bg, fg) = match if t > 0 { rank } else { 0 } { 1 => ("#f2c23b", "#4a2a08"), 2 => ("#d8dee8", "#3a4050"), 3 => ("#d8935a", "#3a1a08"), _ => ("#4a3c5c", "#ffffff") };
                f.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(-5.0), bottom: Val::Px(-4.0), width: Val::Px(16.0), height: Val::Px(16.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                    BackgroundColor(hex(bg)), BorderColor::all(hex("#ffffff59")))).with_child((Text::new(rank.to_string()), look.fredoka(10.0, 600), TextColor(hex(fg))));
            });
            l.spawn(Node { flex_grow: 1.0, min_width: Val::ZERO, flex_direction: FlexDirection::Column, ..default() }).with_children(|n| {
                n.spawn((Text::new(c.especes[sp].nick.clone()), big(15.0), TextLayout::no_wrap()));
                if !now.titres[sp].is_empty() { n.spawn((Text::new(now.titres[sp]), look.fredoka(10.0, 500), TextColor(mix(hue, Color::WHITE, 0.4)), TextLayout::no_wrap(), Node { margin: UiRect::top(Val::Px(1.0)), overflow: Overflow::clip(), ..default() })); }
            });
            l.spawn((Node { min_width: Val::Px(24.0), height: Val::Px(22.0), padding: UiRect::axes(Val::Px(6.0), Val::ZERO), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(Val::Px(12.0)), ..default() }, BackgroundColor(hex("#ffffff2a"))))
                .with_child((Text::new(now.points[sp].to_string()), look.fredoka(14.0, 600)));
            if let Some((_, n)) = gain.filter(|g| g.0 == sp) {
                l.spawn((Monte(0.0), Text::new(format!("+{n}")), look.fredoka(18.0, 600), TextColor(hex(GOLD)), TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#000000bb") }, UiTransform::default(),
                    Node { position_type: PositionType::Absolute, right: Val::Px(-6.0), top: Val::Px(-12.0), ..default() }));
            }
        });
    }
    // the regions: their holder's team colour, the taker's leer when another team took it
    commands.entity(terres).despawn_children();
    for (i, h) in HOMES.iter().enumerate() {
        let o = now.owners[i];
        let who = o.map_or(*h, home);
        let hue = hex(&c.equipes[who].1);
        let moi = now.moi.is_some_and(|m| home(m) == who);
        commands.spawn((Node { height: Val::Px(24.0), padding: UiRect::new(Val::Px(3.0), Val::Px(8.0), Val::ZERO, Val::ZERO), column_gap: Val::Px(5.0), align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(13.0)), ..default() },
            BorderColor::all(mix(hue, Color::WHITE, 0.7)), BackgroundColor(mix(hue, hex("#1c1626b0"), 0.45)), if moi { BoxShadow::new(hex(GOLD), Val::ZERO, Val::ZERO, Val::Px(2.0), Val::ZERO) } else { BoxShadow::default() }, ChildOf(terres))).with_children(|p| {
            match o.filter(|&o| home(o) != *h) {
                Some(o) => { p.spawn((ImageNode::new(look.rire(&c, o)), Node { width: Val::Px(20.0), height: Val::Px(20.0), margin: UiRect::left(Val::Px(-1.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(mix(hue, Color::WHITE, 0.35)))); }
                None => { p.spawn((Node { width: Val::Px(16.0), height: Val::Px(16.0), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(hue), BorderColor::all(hex("#ffffff88")))); }
            }
            p.spawn((Text::new(c.regions[ZONE[i]].0.clone()), look.fredoka(13.0, 600), TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#00000099") }));
        });
    }
}
