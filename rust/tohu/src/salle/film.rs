// Lot 4e, the intro (Rust only, from the storyboard validated 08/12; the JS cine.js keeps its short one): played in Compte, before « 3 2 1 Go ! ».
// The first game of a run gets the whole story, ≈ 12 s: night over Tohubourg, the eye rushing in toward the god asleep in the middle (« Tohubourg. »);
// round his face as he yawns (« Tohu-Bohu s'ennuie. », dieu/), then he looks round his lands; each team's duo in turn, babbling, its wish in a bubble (the world
// frozen, grilled, under cheese, under flies); the teams face to face as he claps (« Celle qui le fera le plus rire aura son vœu. »); « Tohu-Bohu » slams
// in, « Faites rire Tohu-Bohu ! » and the rule under it; the dive into the walker's eyes, the count starting. Later games (Revanche): the title as he
// yawns and claps, then the dive. Espace jumps to the dive. TOHU_FILM=court forces the short one.
use bevy::prelude::*;
use super::{bulle, equipe, gros, Choix, Decompte, Phase};
use crate::{bots::Bot, hud::{hex, Cartes, Look, GOLD}, marche::{sol::Sol, Moi}, regles::{Regles, ESPECES, GOAL, ZONES}};

#[derive(Clone, Copy, PartialEq)]
enum P { Rue, Ennui, Voeu(usize), Vs, Titre, Plonge }

// the games played this run (the first gets the whole film)
#[derive(Resource, Default)]
pub(super) struct Films(u32);

#[derive(Resource)]
pub(super) struct Film { t: f32, plan: Vec<(P, f32)>, k: Option<usize>, a0: f32, de: Option<(Vec3, f32, f32)>, vise: Option<(Vec2, f32)>, _images: Vec<Handle<Image>>, equipes: Vec<(&'static str, Vec<usize>)> }
impl Film {
    fn debut(&self, k: usize) -> f32 { self.plan[..k].iter().map(|p| p.1).sum() }
}

// what each shot lays on the screen, gone at the next; the night and the bars, gone at the dive
#[derive(Component)]
pub(super) struct Plan;
#[derive(Component)]
pub(super) struct Cadre;
#[derive(Component)]
pub(super) struct Nuit;
#[derive(Component)]
pub(super) struct Pop(f32); // slams in at film time .0

// each team's side round the god (cine.js ANGLE)
fn angle(zone: &str) -> f32 { match zone { "froid" => std::f32::consts::PI, "desert" => std::f32::consts::FRAC_PI_2, "montagne" => -std::f32::consts::FRAC_PI_2, _ => 0.0 } }

pub(super) fn filmer(mut commands: Commands, choix: Res<Choix>, look: Res<Look>, c: Res<Cartes>, mut films: ResMut<Films>) {
    let cast = choix.cast();
    let mut equipes: Vec<(&'static str, Vec<usize>)> = vec![];
    for k in (0..8).filter(|&k| cast[k]) {
        match equipes.iter_mut().find(|e| e.0 == ZONES[k]) { Some(e) => e.1.push(k), None => equipes.push((ZONES[k], vec![k])) }
    }
    let court = films.0 > 0 || std::env::var("TOHU_FILM").is_ok_and(|v| v == "court");
    films.0 += 1;
    let plan = if court { vec![(P::Titre, 2.2), (P::Plonge, 2.0)] } else {
        [(P::Rue, 1.5), (P::Ennui, 2.9)].into_iter().chain((0..equipes.len()).map(|i| (P::Voeu(i), 0.8))).chain([(P::Vs, 1.2), (P::Titre, 1.5), (P::Plonge, 2.0)]).collect()
    };
    let a0 = angle(ZONES[choix.moi.unwrap_or(0)]);
    let _images = equipes.iter().map(|e| look.img(&format!("voeu-{}", e.0))).chain((0..8).filter(|&k| cast[k]).map(|k| look.tete(&c, k))).collect(); // loaded before their shots
    commands.insert_resource(Film { t: 0.0, plan, k: None, a0, de: None, vise: None, _images, equipes });
}

// the eye at from, looking at to (yaw as marche/'s: x.atan2(z) looks at the origin from (x, z))
fn regarde(me: &mut Moi, sol: &Sol, from: Vec3, to: Vec3) {
    let d = to - from;
    me.vue(sol, from.x, from.z, (-d.x).atan2(-d.z), d.y.atan2(d.x.hypot(d.z)), Some(from.y));
}
fn ease(u: f32) -> f32 { let u = u.clamp(0.0, 1.0); u * u * (3.0 - 2.0 * u) }

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn jouer(mut commands: Commands, time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, look: Res<Look>, c: Res<Cartes>, sol: Res<Sol>, r: Res<Regles>, choix: Res<Choix>,
    mut film: ResMut<Film>, mut me: ResMut<Moi>, esp: Res<crate::heros::Especes>, bots: Query<&Bot>,
    ecrans: Query<(Entity, Has<Cadre>), Or<(With<Plan>, With<Cadre>)>>, mut nuit: Query<&mut BackgroundColor, With<Nuit>>, mut pops: Query<(&Pop, &mut UiTransform)>) {
    let plonge = film.plan.iter().position(|p| p.0 == P::Plonge).unwrap_or(0);
    if keys.just_pressed(KeyCode::Space) && film.k.is_some_and(|k| k < plonge) { film.t = film.debut(plonge); }
    let dt = time.delta_secs().min(0.1);
    film.t += dt;
    let mut k = 0;
    while k + 1 < film.plan.len() && film.t >= film.debut(k + 1) { k += 1; }
    let (shot, d) = film.plan[k];
    let ts = film.t - film.debut(k);
    let g0 = sol.ground_at(0.0, 0.0, f32::INFINITY);
    let a0 = film.a0;
    let o = Vec3::new(0.0, g0, 0.0);
    if film.k != Some(k) { // a new shot: its screen
        for (e, cadre) in &ecrans { if !cadre { commands.entity(e).despawn(); } }
        if film.k.is_none() { cadre(&mut commands, shot == P::Rue); }
        film.k = Some(k);
        film.vise = None;
        poser(&mut commands, &look, &c, &film, &r, shot);
        match shot {
            P::Ennui => crate::dieu::joue(&["baille", "regarde"]), // the yawn, then he looks round at his lands while the teams wish
            P::Voeu(i) => crate::sons::joue(format!("cri.{}", ESPECES[film.equipes[i].1[0]]), None),
            P::Vs | P::Titre => {
                crate::sons::joue("cine.carton", None);
                if shot == P::Vs || k == 0 { crate::dieu::joue(if k == 0 { &["baille", "applaudit"][..] } else { &["applaudit"] }); } // the fight begins: he claps
            }
            P::Plonge => {
                for (e, cadre) in &ecrans { if cadre { commands.entity(e).despawn(); } }
                film.de = Some((Vec3::new(me.x, me.eye, me.z), me.yaw, me.pitch));
                commands.insert_resource(Decompte(0.0));
            }
            _ => {}
        }
    }
    for (p, mut tr) in &mut pops { let u = (film.t - p.0) / 0.18; tr.scale = Vec2::splat(if u < 1.0 { 2.6 - 1.6 * u * u } else { 1.0 }); }
    let u = ts / d;
    match shot {
        P::Rue => { // in from high over the walker's side, slowing to the god asleep
            let e = 1.0 - (1.0 - u).powi(3);
            let (r, h) = (90.0 + (19.0 - 90.0) * e, 38.0 + (7.0 - 38.0) * e);
            regarde(&mut me, &sol, Vec3::new(a0.sin() * r, g0 + h, a0.cos() * r), o + Vec3::Y * 2.0);
        }
        P::Ennui => { // round his head (toward the Grelotte, −z), coming in
            let a = std::f32::consts::PI + 0.45 - ts * 0.15;
            let r = 11.0 - ts * 0.6; // his face 6 m out (dieu/ is 1.35 × monstres.js's metres)
            regarde(&mut me, &sol, Vec3::new(a.sin() * r, g0 + 6.5, -3.0 + a.cos() * r), o + Vec3::new(0.0, 4.2, -6.0));
            if let Ok(mut n) = nuit.single_mut() { n.0 = hex("#0a1238").with_alpha(0.62 * (1.0 - ease(ts / 0.6))); }
        }
        P::Voeu(i) => { // one of the duo (teammates are born 100 m apart; the walker's own in its team), pushed in on; the second babbles after the first
            let sps = film.equipes[i].1.clone();
            let qui = choix.moi.filter(|m| sps.contains(m)).unwrap_or(sps[0]);
            let Some(b) = bots.iter().find(|b| b.sp == qui) else { return };
            let to = Vec3::new(b.x, b.y + b.height * 0.6, b.z);
            let base = 1.3 + b.height * 1.2;
            let (dir, h) = *film.vise.get_or_insert_with(|| vue_libre(&sol, to, Vec2::new(b.h.sin(), b.h.cos()), base * 1.15)); // its face (bots walk along (sin h, cos h))
            let at = to.xz() + dir * base * (1.15 - 0.15 * ease(u));
            let gauche = Vec2::new(dir.y, -dir.x) * base * 0.3; // looking right of it: it stands left of the bubble
            regarde(&mut me, &sol, Vec3::new(at.x, to.y + h * 0.6, at.y), to + Vec3::new(gauche.x, 0.0, gauche.y));
            if sps.len() > 1 && ts >= 0.35 && ts - dt < 0.35 { crate::sons::joue(format!("cri.{}", ESPECES[sps[1]]), None); }
        }
        P::Vs | P::Titre => { // high round the town, behind the cards
            let a = a0 + 0.5 + film.t * 0.05;
            regarde(&mut me, &sol, Vec3::new(a.sin() * 34.0, g0 + 17.0, a.cos() * 34.0), o + Vec3::Y * 2.0);
        }
        P::Plonge => { // down into the walker's eyes over an arc (cine.js plonge): at the end the eye is where the game puts it
            let Some((p, yaw0, pitch0)) = film.de else { return };
            let sp = choix.moi.unwrap_or(0);
            let (x, z) = r.lit(sp, 0.5).map_or((0.0, 0.0), |(x, z, _)| (x, z));
            let eye = sol.ground_at(x, z, f32::INFINITY) + esp.0[sp].oeil;
            let e = ease(u);
            let at = p.lerp(Vec3::new(x, eye, z), e) + Vec3::Y * (std::f32::consts::PI * e).sin() * 10.0 * (1.0 - e);
            let yaw = x.atan2(z);
            let dy = (yaw - yaw0 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            me.vue(&sol, at.x, at.z, yaw0 + dy * e, pitch0 * (1.0 - e), Some(at.y));
            if film.t >= film.debut(k) + d { // landed: the walker's eye, the film gone
                me.vue(&sol, x, z, yaw, 0.0, None);
                crate::heros::incarner(&mut commands, sp + 1); // the paws only now
                for (e, _) in &ecrans { commands.entity(e).despawn(); }
                commands.remove_resource::<Film>();
            }
        }
    }
}

// where to stand to see it (to, from dist m off): nearest the way it faces, the sight line through no ground, wall nor solid (Sol::blocked);
// low first, else higher; none clear, from above
// shortcut: the décor's rocks and trees are not in Sol (a crag may still stand in the way), a sight test on the drawn world if it shows
fn vue_libre(sol: &Sol, to: Vec3, fwd: Vec2, dist: f32) -> (Vec2, f32) {
    let libre = |p: Vec3| { let n = (p.distance(to) / 0.35) as usize; (0..n.saturating_sub(2)).all(|i| { let q = p.lerp(to, i as f32 / n as f32); !sol.blocked(q.x, q.y, q.z) }) };
    for h in [0.4, 1.4, 2.8] {
        for k in 0..16 {
            let a = (k as f32 / 2.0).ceil() * if k % 2 == 1 { 1.0 } else { -1.0 } * 0.39; // 0, ±22°, ±45°…
            let dir = Vec2::from_angle(a).rotate(fwd);
            let at = to.xz() + dir * dist;
            if libre(Vec3::new(at.x, to.y + h, at.y)) { return (dir, h); }
        }
    }
    (fwd, 6.0)
}

// the night's veil and the film's bars (cine.js .cadre), from the first shot to the dive
fn cadre(commands: &mut Commands, nuit: bool) {
    let full = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    commands.spawn((Cadre, Nuit, full.clone(), BackgroundColor(hex("#0a1238").with_alpha(if nuit { 0.62 } else { 0.0 })), GlobalZIndex(50), DespawnOnExit(Phase::Compte)));
    for top in [true, false] {
        let mut n = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(9.0), ..default() };
        if top { n.top = Val::Px(0.0) } else { n.bottom = Val::Px(0.0) }
        commands.spawn((Cadre, n, BackgroundColor(hex("#07040c")), GlobalZIndex(53), DespawnOnExit(Phase::Compte)));
    }
}

fn racine(commands: &mut Commands, n: Node) -> Entity {
    commands.spawn((Plan, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..n }, GlobalZIndex(52), DespawnOnExit(Phase::Compte))).id()
}

// a line at the bottom, in the bars' way (some words gold)
fn legende(commands: &mut Commands, look: &Look, mots: &[(&str, bool)], px: f32) -> Entity {
    let root = racine(commands, Node { justify_content: JustifyContent::Center, align_items: AlignItems::End, padding: UiRect::bottom(Val::Percent(11.0)), ..default() });
    let ligne = commands.spawn((Node { column_gap: Val::Px(12.0), ..default() }, ChildOf(root))).id();
    for (m, or) in mots { gros(commands, ligne, look.shantell(px), m, if *or { hex(GOLD) } else { Color::WHITE }, 3.0); }
    root
}

fn poser(commands: &mut Commands, look: &Look, c: &Cartes, film: &Film, r: &Regles, shot: P) {
    match shot {
        P::Rue => { legende(commands, look, &[("Tohubourg.", false)], 46.0); }
        P::Ennui => { legende(commands, look, &[("Tohu-Bohu", true), ("s'ennuie.", false)], 46.0); }
        P::Voeu(i) => { // a thought bubble up right, the wish drawn in it (assets/hud/voeu-*.png, exporter-hud.mjs)
            let zone = film.equipes[i].0;
            let (_, col) = equipe(c, zone);
            let root = racine(commands, Node::default());
            let tilt = [-5.0f32, 4.0, -3.0, 6.0][i % 4].to_radians();
            for (l, t, w) in [(56.0, 44.0, 16.0), (59.0, 37.0, 26.0)] {
                commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(l), top: Val::Percent(t), width: Val::Px(w), height: Val::Px(w), border: UiRect::all(Val::Px(3.0)), border_radius: BorderRadius::MAX, ..default() },
                    BackgroundColor(Color::WHITE), BorderColor::all(hex("#2a1a30")), ChildOf(root)));
            }
            commands.spawn((Pop(film.debut(film.plan.iter().position(|p| p.0 == shot).unwrap_or(0)) + 0.05),
                Node { position_type: PositionType::Absolute, left: Val::Percent(61.0), top: Val::Percent(11.0), width: Val::Px(230.0), height: Val::Px(210.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(4.0)), border_radius: BorderRadius::new(Val::Px(120.0), Val::Px(100.0), Val::Px(110.0), Val::Px(90.0)), ..default() },
                BackgroundColor(Color::WHITE), BorderColor::all(col), BoxShadow::new(hex("#00000055"), Val::Px(0.0), Val::Px(8.0), Val::Px(0.0), Val::Px(14.0)),
                UiTransform { rotation: Rot2::radians(tilt), ..default() }, ChildOf(root)))
                .with_child((ImageNode::new(look.img(&format!("voeu-{zone}"))), Node { width: Val::Px(170.0), height: Val::Px(170.0), ..default() }));
        }
        P::Vs => { // the teams' bands, tilted, each its own way; « VS » between
            let root = racine(commands, Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, row_gap: Val::Px(26.0), ..default() });
            commands.entity(root).insert(BackgroundColor(hex("#160e22").with_alpha(0.82)));
            let rang = commands.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() }, ChildOf(root))).id();
            let n = film.equipes.len();
            for (i, (zone, sps)) in film.equipes.iter().enumerate() {
                let (_, col) = equipe(c, zone);
                let tilt = [-7.0f32, 5.0, -4.0, 8.0][i % 4];
                let band = commands.spawn((Pop(film.t + i as f32 * 0.08), Node { width: Val::Px(if n > 3 { 170.0 } else { 210.0 }), height: Val::Px(330.0 + [0.0, 24.0, -18.0, 12.0][i % 4]), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center, row_gap: Val::Px(14.0), border: UiRect::all(Val::Px(4.0)), border_radius: BorderRadius::new(Val::Px(22.0), Val::Px(8.0), Val::Px(26.0), Val::Px(12.0)), ..default() },
                    BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::auto(col.lighter(0.08)), ColorStop::auto(col.darker(0.12))])), BorderColor::all(hex("#2a1a30")),
                    BoxShadow::new(hex("#00000080"), Val::Px(0.0), Val::Px(10.0), Val::Px(0.0), Val::Px(18.0)),
                    UiTransform { rotation: Rot2::degrees(tilt), scale: Vec2::splat(2.6), ..default() }, ChildOf(rang))).id();
                for &sp in sps {
                    commands.spawn((Node { width: Val::Px(124.0), height: Val::Px(124.0), border: UiRect::all(Val::Px(4.0)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() },
                        BackgroundColor(col.lighter(0.25)), BorderColor::all(Color::WHITE), ChildOf(band)))
                        .with_child((ImageNode::new(look.tete(c, sp)), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
                }
                if i + 1 < n {
                    let vs = commands.spawn((Node { margin: UiRect::horizontal(Val::Px(4.0)), ..default() }, UiTransform { rotation: Rot2::degrees([8.0f32, -6.0, 5.0][i % 3]), ..default() }, ChildOf(rang))).id();
                    gros(commands, vs, look.lilita(72.0), "VS", hex(GOLD), 4.0);
                }
            }
            let l = commands.spawn((Node::default(), ChildOf(root))).id();
            gros(commands, l, look.shantell(44.0), "Celle qui le fera le plus rire aura son vœu.", Color::WHITE, 3.0);
        }
        P::Titre => {
            let root = racine(commands, Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, row_gap: Val::Px(4.0), ..default() });
            let t = commands.spawn((Pop(film.t), Node::default(), UiTransform { rotation: Rot2::degrees(-4.0), scale: Vec2::splat(2.6), ..default() }, ChildOf(root))).id();
            gros(commands, t, look.lilita(150.0), "Tohu-Bohu", hex(GOLD), 6.0);
            let f = commands.spawn((Node::default(), UiTransform { rotation: Rot2::degrees(-1.0), ..default() }, ChildOf(root))).id();
            gros(commands, f, look.shantell(46.0), "Faites rire Tohu-Bohu !", Color::WHITE, 3.0);
            let l = commands.spawn((Node::default(), UiTransform { rotation: Rot2::degrees(1.5), ..default() }, ChildOf(root))).id();
            let regle = if r.temps { format!("Au temps : {} min", (r.duree / 60.0).round() as i32) } else { format!("Premier à {GOAL} points") };
            gros(commands, l, look.shantell(40.0), &regle, Color::WHITE, 3.0);
        }
        P::Plonge => {}
    }
}

// Lot 4e, the end (cine.js fete, shorter): a team won, the game slowed (LENT real s at a third), then the white flash, the eye high round the god
// laughing gold, his thumb up, rolling over, his fur turning the winners' colour (dieu/), the winners' wish come true in the middle (its picture, « Vœu exaucé ! », the team laughing) and the narrator's line (cine.js VOEU);
// the winner babbles in a bubble (bulle.rs, its voice sons::parler); then the first of each losing team moans in turn, the last swearing in red, and the narrator's
// « Pendant quatre minutes. »; then the recap. The winners' soil spreads from the god over the town (repeindre). shortcut: the bubbles sit by the faces on the
// screen, not over the bodies (the feast has nobody round the god); the eye stays on its one orbit
const LENT: f32 = 1.8;
// cine.js lire: a card's seconds, 10 % over a quick reader
fn lire(s: &str) -> f32 { ((0.7 + s.chars().count() as f32 * 0.036) * 1.1).max(2.6) }
// cine.js prepare: a line's voice seconds (tirade: set)
fn voix(g: usize) -> f32 { (0.35 + g as f32 * 0.07).min(1.1) }
const PERD: [(usize, Option<f32>, bool); 3] = [(3, None, false), (5, None, false), (30, Some(1.8), true)]; // whoever wished, one line per loser, the swearing last
const PERD_CARTON: &str = "Les perdants félicitèrent les gagnants. Pendant quatre minutes.";
/// shown between these feast seconds
#[derive(Component)]
pub(super) struct Quand(f32, f32);
#[derive(Resource)]
pub(super) struct FeteFin(f32);
fn voeu_fin(zone: &str) -> &'static str {
    match zone {
        "froid" => "Le monde gela. Depuis, c'est très calme.",
        "desert" => "Le monde fut grillé à point. La critique salua la cuisson.",
        "montagne" => "Le monde finit sous le fromage. Une pâte dure, disent les savants.",
        _ => "Les mouches héritèrent de la Terre. Elles n'ont rien remarqué.",
    }
}

// in the game: the slow motion once a team has won, then the feast
pub(super) fn ralentir(time: Res<Time<Real>>, mut r: ResMut<Regles>, choix: Res<Choix>, mut virt: ResMut<Time<Virtual>>, mut next: ResMut<NextState<Phase>>, mut t: Local<f32>) {
    if r.fin.is_none() && std::env::var("TOHU_SALLE").is_ok_and(|v| v == "fin") && r.t > 3.0 { (r.fin, r.gagne) = (Some(r.t), Some(ZONES[choix.moi.unwrap_or(0)])); } // TOHU_SALLE=fin
    if r.fin.is_none() { *t = 0.0; return; }
    *t += time.delta_secs().min(0.1);
    let lent = *t < LENT;
    virt.set_relative_speed(if lent { 0.3 } else { 1.0 });
    if !lent { *t = 0.0; next.set(Phase::Fin); }
}

#[derive(Component)]
pub(super) struct Flash;

pub(super) fn feter(mut commands: Commands, look: Res<Look>, c: Res<Cartes>, r: Res<Regles>, choix: Res<Choix>, mut images: ResMut<Assets<Image>>, mut sparks: ResMut<crate::tirs::etincelles::Etincelles>, sol: Res<Sol>, mut next: ResMut<NextState<Phase>>) {
    let Some(zone) = r.gagne else { next.set(Phase::Recap); return };
    info!("fête : l'équipe {zone}");
    crate::heros::incarner(&mut commands, 0); // no paws over the feast
    crate::sons::joue("orbe", None);
    crate::dieu::joue(&["rit", "pouce", "roule"]); // he laughs, thumbs up, rolls over
    let g0 = sol.ground_at(0.0, 0.0, f32::INFINITY);
    sparks.jaillir(Vec3::new(0.0, g0 + 1.5, 0.0), 0xffd84a, 80, 7.0);
    cadre(&mut commands, false);
    let full = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    commands.spawn((Plan, Flash, full, BackgroundColor(Color::WHITE), GlobalZIndex(54)));
    let (_, col) = equipe(&c, zone);
    let ta = 1.3 + lire(voeu_fin(zone));
    let root = racine(&mut commands, Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, row_gap: Val::Px(6.0), padding: UiRect::bottom(Val::Percent(14.0)), ..default() });
    let carte = commands.spawn((Pop(0.25), Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(4.0), ..default() }, UiTransform { rotation: Rot2::degrees(-3.0), scale: Vec2::splat(2.6), ..default() }, ChildOf(root))).id();
    commands.spawn((Node { width: Val::Px(250.0), height: Val::Px(230.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(5.0)),
        border_radius: BorderRadius::new(Val::Px(130.0), Val::Px(110.0), Val::Px(120.0), Val::Px(100.0)), ..default() },
        BackgroundColor(Color::WHITE), BorderColor::all(col), BoxShadow::new(hex("#00000066"), Val::Px(0.0), Val::Px(10.0), Val::Px(0.0), Val::Px(18.0)), ChildOf(carte)))
        .with_child((ImageNode::new(look.img(&format!("voeu-{zone}"))), Node { width: Val::Px(190.0), height: Val::Px(190.0), ..default() }));
    let mot = commands.spawn((Node::default(), ChildOf(carte))).id();
    gros(&mut commands, mot, look.lilita(80.0), "Vœu exaucé !", hex(GOLD), 5.0);
    let rang = commands.spawn((Pop(0.55), Node { column_gap: Val::Px(14.0), ..default() }, UiTransform { scale: Vec2::splat(2.6), ..default() }, ChildOf(root))).id();
    commands.entity(root).insert((Quand(0.0, ta), Visibility::Hidden));
    let gagnants: Vec<usize> = (0..8).filter(|&k| ZONES[k] == zone && r.joue[k]).collect();
    for &sp in &gagnants {
        commands.spawn((Node { width: Val::Px(96.0), height: Val::Px(96.0), border: UiRect::all(Val::Px(4.0)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() },
            BackgroundColor(col.lighter(0.25)), BorderColor::all(Color::WHITE), ChildOf(rang)))
            .with_child((ImageNode::new(look.rire(&c, sp)), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
    }
    let g = if zone == "campagne" { 4 } else { 5 };
    if let Some(&w) = gagnants.first() { bulle::bulle(&mut commands, &mut images, &look, &c, rang, w, 1, g, voix(g), 1.3, false, choix.moi == Some(w)); }
    let l = legende(&mut commands, &look, &[(voeu_fin(zone), false)], 34.0);
    commands.entity(l).insert((Quand(0.0, ta), Visibility::Hidden));
    // the losers, the first of each other team, moaning in turn (cine.js moans), then the narrator's card
    let mut perdants: Vec<usize> = Vec::new();
    for k in (0..8).filter(|&k| r.joue[k] && ZONES[k] != zone) { if !perdants.iter().any(|&p| ZONES[p] == ZONES[k]) { perdants.push(k); } }
    perdants.truncate(3);
    let mut tm = ta + 0.3;
    let fin = if perdants.is_empty() { ta } else {
        let root = racine(&mut commands, Node { justify_content: JustifyContent::Center, align_items: AlignItems::End, column_gap: Val::Px(28.0), padding: UiRect::bottom(Val::Percent(22.0)), ..default() });
        commands.entity(root).insert((Quand(ta, f32::MAX), Visibility::Hidden));
        for (i, (&sp, &(g, tirade, rouge))) in perdants.iter().zip(&PERD[3 - perdants.len()..]).enumerate() {
            let col = commands.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(10.0), ..default() }, ChildOf(root))).id();
            let v = tirade.unwrap_or(voix(g));
            bulle::bulle(&mut commands, &mut images, &look, &c, col, sp, 10 + i as u32, g, v, tm, rouge, choix.moi == Some(sp));
            commands.spawn((Node { width: Val::Px(110.0), height: Val::Px(110.0), border: UiRect::all(Val::Px(4.0)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() },
                BackgroundColor(equipe(&c, ZONES[sp]).1.lighter(0.25)), BorderColor::all(Color::WHITE), ChildOf(col)))
                .with_child((ImageNode::new(look.tete(&c, sp)), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
            tm += v + 0.5 + 0.15;
        }
        let l = legende(&mut commands, &look, &[(PERD_CARTON, false)], 34.0);
        commands.entity(l).insert((Quand(tm + 0.1, f32::MAX), Visibility::Hidden));
        tm + 0.1 + lire(PERD_CARTON) + 0.6
    };
    commands.insert_resource(FeteFin(fin));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn fete(time: Res<Time<Real>>, sol: Res<Sol>, r: Res<Regles>, c: Res<Cartes>, mut me: ResMut<Moi>, mut sparks: ResMut<crate::tirs::etincelles::Etincelles>, mut next: ResMut<NextState<Phase>>,
    mut flash: Query<&mut BackgroundColor, With<Flash>>, mut pops: Query<(&Pop, &mut UiTransform), (Without<bulle::Bulle>, Without<bulle::Signe>)>, fin: Res<FeteFin>,
    mut quand: Query<(&Quand, &mut Visibility), (Without<bulle::Bulle>, Without<bulle::Signe>)>,
    mut bulles: Query<(&mut bulle::Bulle, &mut Visibility, &mut UiTransform), Without<bulle::Signe>>, mut signes: Query<(&bulle::Signe, &mut Visibility, &mut UiTransform, Has<bulle::Secoue>), Without<bulle::Bulle>>, mut t: Local<f32>) {
    *t += time.delta_secs().min(0.1);
    let g0 = sol.ground_at(0.0, 0.0, f32::INFINITY);
    let a = angle(r.gagne.unwrap_or("campagne")) + 0.2 + *t * 0.06;
    regarde(&mut me, &sol, Vec3::new(a.sin() * 20.0, g0 + 9.0 + *t * 0.3, a.cos() * 20.0), Vec3::new(0.0, g0 + 3.0, 0.0));
    for _ in 0..6 { let y = sparks.f() * 7.0; let hex = if sparks.f() < 0.3 { 0xfff3b0 } else { 0xffc83a }; sparks.jaillir(Vec3::new(0.0, g0 + 5.0 + y, -6.2), hex, 2, 1.2 + y * 0.15); } // gold out of his laughing mouth
    if *t < 3.0 { crate::dieu::teinte(equipe(&c, r.gagne.unwrap_or("campagne")).1, ease(*t / 2.5)); } // his fur takes the winners' colour
    if let Ok(mut f) = flash.single_mut() { f.0 = Color::WHITE.with_alpha(1.0 - ease(*t / 0.6)); }
    for (p, mut tr) in &mut pops { let u = ((*t - p.0) / 0.18).max(0.0); tr.scale = Vec2::splat(if u < 1.0 { 2.6 - 1.6 * u * u } else { 1.0 }); }
    for (q, mut v) in &mut quand { *v = if (q.0..q.1).contains(&*t) { Visibility::Inherited } else { Visibility::Hidden }; }
    bulle::tenir(*t, &mut bulles, &mut signes);
    if *t > crate::reglages::lire("TOHU_FETE").unwrap_or(fin.0) { *t = 0.0; next.set(Phase::Recap); } // TOHU_FETE=s: a longer feast (the captures)
}

// the film's and the feast's screens gone (the recap, the room), the town's ground as built
pub(super) fn nettoyer(mut commands: Commands, q: Query<Entity, Or<(With<Plan>, With<Cadre>)>>, mut rp: ResMut<Repeint>, mut images: ResMut<Assets<Image>>) {
    for e in &q { commands.entity(e).despawn(); }
    crate::dieu::teinte(Color::WHITE, 0.0); // his own lilac back
    if let Some((h, d0, _)) = std::mem::take(&mut *rp).orig && let Some(mut im) = images.get_mut(&h) { im.data = Some(d0); }
}

// cine.js: the winners' soil spreads from the god, a metre each 0.12 s, an uneven front (bord), the canals kept (kit.repeindre on the town's kinds)
#[derive(Resource, Default)]
pub(super) struct Repeint { orig: Option<(Handle<Image>, Vec<u8>, Vec4)>, rs: f32, pas: f32 }
pub(super) fn repeindre(time: Res<Time<Real>>, r: Res<Regles>, mats: Res<Assets<crate::monde::materiaux::MondeMat>>, mut images: ResMut<Assets<Image>>, mut rp: ResMut<Repeint>) {
    let Some(zone) = r.gagne else { return };
    // kit.SOILS' index and GROUND's colour; the JS's region name's length in its front
    let (k, c, n) = match zone { "froid" => (11u8, 0xe6edf6u32, 5.0), "desert" => (8, 0xeac888, 6.0), "montagne" => (15, 0xcdb84e, 8.0), _ => (17, 0x8a9a3c, 8.0) };
    if rp.orig.is_none() {
        let Some((h, b)) = mats.iter().filter(|(_, m)| m.extension.sol).find_map(|(_, m)| images.get(&m.extension.kinds).and_then(|i| i.data.clone()).map(|d| (m.extension.kinds.clone(), (d, m.extension.u.box_)))) else { return };
        rp.orig = Some((h, b.0, b.1));
    }
    rp.pas -= time.delta_secs();
    if rp.rs > 70.0 || rp.pas > 0.0 { return; }
    (rp.pas, rp.rs) = (0.12, rp.rs + 1.0);
    let Some((h, d0, b)) = &rp.orig else { return };
    let Some(mut im) = images.get_mut(h) else { return };
    let (w, ht) = (im.width() as i32, im.height() as i32);
    let Some(d) = im.data.as_mut() else { return };
    let (x0, z0, ppm, rr) = (b.x, b.y, b.z, rp.rs * 1.2 + 1.0);
    let px = [(c >> 16) as u8, (c >> 8) as u8, c as u8, k];
    for j in ((-rr - z0) * ppm).floor().max(0.0) as i32..(((rr - z0) * ppm).ceil() as i32).min(ht) {
        for i in ((-rr - x0) * ppm).floor().max(0.0) as i32..(((rr - x0) * ppm).ceil() as i32).min(w) {
            let o = ((j * w + i) * 4) as usize;
            let (x, z) = (x0 + (i as f32 + 0.5) / ppm, z0 + (j as f32 + 0.5) / ppm);
            let a = z.atan2(x);
            let dedans = d0[o + 3] != 5 && x.hypot(z) < rp.rs * (1.0 + 0.12 * (3.0 * a + 1.3).sin() + 0.07 * (7.0 * a + n).sin());
            d[o..o + 4].copy_from_slice(if dedans { &px } else { &d0[o..o + 4] });
        }
    }
}
