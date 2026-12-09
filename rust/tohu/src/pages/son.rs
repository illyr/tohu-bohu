// « Son et texte » (jeu/volumes.js #volumes), by N or the corner's speaker, in the room and the game: a slider for each sound section (sons/volumes.rs),
// its % and a ▶ to try it, then the text's size (TEXTES), « Par défaut », « Fermer ». The size multiplies bevy's UiScale (hud::echelle): the whole interface grows, as the JS's --t zoom.
use bevy::{prelude::*, ui::{FocusPolicy, RelativeCursorPosition}};
use super::Pages;
use crate::{hud::{hex, Look, GOLD}, sons::volumes::{fichier, Volumes, SECTIONS}};

pub const TEXTES: [(&str, f32); 4] = [("Petite", 0.85), ("Normale", 1.0), ("Grande", 1.2), ("Très grande", 1.4)];

/// the player's text size, kept in ~/.config/tohu-bohu/texte (localStorage « tohu-texte »)
pub(super) fn texte() -> f32 {
    let f = fichier("texte").and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| s.trim().parse().ok()).unwrap_or(1.0);
    if TEXTES.iter().any(|t| t.1 == f) { f } else { 1.0 }
}

#[derive(Component)]
pub(super) struct Curseur(usize);
#[derive(Component)]
pub(super) struct Plein(usize);
#[derive(Component)]
pub(super) struct Pouce(usize);
#[derive(Component)]
pub(super) struct Sortie(usize);
#[derive(Component)]
pub(super) enum Clic { Essai(&'static str), Taille(f32), Defaut }

// the box's inside, under the box pages::montrer drew
pub(super) fn dessiner(commands: &mut Commands, bx: Entity, look: &Look, assets: &AssetServer, v: &Volumes, ui: f32, fermer: impl Bundle) {
    commands.spawn((Text::new("Son et texte"), look.lilita(30.0), TextColor(hex(GOLD)), Node { margin: UiRect::bottom(Val::Px(12.0)), ..default() }, ChildOf(bx)));
    for (i, (_, nom, quoi, essai)) in SECTIONS.into_iter().enumerate() {
        let bord = match i { 0 => Color::NONE, 1 => hex("#ffffff40"), _ => hex("#ffffff1a") };
        let row = commands.spawn((BorderColor::all(bord), ChildOf(bx), Node { display: Display::Grid, grid_template_columns: vec![GridTrack::flex(1.0), GridTrack::px(150.0), GridTrack::px(44.0), GridTrack::px(30.0)],
            column_gap: Val::Px(10.0), align_items: AlignItems::Center, padding: UiRect::new(Val::ZERO, Val::ZERO, Val::Px(9.0), Val::Px(if i == 0 { 14.0 } else { 9.0 })), border: UiRect::top(Val::Px(1.0)), ..default() })).id();
        commands.spawn((Node { flex_direction: FlexDirection::Column, ..default() }, ChildOf(row)))
            .with_children(|c| { c.spawn((Text::new(nom), look.fredoka(15.0, 600), TextColor(hex("#f6f2ff")))); c.spawn((Text::new(quoi), look.fredoka(12.5, 500), TextColor(hex("#c9bfdc")))); });
        // the range input, accent gold: the track filled to the thumb
        let k = v.0[i] as f32;
        commands.spawn((Curseur(i), Interaction::None, FocusPolicy::Block, RelativeCursorPosition::default(), Node { height: Val::Px(22.0), ..default() }, ChildOf(row))).with_children(|c| {
            c.spawn((BackgroundColor(hex("#ffffff40")), Node { position_type: PositionType::Absolute, top: Val::Px(8.0), width: Val::Percent(100.0), height: Val::Px(6.0), border_radius: BorderRadius::MAX, ..default() }))
                .with_child((Plein(i), BackgroundColor(hex(GOLD)), Node { width: Val::Percent(k), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() }));
            c.spawn((Pouce(i), BackgroundColor(hex(GOLD)), BorderColor::all(hex("#1c1626")), BoxShadow::new(hex("#00000055"), Val::ZERO, Val::Px(1.0), Val::ZERO, Val::Px(3.0)),
                Node { position_type: PositionType::Absolute, left: Val::Percent(k), top: Val::Px(3.0), width: Val::Px(16.0), height: Val::Px(16.0), margin: UiRect::left(Val::Px(-8.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }));
        });
        commands.spawn((Sortie(i), Text::new(format!("{} %", v.0[i])), look.fredoka(15.0, 600), TextColor(hex("#c9bfdc")), Node { justify_self: JustifySelf::End, ..default() }, ChildOf(row)));
        match essai {
            Some(ev) => { commands.spawn((Clic::Essai(ev), Interaction::None, FocusPolicy::Block, BackgroundColor(hex("#ffffff14")), BorderColor::all(hex("#ffffff2e")), ChildOf(row),
                Node { width: Val::Px(30.0), height: Val::Px(26.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() }))
                .with_child((ImageNode::new(assets.load("pages/icone-son.png")), Node { width: Val::Px(14.0), height: Val::Px(14.0), ..default() })); } // no ▶ in the fonts: the speaker
            None => { commands.spawn((Node::default(), ChildOf(row))); }
        }
    }
    commands.spawn((Text::new("Texte"), look.lilita(22.0), TextColor(hex(GOLD)), Node { margin: UiRect::new(Val::ZERO, Val::ZERO, Val::Px(16.0), Val::Px(4.0)), ..default() }, ChildOf(bx)));
    commands.spawn((Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(6.0), row_gap: Val::Px(6.0), padding: UiRect::axes(Val::ZERO, Val::Px(8.0)), ..default() }, ChildOf(bx))).with_children(|r| {
        for (nom, f) in TEXTES {
            let on = f == ui;
            r.spawn((Clic::Taille(f), Interaction::None, FocusPolicy::Block, BackgroundColor(hex(if on { "#ffd84a33" } else { "#ffffff14" })), BorderColor::all(hex(if on { GOLD } else { "#ffffff2e" })),
                Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(12.0)), ..default() },
                children![(Text::new(nom), look.fredoka(14.0 * f, 600), TextColor::WHITE)]));
        }
    });
    let bas = commands.spawn((Node { justify_content: JustifyContent::SpaceBetween, margin: UiRect::top(Val::Px(14.0)), ..default() }, ChildOf(bx))).id();
    let bouton = |mot: &str| (Interaction::None, FocusPolicy::Block, BackgroundColor(hex("#ffffff1f")), BorderColor::all(hex("#ffffff2e")),
        Node { padding: UiRect::axes(Val::Px(16.0), Val::Px(7.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(12.0)), ..default() }, children![(Text::new(mot.to_string()), look.fredoka(15.0, 600), TextColor::WHITE)]);
    commands.spawn((bouton("Par défaut"), Clic::Defaut, ChildOf(bas)));
    commands.spawn((bouton("Fermer"), fermer, ChildOf(bas)));
}

// held on a slider: its value follows the mouse, by 5 %
pub(super) fn glisser(q: Query<(&Interaction, &RelativeCursorPosition, &Curseur)>, mut v: ResMut<Volumes>) {
    for (i, r, c) in &q {
        let (Interaction::Pressed, Some(n)) = (i, r.normalized) else { continue };
        let k = ((n.x + 0.5).clamp(0.0, 1.0) * 20.0).round() as u8 * 5;
        if v.0[c.0] != k { v.0[c.0] = k; v.ecrire(); }
    }
}

// the sliders and their % follow the volumes
pub(super) fn suivre(v: Res<Volumes>, mut plein: Query<(&Plein, &mut Node), Without<Pouce>>, mut pouce: Query<(&Pouce, &mut Node), Without<Plein>>, mut sorties: Query<(&Sortie, &mut Text)>) {
    if !v.is_changed() { return; }
    for (p, mut n) in &mut plein { n.width = Val::Percent(v.0[p.0] as f32); }
    for (p, mut n) in &mut pouce { n.left = Val::Percent(v.0[p.0] as f32); }
    for (s, mut t) in &mut sorties { t.0 = format!("{} %", v.0[s.0]); }
}

pub(super) fn cliquer(q: Query<(&Interaction, &Clic), Changed<Interaction>>, mut v: ResMut<Volumes>, mut ui: ResMut<crate::hud::Texte>, mut p: ResMut<Pages>) {
    for (i, c) in &q {
        if *i != Interaction::Pressed { continue; }
        match *c {
            Clic::Essai(ev) => crate::sons::avec(ev, None, crate::sons::O { ecart: Some(0.0), ..default() }),
            Clic::Taille(f) => {
                crate::sons::joue("clic", None);
                ui.0 = f;
                if let Some(path) = fichier("texte") && let Err(e) = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&path, f.to_string())) { warn!("texte : {e}"); }
                p.set_changed(); // drawn again: its buttons
            }
            Clic::Defaut => { crate::sons::joue("clic", None); *v = Volumes::default(); v.ecrire(); }
        }
    }
}
