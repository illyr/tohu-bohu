// Lot 4f, what opens over the game and the room (jeu/regles.js the rules book, jeu/fiche.js the 8 sheets, raccourcis.js the keys' help, accueil.js « J'abandonne ? »):
// all drawn here: the rules (regles.rs, the numbers from the game's constants), a sheet (fiche.rs, its two little scenes played each frame), the help, the giving up. The rules by I in the game or « Règles du jeu » in the room, a sheet by « Fiche » on a room
// card, the help by H, the giving up by L in the game, « Son et texte » by N (son.rs), the perf readings by P in the game (debug.rs); the corner row's buttons too (coin.rs). Échap, the same key, « Retour » or « Fermer » closes; the mouse free
// while open (marche::souris). TOHU_PAGE=regles, aide, abandon, son, debug or 1–8 (a sheet) opens it at the start, TOHU_DEFILE=px scrolled (the captures).
#![allow(deprecated)] // Interaction: bevy_ui's picking widgets would need the picking feature for a few buttons (as salle/)
use bevy::{input::mouse::{AccumulatedMouseScroll, MouseScrollUnit}, prelude::*, text::LetterSpacing, ui::FocusPolicy, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
use crate::{hud::{hex, Look, GOLD}, salle::Phase};

mod coin;
pub mod debug;
mod fiche;
mod regles;
mod son;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Quoi { Regles, Fiche(usize), Aide, Abandon, Son }

/// what is open over the game or the room, if anything
#[derive(Resource, Default)]
pub struct Pages { pub ouverte: Option<Quoi> }
pub fn ouverte(p: &Option<Res<Pages>>) -> bool { p.as_ref().is_some_and(|p| p.ouverte.is_some()) }

#[derive(Component)]
struct Page;
#[derive(Component)]
struct Fermer; // « Retour », « Fermer », « Non, je reste », the dark around a box
#[derive(Component)]
struct Oui; // « Oui, j'abandonne »
#[derive(Component)]
struct Defile;

pub struct PagesPlugin;
impl Plugin for PagesPlugin {
    fn build(&self, app: &mut App) {
        if !crate::heros::jeu_actif() || std::env::var("TOHU_SANS").is_ok_and(|s| s.contains("hud")) { return; } // drawn with the HUD's looks, in the room's phases
        let debut = std::env::var("TOHU_PAGE").ok().and_then(|v| match v.as_str() { "regles" => Some(Quoi::Regles), "aide" => Some(Quoi::Aide), "abandon" => Some(Quoi::Abandon), "son" => Some(Quoi::Son), _ => v.parse::<usize>().ok().map(|n| Quoi::Fiche(n.clamp(1, 8) - 1)) });
        app.insert_resource(Pages { ouverte: debut }).insert_resource(debug::Debug(std::env::var("TOHU_PAGE").is_ok_and(|v| v == "debug"))).insert_resource(crate::hud::Texte(son::texte()))
            .add_systems(Update, ((fermer_au_changement, coin::poser).run_if(state_changed::<Phase>), touches, debug::basculer, coin::cliquer, son::cliquer, coin::poser.run_if(resource_changed::<debug::Debug>), montrer, son::glisser, son::suivre, defiler, coin::survol, debug::poser, debug::lire, decaler, fiche::jouer).chain());
    }
}

// a phase that changes (the game's end, the count) closes it
fn fermer_au_changement(mut p: ResMut<Pages>, mut vu: Local<bool>) {
    if !*vu { *vu = true; return; } // the first phase entered is no change (TOHU_PAGE)
    p.ouverte = None;
}

// I (the game), H, L (the game) open or close theirs; Échap and the closing buttons close; « Oui, j'abandonne »: back to the room (accueil.js home)
fn touches(keys: Res<ButtonInput<KeyCode>>, phase: Res<State<Phase>>, mut p: ResMut<Pages>, mut next: ResMut<NextState<Phase>>, saisie: Option<Res<crate::salle::ecran::Saisie>>,
    fermer: Query<&Interaction, (With<Fermer>, Changed<Interaction>)>, oui: Query<&Interaction, (With<Oui>, Changed<Interaction>)>,
    client: Option<Res<bevy_replicon_iroh::IrohClient>>, mut envoi: MessageWriter<crate::salle::Regle>, time: Res<Time>, mut depuis: Local<f32>) {
    let jeu = *phase.get() == Phase::Jeu;
    if saisie.is_some_and(|s| s.champ.is_some()) { return; } // typing a first name or a code
    for (k, q, ici) in [(KeyCode::KeyI, Quoi::Regles, jeu), (KeyCode::KeyH, Quoi::Aide, true), (KeyCode::KeyL, Quoi::Abandon, jeu), (KeyCode::KeyN, Quoi::Son, true)] {
        if ici && keys.just_pressed(k) { p.ouverte = if p.ouverte == Some(q) { None } else { Some(q) }; }
    }
    if p.ouverte.is_some() && (keys.just_pressed(KeyCode::Escape) || fermer.iter().any(|i| *i == Interaction::Pressed)) {
        crate::sons::joue("clic", None);
        p.ouverte = None;
    }
    *depuis = if jeu { *depuis + time.delta_secs() } else { 0.0 };
    let essai = crate::reglages::lire::<f32>("TOHU_ABANDON").is_some_and(|s| jeu && *depuis >= s && *depuis - time.delta_secs() < s); // TOHU_ABANDON=s: gives up s into the game (the tests)
    if essai || oui.iter().any(|i| *i == Interaction::Pressed) {
        crate::sons::joue("clic", None);
        if client.is_some() { envoi.write(crate::salle::Regle::Abandon); } // its animal a bot on the host's
        next.set(Phase::Salle);
    }
}

// drawn when it changes, over everything; the mouse given back, taken again in the game when it closes
fn montrer(mut commands: Commands, p: Res<Pages>, v: Res<crate::sons::volumes::Volumes>, ui: Res<crate::hud::Texte>, (cartes, armes, time): (Res<crate::hud::Cartes>, Res<crate::tirs::Armes>, Res<Time>), look: Res<Look>, assets: Res<AssetServer>, phase: Res<State<Phase>>, vieilles: Query<Entity, With<Page>>, mut w: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>) {
    if !p.is_changed() { return; }
    for e in &vieilles { commands.entity(e).despawn(); }
    let jeu = *phase.get() == Phase::Jeu;
    if let Ok((win, mut c)) = w.single_mut() {
        if p.ouverte.is_some() { (c.grab_mode, c.visible) = (CursorGrabMode::None, true); } else if jeu && win.focused { (c.grab_mode, c.visible) = (CursorGrabMode::Locked, false); }
    }
    let plein = || Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    let bouton = |mot: &str, fond: &str, bord: &str, pad: UiRect, r: f32| (Interaction::None, FocusPolicy::Block, BackgroundColor(hex(fond)), BorderColor::all(hex(bord)),
        Node { padding: pad, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(r)), ..default() }, children![(Text::new(mot), look.fredoka(15.0, 600), TextColor::WHITE)]);
    // a dark veil, a click on it closes, and the box in its middle
    let boite = |commands: &mut Commands, voile: &str, fond: &str, n: Node| {
        let root = commands.spawn((Page, Fermer, Interaction::None, GlobalZIndex(60), BackgroundColor(hex(voile)), Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..plein() })).id();
        commands.spawn((FocusPolicy::Block, BackgroundColor(hex(fond)), BorderColor::all(hex("#ffffff2e")), BoxShadow::new(hex("#00000070"), Val::ZERO, Val::Px(12.0), Val::ZERO, Val::Px(32.0)),
            Node { flex_direction: FlexDirection::Column, border: UiRect::all(Val::Px(1.0)), ..n }, ChildOf(root))).id()
    };
    match p.ouverte {
        None => {}
        Some(q @ (Quoi::Regles | Quoi::Fiche(_))) => {
            // regles.js #regles: three soft glows on the night
            let fond = if let Quoi::Fiche(sp) = q { fiche::fond(cartes.hue(sp)) } else { BackgroundGradient(vec![
                Gradient::Radial(RadialGradient::new(UiPosition::TOP_LEFT.at_percent(18.0, 4.0), RadialGradientShape::FarthestCorner, vec![ColorStop::auto(hex("#6a4a8a")), ColorStop::percent(hex("#6a4a8a00"), 46.0)])),
                Gradient::Radial(RadialGradient::new(UiPosition::TOP_LEFT.at_percent(88.0, 30.0), RadialGradientShape::FarthestCorner, vec![ColorStop::auto(hex("#2f4a7a")), ColorStop::percent(hex("#2f4a7a00"), 50.0)])),
                Gradient::Radial(RadialGradient::new(UiPosition::TOP_LEFT.at_percent(40.0, 100.0), RadialGradientShape::FarthestCorner, vec![ColorStop::auto(hex("#5a3a58")), ColorStop::percent(hex("#1d1730"), 70.0)])),
            ]) };
            commands.spawn((Page, GlobalZIndex(60), fond, plein()));
            let root = commands.spawn((Page, Defile, GlobalZIndex(60), ScrollPosition(Vec2::new(0.0, crate::reglages::lire::<f32>("TOHU_DEFILE").unwrap_or(0.0))),
                Node { overflow: Overflow::scroll_y(), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..plein() })).id();
            match q {
                Quoi::Fiche(sp) => fiche::dessiner(&mut commands, &look, &cartes, &armes, root, sp, time.elapsed_secs()),
                _ => regles::dessiner(&mut commands, &look, &assets, root),
            }
            // regles.js .retour: a glass pill, fixed at the top right (no ← in the fonts)
            commands.spawn((Page, Fermer, Interaction::None, FocusPolicy::Block, GlobalZIndex(61), BackgroundColor(hex("#140f22c0")), BorderColor::all(hex("#ffffff3a")), BoxShadow::new(hex("#00000055"), Val::ZERO, Val::Px(8.0), Val::ZERO, Val::Px(24.0)),
                Node { position_type: PositionType::Absolute, top: Val::Px(18.0), right: Val::Px(24.0), padding: UiRect::new(Val::Px(18.0), Val::Px(20.0), Val::Px(11.0), Val::Px(11.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }))
                .with_child((Text::new(if jeu { "Retour au jeu" } else { "Retour à la room" }), look.fredoka(15.0, 600), TextColor::WHITE, LetterSpacing::Px(0.4)));
        }
        Some(Quoi::Aide) => { // raccourcis.js #raccourcis: the keys in a box, « Fermer » at its right
            let bx = boite(&mut commands, "#00000077", "#1c1626e6", Node { width: Val::Px(560.0), max_width: Val::Percent(100.0), padding: UiRect::new(Val::Px(22.0), Val::Px(22.0), Val::Px(18.0), Val::Px(20.0)), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() });
            commands.spawn((Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Start, margin: UiRect::bottom(Val::Px(10.0)), ..default() }, ChildOf(bx))).with_children(|h| {
                h.spawn((Text::new("Raccourcis"), look.lilita(30.0), TextColor(hex(GOLD))));
                h.spawn((bouton("Fermer", "#ffffff1f", "#ffffff2e", UiRect::axes(Val::Px(16.0), Val::Px(7.0)), 12.0), Fermer));
            });
            let dl = commands.spawn((Node { display: Display::Grid, grid_template_columns: vec![GridTrack::auto(), GridTrack::flex(1.0)], row_gap: Val::Px(8.0), column_gap: Val::Px(16.0), align_items: AlignItems::Center, ..default() }, ChildOf(bx))).id();
            for (k, v) in regles::KEYS {
                commands.spawn((Node { justify_content: JustifyContent::End, ..default() }, ChildOf(dl))).with_child((BackgroundColor(hex("#ffffff14")), BorderColor::all(hex("#ffffff40")),
                    Node { padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() }, children![(Text::new(k), look.fredoka(15.0, 600), TextColor(hex("#f6f2ff")))]));
                commands.spawn((Text::new(v), look.fredoka(15.0, 500), TextColor(hex("#c9bfdc")), ChildOf(dl)));
            }
        }
        Some(Quoi::Son) => { // volumes.js #volumes
            let bx = boite(&mut commands, "#00000077", "#1c1626e6", Node { width: Val::Px(520.0), max_width: Val::Percent(100.0), max_height: Val::Percent(100.0), padding: UiRect::new(Val::Px(22.0), Val::Px(22.0), Val::Px(18.0), Val::Px(20.0)), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() });
            son::dessiner(&mut commands, bx, &look, &assets, &v, ui.0, Fermer);
        }
        Some(Quoi::Abandon) => { // accueil.js #abandon
            let bx = boite(&mut commands, "#00000088", "#1c1626ee", Node { align_items: AlignItems::Center, row_gap: Val::Px(10.0), padding: UiRect::new(Val::Px(28.0), Val::Px(28.0), Val::Px(22.0), Val::Px(24.0)), border_radius: BorderRadius::all(Val::Px(20.0)), ..default() });
            commands.spawn((Text::new("J'abandonne ?"), look.lilita(36.0), TextColor(hex(GOLD)), ChildOf(bx)));
            commands.spawn((Text::new("La partie s'arrête pour toi, retour à la room."), look.fredoka(15.0, 500), TextColor(hex("#d6cde6")), ChildOf(bx)));
            let pad = UiRect::axes(Val::Px(20.0), Val::Px(9.0));
            commands.spawn((Node { column_gap: Val::Px(10.0), margin: UiRect::top(Val::Px(6.0)), ..default() }, ChildOf(bx))).with_children(|r| {
                r.spawn((bouton("Non, je reste", "#ffffff1c", "#ffffff2e", pad, 999.0), Fermer));
                r.spawn((bouton("Oui, j'abandonne", "#b8463e", "#e0807866", pad, 999.0), Oui));
            });
        }
    }
}

// the board right of the readings while they are shown (perf.js #score { left: 332px })
fn decaler(d: Res<debug::Debug>, mut q: Query<&mut Node, With<crate::hud::Score>>) {
    if !d.is_changed() { return; }
    for mut n in &mut q { n.left = Val::Px(if d.0 { 332.0 } else { 16.0 }); }
}

// the wheel scrolls a page (bevy_ui leaves the wheel to us, as salle/recap.rs)
fn defiler(roue: Res<AccumulatedMouseScroll>, mut q: Query<&mut ScrollPosition, With<Defile>>) {
    if roue.delta.y == 0.0 { return; }
    let k = if roue.unit == MouseScrollUnit::Line { 40.0 } else { 1.0 };
    for mut s in &mut q { s.0.y = (s.0.y - roue.delta.y * k).max(0.0); }
}
