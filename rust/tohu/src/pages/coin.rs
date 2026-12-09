// The row at the bottom right (raccourcis.js #coin, accueil.js #jeu-btns): an icon and its key in each button, dim until hovered; in the game the rules book (I),
// the flag (L), the skull (K, tirs::SUICIDE), « Debug » (P, debug.rs), the speaker (N), the help (H); in the room the speaker and the help.
use bevy::{prelude::*, ui::FocusPolicy};
use super::{Pages, Quoi};
use crate::{hud::{hex, Look}, salle::Phase};

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Coin { Regles, Abandon, Suicide, Debug, Son, Aide }
#[derive(Component)]
pub(super) struct Rangee;

// drawn again at each phase: the game's buttons in the game, the help everywhere it is shown
pub(super) fn poser(mut commands: Commands, look: Res<Look>, assets: Res<AssetServer>, phase: Res<State<Phase>>, d: Res<super::debug::Debug>, vieille: Query<Entity, With<Rangee>>) {
    for e in &vieille { commands.entity(e).despawn(); }
    let boutons: &[(Coin, &str, &str)] = match phase.get() {
        Phase::Jeu => &[(Coin::Regles, "livre", "I"), (Coin::Abandon, "drapeau", "L"), (Coin::Suicide, "crane", "K"), (Coin::Debug, "debug", "P"), (Coin::Son, "son", "N"), (Coin::Aide, "aide", "H")],
        Phase::Salle => &[(Coin::Son, "son", "N"), (Coin::Aide, "aide", "H")],
        _ => return,
    };
    let row = commands.spawn((Rangee, GlobalZIndex(45), Node { position_type: PositionType::Absolute, right: Val::Px(14.0), bottom: Val::Px(14.0), column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() })).id();
    for &(c, icone, k) in boutons {
        let (fond, bord, encre) = teintes(c, false, d.0);
        commands.spawn((c, Interaction::None, FocusPolicy::Block, BackgroundColor(fond), BorderColor::all(bord), ChildOf(row),
            Node { height: Val::Px(30.0), column_gap: Val::Px(5.0), align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(8.0), Val::ZERO), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(9.0)), ..default() }))
            .with_children(|b| {
                b.spawn((ImageNode { image: assets.load(format!("pages/icone-{icone}.png")), color: encre, ..default() }, Node { width: Val::Px(16.0), height: Val::Px(16.0), ..default() }));
                if c == Coin::Debug { b.spawn((Text::new("Debug"), look.fredoka(13.0, 600), TextColor(encre))); }
                b.spawn((BorderColor::all(encre.with_alpha(encre.alpha() * 0.8)), Node { padding: UiRect::axes(Val::Px(4.0), Val::ZERO), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(4.0)), ..default() }))
                    .with_child((Text::new(k), look.fredoka(11.0, 600), TextColor(encre.with_alpha(encre.alpha() * 0.8))));
            });
    }
}

// the button's glass, its edge, its ink; the CSS's opacity 0.7 at rest folded into the alphas; Debug on: gold (#mode-debug.on)
fn teintes(c: Coin, sur: bool, debug: bool) -> (Color, Color, Color) {
    if c == Coin::Debug && debug { return (hex("#ffd84acc"), hex("#ffffff38"), hex("#241a2c")); }
    let a = if sur { 1.0 } else { 0.7 };
    let fond = if sur && c == Coin::Abandon { hex("#a0303080") } else { hex("#1c162680") };
    (fond.with_alpha(fond.alpha() * a), hex("#ffffff38").with_alpha(0.22 * a), if sur { Color::WHITE } else { hex("#ffffffb0").with_alpha(0.69 * a) })
}

pub(super) fn cliquer(clics: Query<(&Interaction, &Coin), Changed<Interaction>>, mut p: ResMut<Pages>, mut d: ResMut<super::debug::Debug>) {
    for (i, c) in &clics {
        if *i != Interaction::Pressed { continue; }
        crate::sons::joue("clic", None);
        match c {
            Coin::Regles => p.ouverte = Some(Quoi::Regles),
            Coin::Abandon => p.ouverte = Some(Quoi::Abandon),
            Coin::Aide => p.ouverte = Some(Quoi::Aide),
            Coin::Son => p.ouverte = Some(Quoi::Son),
            Coin::Debug => d.0 = !d.0,
            Coin::Suicide => crate::tirs::SUICIDE.store(true, std::sync::atomic::Ordering::Relaxed),
        }
    }
}

// hovered: bright (the CSS's :hover)
pub(super) fn survol(d: Res<super::debug::Debug>, mut q: Query<(Entity, &Interaction, &Coin, &Children, &mut BackgroundColor), Changed<Interaction>>, mut bords: Query<&mut BorderColor>, mut icones: Query<&mut ImageNode>, kids: Query<&Children>, mut textes: Query<&mut TextColor>) {
    for (b, i, c, enfants, mut bg) in &mut q {
        let (fond, bord, encre) = teintes(*c, *i != Interaction::None, d.0);
        bg.0 = fond;
        if let Ok(mut e) = bords.get_mut(b) { *e = BorderColor::all(bord); }
        for e in enfants.iter() {
            if let Ok(mut im) = icones.get_mut(e) { im.color = encre; }
            if let Ok(mut t) = textes.get_mut(e) { t.0 = encre; } // « Debug »
            if let Ok(mut b) = bords.get_mut(e) { *b = BorderColor::all(encre.with_alpha(encre.alpha() * 0.8)); }
            for t in kids.get(e).into_iter().flat_map(|k| k.iter()) { if let Ok(mut tc) = textes.get_mut(t) { tc.0 = encre.with_alpha(encre.alpha() * 0.8); } }
        }
    }
}
