// « Debug P » in the game (perf.js lite, vignette.js tohu-debug): the readings only, top left, the board moved right of them (#score left 332). Anti-cheat, as the
// JS: no part off, no frozen world (those are TOHU_… switches, reglages.rs). The images a second, what one could reach, a frame's mean and its 1 % worst,
// each pass's GPU and CPU time summed (mesure.rs's RenderDiagnosticsPlugin), a 5 s curve. shortcut: no draw calls nor triangles (bevy counts none without
// its picking of passes), and no « Envoyer à l'hôte » yet. The network's line: a guest's ping to its host (reseau.rs), the host's room.
use bevy::{diagnostic::DiagnosticsStore, prelude::*};
use crate::hud::{hex, Look, GOLD};

const KEEP: f32 = 5.0;
const BARRES: usize = 92;
const HAUT: f32 = 46.0;

/// the readings shown
#[derive(Resource, Default)]
pub struct Debug(pub bool);

#[derive(Component)]
pub(super) struct Panneau;
#[derive(Component)]
pub(super) enum Ligne { Fps, Peut, Ms, Passes, Ecran, Reseau }
#[derive(Component)]
pub(super) struct Barre(usize);
#[derive(Component)]
pub(super) struct Repere(f32);

// P toggles it in the game; the game left, closed
pub(super) fn basculer(keys: Res<ButtonInput<KeyCode>>, phase: Res<State<crate::salle::Phase>>, mut d: ResMut<Debug>) {
    let jeu = *phase.get() == crate::salle::Phase::Jeu;
    if jeu && keys.just_pressed(KeyCode::KeyP) { d.0 = !d.0; }
    if !jeu && d.0 { d.0 = false; }
}

pub(super) fn poser(mut commands: Commands, d: Res<Debug>, look: Res<Look>, vieux: Query<Entity, With<Panneau>>) {
    if !d.is_changed() { return; }
    for e in &vieux { commands.entity(e).despawn(); }
    if !d.0 { return; }
    let dim = hex("#c9bfdc");
    let bx = commands.spawn((Panneau, GlobalZIndex(50), BackgroundColor(hex("#1c1626e0")), BorderColor::all(hex("#ffffff2e")),
        Node { position_type: PositionType::Absolute, left: Val::Px(16.0), top: Val::Px(16.0), width: Val::Px(300.0), flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() })).id();
    commands.spawn((Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, ..default() }, ChildOf(bx))).with_children(|r| {
        r.spawn((Text::default(), look.fredoka(12.0, 400), TextColor::WHITE)).with_children(|t| {
            t.spawn((Ligne::Fps, TextSpan::new("–"), look.lilita(26.0), TextColor(hex(GOLD))));
            t.spawn((TextSpan::new(" img/s"), look.fredoka(12.0, 400), TextColor::WHITE));
        });
        r.spawn((Ligne::Peut, Text::default(), look.fredoka(12.0, 400), TextColor(dim)));
    });
    for l in [Ligne::Ms, Ligne::Passes, Ligne::Ecran, Ligne::Reseau] { commands.spawn((l, Text::default(), look.fredoka(12.0, 400), TextColor(dim), ChildOf(bx))); }
    // the curve: each bar a 5 s / BARRES slice's worst frame, the 120, 60 and 30 img/s marks
    let c = commands.spawn((BackgroundColor(hex("#00000040")), Node { height: Val::Px(HAUT), margin: UiRect::vertical(Val::Px(6.0)), border_radius: BorderRadius::all(Val::Px(6.0)), overflow: Overflow::clip(), align_items: AlignItems::End, ..default() }, ChildOf(bx))).id();
    for i in 0..BARRES { commands.spawn((Barre(i), BackgroundColor(hex(GOLD)), Node { flex_grow: 1.0, height: Val::Px(0.0), ..default() }, ChildOf(c))); }
    for (v, n) in [(8.33, "120"), (16.67, "60"), (33.3, "30")] {
        commands.spawn((Repere(v), BackgroundColor(hex("#ffffff30")), Node { position_type: PositionType::Absolute, left: Val::ZERO, right: Val::ZERO, height: Val::Px(1.0), ..default() }, ChildOf(c)))
            .with_child((Text::new(n), look.fredoka(9.0, 400), TextColor(hex("#ffffff70")), Node { position_type: PositionType::Absolute, left: Val::Px(2.0), bottom: Val::Px(0.0), ..default() }));
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn lire(time: Res<Time<Real>>, d: Res<Debug>, net: Option<Res<crate::reseau::Reseau>>, lat: Option<Res<crate::reseau::Latence>>, diag: Res<DiagnosticsStore>, win: Query<&Window, With<bevy::window::PrimaryWindow>>, mut hist: Local<Vec<(f32, f32)>>, mut tic: Local<f32>,
    mut lignes: Query<(&Ligne, Option<&mut Text>, Option<&mut TextSpan>)>, mut barres: Query<(&Barre, &mut Node), Without<Repere>>, mut reperes: Query<(&Repere, &mut Node, &mut Visibility), Without<Barre>>) {
    let now = time.elapsed_secs();
    hist.push((now, time.delta_secs() * 1000.0));
    hist.retain(|h| now - h.0 < KEEP);
    if !d.0 || now - *tic < 0.25 { return; } // 4 times a second, as the JS
    *tic = now;
    let un: Vec<f32> = hist.iter().filter(|h| now - h.0 < 1.0).map(|h| h.1).collect();
    if un.is_empty() { return; }
    let ms = un.iter().sum::<f32>() / un.len() as f32;
    let mut tri: Vec<f32> = hist.iter().map(|h| h.1).collect();
    tri.sort_by(f32::total_cmp);
    let pire = tri[((tri.len() as f32 * 0.99) as usize).min(tri.len() - 1)];
    let somme = |k: &str| diag.iter().filter(|d| d.path().as_str().ends_with(k)).filter_map(|d| d.smoothed()).sum::<f64>();
    let (gpu, cpu) = (somme("elapsed_gpu"), somme("elapsed_cpu"));
    for (l, t, s) in &mut lignes {
        let v = match l {
            Ligne::Fps => un.len().to_string(),
            Ligne::Peut => format!("possible {} img/s", (1000.0 / ms).round()),
            Ligne::Ms => format!("image {ms:.1} ms · 1 % pires {pire:.1} ms"),
            Ligne::Passes => if gpu > 0.0 { format!("GPU des passes {gpu:.1} · CPU rendu {cpu:.1} ms") } else { "GPU des passes : non mesuré ici".into() },
            Ligne::Reseau => match (net.as_deref(), lat.as_ref().and_then(|l| l.0)) {
                (Some(n), Some(p)) if n.invite => format!("réseau : ping {p:.0} ms vers l'hôte"),
                (Some(n), _) if !n.code.is_empty() => format!("réseau : hôte de la room {}", n.code),
                _ => "réseau : seul".into(),
            },
            Ligne::Ecran => win.single().map_or(String::new(), |w| format!("{} × {} px · pixels ×{}", w.physical_width(), w.physical_height(), w.scale_factor())),
        };
        if let Some(mut t) = t { t.0 = v; } else if let Some(mut s) = s { s.0 = v; }
    }
    let top = (pire * 1.2).max(34.0);
    let mut pics = [0.0f32; BARRES];
    for h in hist.iter() { let i = (((KEEP - (now - h.0)) / KEEP * BARRES as f32) as usize).min(BARRES - 1); pics[i] = pics[i].max(h.1); }
    for (b, mut n) in &mut barres { n.height = Val::Px(HAUT * (pics[b.0] / top).min(1.0)); }
    for (r, mut n, mut v) in &mut reperes { n.bottom = Val::Px(HAUT * r.0 / top); *v = if r.0 < top { Visibility::Inherited } else { Visibility::Hidden }; }
}
