// The room's screen (accueil.js show() and its CSS): the title, what to do now, the eight cards by team (a click: your animal; « + Bot »: a bot plays it),
// the bots' level, how the game ends (« Aux points » within a limit, « Au temps »: 5–60 min), « Bots partout », « Aucun bot », « Jouer » (an animal and two teams).
// Over the network (lot 6a): the first name (picking waits for it: the stats are kept under it), the room's code to give, a friend's to join (« Quitter »
// to be back in one's own), the players (the host's ✕ removes one), each animal's player; the bots, the level, the end and « Jouer » the host's only.
// Drawn again whole when a choice changes (a few dozen nodes).
// shortcut: the minutes by − and + (5 min steps), not a slider; no ✓ nor → (none of the three fonts has them): « − Bot », « JOUER »; no copy button (the code is 5 letters)
use bevy::{input::keyboard::{Key, KeyboardInput}, prelude::*, text::LetterSpacing};
use super::{agir, equipe, Choix, Joueur, Phase, Regle, Survol, NIVEAUX};
use crate::{hud::{hex, mix, Cartes, Look, GOLD}, pages::{Pages, Quoi}, regles::{EQUIPES, ZONES}, reseau::{Aller, Exclure, Reseau, LETTRES}};

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum B { Carte(usize), Bot(usize), Niveau(usize), Mode(bool), Moins, Plus, Tous, Aucun, Jouer, Fiche(usize), Regles, Champ(Champ), Rejoindre, Quitter, Exclure(u32) }
#[derive(Component)]
pub(super) struct Ecran;
#[derive(Component)]
pub(super) struct Etat(bool); // « Choisis ton animal ! », pulsing gold

/// the field being typed in (the keys then write there, not open the pages), what is typed
#[derive(Resource)]
pub struct Saisie { pub champ: Option<Champ>, prenom: String, code: String }
impl Default for Saisie { fn default() -> Saisie { Saisie { champ: None, prenom: super::prenom_lu(), code: String::new() } } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Champ { Prenom, Code }

const DIM: &str = "#cfc4e0";
const FOND: &str = "#140f22";

fn dessiner(commands: &mut Commands, look: &Look, c: &Cartes, choix: &Choix, net: &Reseau, saisie: &Saisie) {
    let hote = !net.invite;
    let nomj = |j: &Joueur| j.nom.clone().unwrap_or_else(|| if j.id == 1 { "Hôte".into() } else { format!("Joueur {}", j.id) });
    let (mine, tour) = (choix.moi(), choix.tour());
    let libre = !(net.invite && net.attente.is_some()) && mine.is_some_and(|m| m.nom.is_some() && (m.pick.is_some() || tour == Some(m))) && !choix.en_cours; // accueil.js free
    let root = commands.spawn((Ecran, DespawnOnExit(Phase::Salle), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column,
        row_gap: Val::Px(14.0), padding: UiRect::new(Val::Px(32.0), Val::Px(32.0), Val::Px(24.0), Val::Px(26.0)), ..default() },
        BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::auto(hex("#140f2240")), ColorStop::auto(Color::NONE), ColorStop::auto(hex("#140f2299"))])))).id();
    let ombre = |y: f32, a: &str| TextShadow { offset: Vec2::new(0.0, y), color: hex(a) };
    let haut = commands.spawn((Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Start, ..default() }, ChildOf(root))).id();
    // a text field: its words (a caret while typed in), a hint when empty
    let champ = |commands: &mut Commands, parent: Entity, ch: Champ, txt: &str, vide: &str, w: f32| {
        let on = saisie.champ == Some(ch);
        let (fond, sur) = (hex("#140f22b0"), hex("#140f22e0"));
        commands.spawn((B::Champ(ch), Interaction::None, bevy::ui::FocusPolicy::Block, Survol { fond, sur, monte: false }, BackgroundColor(fond),
            BorderColor::all(if on { hex(GOLD) } else if txt.is_empty() && ch == Champ::Prenom && !choix.en_cours { hex("#ffd84aa0") } else { hex("#ffffff40") }),
            Node { width: Val::Px(w), padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), border: UiRect::all(Val::Px(if on { 2.0 } else { 1.0 })), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() }, ChildOf(parent)))
            .with_child((Text::new(if txt.is_empty() && !on { vide.to_string() } else { format!("{txt}{}", if on { "|" } else { "" }) }), look.fredoka(17.0, 600), TextColor(if txt.is_empty() && !on { hex("#ffffff70") } else { Color::WHITE })));
    };
    let petit = |commands: &mut Commands, parent: Entity, b: B, mot: &str| {
        let (fond, sur) = (hex("#ffffff14"), hex("#ffffff2e"));
        commands.spawn((b, Interaction::None, bevy::ui::FocusPolicy::Block, Survol { fond, sur, monte: false }, Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() },
            BackgroundColor(fond), BorderColor::all(hex("#ffffff2e")), ChildOf(parent))).with_child((Text::new(mot), look.fredoka(14.0, 600), TextColor::WHITE));
    };
    // the title, the first name
    let titre = commands.spawn((Node { flex_direction: FlexDirection::Column, ..default() }, ChildOf(haut))).id();
    commands.spawn((Text::new("Tohu-Bohu"), look.shantell(96.0), TextColor(hex("#fff1cc")), ombre(2.0, "#00000099"), LetterSpacing::Px(-1.0), ChildOf(titre)));
    commands.spawn((Text::new("Huit animaux, quatre territoires : la première équipe à 100 points gagne, ou la meilleure au bout du temps"), look.fredoka(16.0, 600), TextColor::WHITE, ombre(1.0, "#000000cc"), Node { margin: UiRect::top(Val::Px(10.0)), ..default() }, ChildOf(titre)));
    let pre = commands.spawn((Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, margin: UiRect::top(Val::Px(12.0)), ..default() }, ChildOf(titre))).id();
    commands.spawn((Text::new("Ton prénom"), look.fredoka(15.0, 600), TextColor(Color::WHITE.with_alpha(0.8)), ombre(1.0, "#000000cc"), ChildOf(pre)));
    champ(commands, pre, Champ::Prenom, &saisie.prenom, "écris-le ici", 220.0);
    // the room: its code, a friend's to join, the players
    let salle = commands.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: Val::Px(8.0), padding: UiRect::all(Val::Px(14.0)), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() },
        BackgroundColor(hex("#140f2290")), ChildOf(haut))).id();
    let ligne = commands.spawn((Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() }, ChildOf(salle))).id();
    commands.spawn((Text::new(if net.code.is_empty() { "HORS LIGNE" } else { "ROOM" }), look.fredoka(14.0, 600), TextColor(hex(DIM)), LetterSpacing::Px(2.0), ChildOf(ligne)));
    commands.spawn((Text::new(net.code.clone()), look.lilita(34.0), TextColor(hex(GOLD)), LetterSpacing::Px(4.0), ombre(2.0, "#000000aa"), ChildOf(ligne)));
    let ligne = commands.spawn((Node { column_gap: Val::Px(8.0), align_items: AlignItems::Center, ..default() }, ChildOf(salle))).id();
    if hote {
        commands.spawn((Text::new("Rejoindre"), look.fredoka(14.0, 600), TextColor(Color::WHITE.with_alpha(0.75)), ChildOf(ligne)));
        champ(commands, ligne, Champ::Code, &saisie.code, "CODE", 92.0);
        if saisie.code.len() == 5 { petit(commands, ligne, B::Rejoindre, "Rejoindre"); }
    } else { petit(commands, ligne, B::Quitter, "Quitter la room"); }
    let js = commands.spawn((Node { column_gap: Val::Px(6.0), row_gap: Val::Px(6.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::End, max_width: Val::Px(460.0), ..default() }, ChildOf(salle))).id();
    for j in &choix.joueurs {
        let hue = j.pick.map(|sp| c.hue(sp));
        let p = commands.spawn((Node { column_gap: Val::Px(6.0), align_items: AlignItems::Center, padding: UiRect::new(Val::Px(4.0), Val::Px(10.0), Val::Px(3.0), Val::Px(3.0)), border: UiRect::all(Val::Px(if tour == Some(j) { 2.0 } else { 1.0 })), border_radius: BorderRadius::MAX, ..default() },
            BackgroundColor(hue.map_or(hex("#ffffff14"), |h| mix(h, hex(FOND), 0.45).with_alpha(0.85))), BorderColor::all(if tour == Some(j) { hex(GOLD) } else { hex("#ffffff2a") }), ChildOf(js))).id();
        match j.pick {
            Some(sp) => { commands.spawn((ImageNode::new(look.tete(c, sp)), Node { width: Val::Px(24.0), height: Val::Px(24.0), ..default() }, ChildOf(p))); }
            None => { commands.spawn((Node { width: Val::Px(22.0), height: Val::Px(22.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(hex("#ffffff22")), ChildOf(p)))
                .with_child((Text::new(j.id.to_string()), look.fredoka(12.0, 600), TextColor::WHITE)); }
        }
        let mot = format!("{}{}{}", nomj(j), if j.nom.is_some() && j.id == 1 { " · hôte" } else { "" }, if j.id == choix.toi { " · toi" } else { "" });
        commands.spawn((Text::new(mot), look.fredoka(13.0, 600), TextColor::WHITE, ChildOf(p)));
        if hote && j.id != choix.toi { petit(commands, p, B::Exclure(j.id), "×"); } // a guest who never picks would hold the room
    }
    commands.spawn((Node { flex_grow: 1.0, ..default() }, ChildOf(root)));
    // what to do now (accueil.js #etat)
    let (etat, dore) = if let Some(a) = &net.attente { (a.clone(), false) }
        else if choix.en_cours { ("Une partie est en cours : tu joueras la suivante".into(), false) }
        else if let Some(m) = mine {
            if m.nom.is_none() { ("Écris ton prénom en haut".into(), true) }
            else if tour == Some(m) { ("Choisis ton animal !".into(), true) }
            else if let Some(t) = tour { (format!("{} choisit son animal…", if t.id == 1 && t.nom.is_none() { "L'hôte".into() } else { nomj(t) }), false) }
            else if choix.equipes() < 2 { (if hote { "Une seule équipe : ajoute un bot d'un autre territoire" } else { "Une seule équipe : il en faut deux" }.into(), false) }
            else if hote { let n = choix.bots.iter().filter(|&&b| b).count(); (format!("Tu joues {} · {n} bot{}", c.especes[choix.moi.unwrap_or(0)].nick, if n > 1 { "s" } else { "" }), false) }
            else { ("L'hôte va lancer la partie".into(), false) }
        } else { ("…".into(), false) };
    commands.spawn((Node { justify_content: JustifyContent::Center, ..default() }, ChildOf(root)))
        .with_child((Text::new(etat), look.shantell(38.0), TextColor(if dore { hex(GOLD) } else { Color::WHITE }), ombre(2.0, "#000000cc"), Etat(dore)));
    // the cards, by team
    let milieu = commands.spawn((Node { justify_content: JustifyContent::Center, align_items: AlignItems::End, column_gap: Val::Px(14.0), ..default() }, ChildOf(root))).id();
    for z in EQUIPES {
        let (nom, hue) = equipe(c, z);
        let eq = commands.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() }, ChildOf(milieu))).id();
        commands.spawn((Node { margin: UiRect::left(Val::Px(4.0)), column_gap: Val::Px(8.0), align_items: AlignItems::Center, ..default() }, ChildOf(eq))).with_children(|t| {
            t.spawn((Node { width: Val::Px(18.0), height: Val::Px(4.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(hue)));
            t.spawn((Text::new(format!("ÉQUIPE {}", nom.to_uppercase())), look.fredoka(13.0, 600), TextColor(hue), LetterSpacing::Px(1.6), ombre(1.0, "#000000")));
        });
        let duo = commands.spawn((Node { column_gap: Val::Px(8.0), ..default() }, ChildOf(eq))).id();
        for sp in (0..8).filter(|&k| ZONES[k] == z) { carte(commands, duo, look, c, choix, sp, hote, libre); }
    }
    // the bottom row
    let bas = commands.spawn((Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, column_gap: Val::Px(10.0), flex_wrap: FlexWrap::Wrap, ..default() }, ChildOf(root))).id();
    let bouton = |commands: &mut Commands, parent: Entity, b: B, mot: &str, on: bool| {
        let (fond, sur) = if on { (hex(GOLD), hex(GOLD)) } else { (hex("#ffffff14"), hex("#ffffff2e")) };
        commands.spawn((b, Interaction::None, bevy::ui::FocusPolicy::Block, Survol { fond, sur, monte: false }, Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() },
            BackgroundColor(fond), BorderColor::all(if on { hex(GOLD) } else { hex("#ffffff2e") }), ChildOf(parent)))
            .with_child((Text::new(mot), look.fredoka(14.0, 600), TextColor(if on { hex("#2a1e3a") } else { Color::WHITE })));
    };
    let groupe = |commands: &mut Commands, mot: &str| {
        let g = commands.spawn((Node { column_gap: Val::Px(6.0), align_items: AlignItems::Center, margin: UiRect::right(Val::Px(8.0)), ..default() }, ChildOf(bas))).id();
        commands.spawn((Text::new(mot), look.fredoka(14.0, 600), TextColor(Color::WHITE.with_alpha(0.75)), Node { margin: UiRect::right(Val::Px(4.0)), ..default() }, ChildOf(g)));
        g
    };
    if !hote { // accueil.js .note
        let m = if choix.temps { format!("au temps {} min", choix.min) } else { format!("aux points, max {} min", choix.lim) };
        commands.spawn((Text::new(format!("L'hôte choisit les bots et lance la partie · bots {} · {m}", NIVEAUX[choix.niveau])), look.fredoka(15.0, 600), TextColor(Color::WHITE.with_alpha(0.8)), ombre(1.0, "#000000cc"), ChildOf(bas)));
        bouton(commands, bas, B::Regles, "Règles du jeu", false);
        return;
    }
    let g = groupe(commands, "Bots");
    for (i, n) in ["Facile", "Normal", "Difficile"].iter().enumerate() { bouton(commands, g, B::Niveau(i), n, choix.niveau == i); }
    let g = groupe(commands, "Fin");
    bouton(commands, g, B::Mode(false), "Aux points", !choix.temps);
    bouton(commands, g, B::Mode(true), "Au temps", choix.temps);
    bouton(commands, g, B::Moins, "−", false);
    let min = if choix.temps { choix.min } else { choix.lim };
    commands.spawn((Text::new(if choix.temps { format!("{min} min") } else { format!("max {min} min") }), look.fredoka(14.0, 600), TextColor::WHITE, Node { min_width: Val::Px(78.0), justify_content: JustifyContent::Center, ..default() }, ChildOf(g)));
    bouton(commands, g, B::Plus, "+", false);
    bouton(commands, bas, B::Tous, "Bots partout", false);
    bouton(commands, bas, B::Aucun, "Aucun bot", false);
    bouton(commands, bas, B::Regles, "Règles du jeu", false);
    let ok = choix.pret();
    let (fond, sur) = if ok { (hex(GOLD), hex("#ffe066")) } else { (hex("#ffffff12"), hex("#ffffff12")) };
    commands.spawn((B::Jouer, Interaction::None, bevy::ui::FocusPolicy::Block, Survol { fond, sur, monte: false }, Node { margin: UiRect::left(Val::Px(8.0)), padding: UiRect::axes(Val::Px(36.0), Val::Px(15.0)), column_gap: Val::Px(14.0), align_items: AlignItems::Center,
        border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(fond), BorderColor::all(if ok { hex("#ffe7a0") } else { hex("#ffffff2a") }),
        BoxShadow::new(if ok { hex("#ffd84a24") } else { Color::NONE }, Val::ZERO, Val::ZERO, Val::Px(5.0), Val::ZERO), ChildOf(bas))).with_children(|j| {
        let col = if ok { hex("#2a1e0c") } else { hex("#ffffff70") };
        j.spawn((Text::new("JOUER"), look.fredoka(19.0, 600), TextColor(col), LetterSpacing::Px(3.0)));
    });
}

// a species' card (accueil.js .p): its tag (Toi, its player, Bot), « + Bot » (the host), the portrait, its name (its player's « alias »), species, weapon and spell;
// a click picks it when free and your turn
#[allow(clippy::too_many_arguments)]
fn carte(commands: &mut Commands, parent: Entity, look: &Look, c: &Cartes, choix: &Choix, sp: usize, hote: bool, libre: bool) {
    let (e, hue) = (&c.especes[sp], c.hue(sp));
    let who = choix.pris(sp);
    let (mien, bot) = (choix.moi == Some(sp), choix.bots[sp]);
    let prend = libre && (who.is_none() || mien);
    let fond = mix(hue, hex("#140f22"), 0.38).with_alpha(if who.is_some() && !mien { 0.5 } else { 0.75 });
    let mut p = commands.spawn((UiTransform::default(),
        Node { width: Val::Px(142.0), padding: UiRect::new(Val::Px(8.0), Val::Px(8.0), Val::Px(8.0), Val::Px(10.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(1.0),
            border: UiRect::all(Val::Px(if mien { 3.0 } else { 1.0 })), border_radius: BorderRadius::all(Val::Px(22.0)), ..default() },
        BackgroundColor(fond), BorderColor::all(if mien { hex(GOLD) } else { hex("#ffffff1c") }), BoxShadow::new(hex("#00000080"), Val::ZERO, Val::Px(16.0), Val::ZERO, Val::Px(30.0)), ChildOf(parent)));
    if prend { p.insert((B::Carte(sp), Interaction::None, bevy::ui::FocusPolicy::Block, Survol { fond, sur: mix(hue, hex(FOND), 0.5).with_alpha(0.85), monte: !mien })); }
    let p = p.id();
    let chip = |fond: &str, ink: Color| (Node { position_type: PositionType::Absolute, top: Val::Px(8.0), padding: UiRect::axes(Val::Px(9.0), Val::Px(2.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() },
        BackgroundColor(hex(fond)), ink);
    if who.is_some() || bot {
        let (fond, ink, mot) = match who { _ if mien => (GOLD, hex("#3a2410"), "Toi".to_string()), Some(j) => ("#ffffffd0", hex("#1c1626"), if j.id == 1 { "Hôte".into() } else { format!("Joueur {}", j.id) }), None => ("#f6f2ffe0", hex("#1c1626"), "Bot".into()) };
        let (mut n, bg, ink) = chip(fond, ink);
        n.left = Val::Px(8.0);
        commands.spawn((n, bg, BorderColor::all(Color::NONE), GlobalZIndex(1), ChildOf(p))).with_child((Text::new(mot), look.fredoka(12.0, 600), TextColor(ink)));
    }
    if hote && who.is_none() && !choix.en_cours {
        let (fond, sur) = if bot { (hex("#f6f2ffe0"), hex("#f6f2ffe0")) } else { (hex("#140f22a0"), hex("#140f22d8")) };
        let (mut n, _, _) = chip("#000000", Color::WHITE);
        n.right = Val::Px(8.0);
        commands.spawn((B::Bot(sp), Interaction::None, bevy::ui::FocusPolicy::Block, Survol { fond, sur, monte: false }, n, BackgroundColor(fond), BorderColor::all(if bot { Color::WHITE } else { hex("#ffffff2a") }), GlobalZIndex(1), ChildOf(p)))
            .with_child((Text::new(if bot { "− Bot" } else { "+ Bot" }), look.fredoka(12.0, 600), TextColor(if bot { hex("#1c1626") } else { Color::WHITE })));
    }
    commands.spawn((ImageNode::new(look.pied(c, sp)), Node { width: Val::Px(108.0), height: Val::Px(136.0), ..default() }, ChildOf(p)));
    commands.spawn((Text::new(e.nick.clone()), look.shantell(23.0), TextColor::WHITE, TextShadow { offset: Vec2::new(0.0, 2.0), color: hex("#00000099") }, ChildOf(p)));
    if let Some(n) = who.and_then(|j| j.nom.as_ref()) { commands.spawn((Text::new(format!("alias {n}")), look.fredoka(12.0, 600), TextColor(hex(GOLD)), ChildOf(p))); }
    commands.spawn((Text::new(e.name.to_uppercase()), look.fredoka(11.0, 500), TextColor(hex(DIM)), LetterSpacing::Px(1.2), ChildOf(p)));
    commands.spawn((Text::new(format!("{} · {}", e.arme, e.action)), look.fredoka(12.0, 500), TextColor(hex(DIM)), TextLayout::justify(Justify::Center), Node { min_height: Val::Px(31.0), ..default() }, ChildOf(p)));
    let (fond, sur) = (hex("#ffffff18"), hex("#ffffff33")); // .voir-fiche
    commands.spawn((B::Fiche(sp), Interaction::None, bevy::ui::FocusPolicy::Block, Survol { fond, sur, monte: false }, Node { margin: UiRect::top(Val::Px(5.0)), padding: UiRect::axes(Val::Px(14.0), Val::Px(3.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() },
        BackgroundColor(fond), BorderColor::all(hex("#ffffff2a")), ChildOf(p))).with_child((Text::new("Fiche"), look.fredoka(13.0, 500), TextColor::WHITE));
}

// the clicks (the host's rules here, a guest's sent), the room drawn again; « Choisis ton animal ! » pulsing
#[allow(clippy::too_many_arguments)]
pub(super) fn tenir(mut commands: Commands, time: Res<Time>, look: Res<Look>, c: Res<Cartes>, mut choix: ResMut<Choix>, clics: Query<(&Interaction, &B), Changed<Interaction>>,
    ecran: Query<Entity, With<Ecran>>, mut etat: Query<(&mut TextColor, &Etat)>, mut pages: ResMut<Pages>, net: Res<Reseau>, mut saisie: ResMut<Saisie>, mouse: Res<ButtonInput<MouseButton>>,
    mut envoi: MessageWriter<Regle>, mut exclure: MessageWriter<Exclure>, mut aller: MessageWriter<Aller>) {
    if mouse.just_pressed(MouseButton::Left) && saisie.champ.is_some() { saisie.champ = None; } // a click elsewhere leaves the field
    for (i, b) in &clics {
        if *i != Interaction::Pressed { continue; }
        crate::sons::joue("clic", None);
        let r = match *b {
            B::Carte(sp) => Regle::Pick(sp),
            B::Bot(sp) => Regle::Bot(sp),
            B::Niveau(n) => Regle::Niveau(n),
            B::Mode(t) => Regle::Mode(t),
            B::Moins => Regle::Minutes(-5),
            B::Plus => Regle::Minutes(5),
            B::Tous => Regle::Tous,
            B::Aucun => Regle::Aucun,
            B::Jouer => Regle::Go,
            B::Fiche(sp) => { pages.ouverte = Some(Quoi::Fiche(sp)); continue }
            B::Regles => { pages.ouverte = Some(Quoi::Regles); continue }
            B::Champ(ch) => { saisie.champ = Some(ch); continue }
            B::Rejoindre => { aller.write(Aller(Some(saisie.code.clone()))); continue }
            B::Quitter => { aller.write(Aller(None)); continue }
            B::Exclure(id) => { exclure.write(Exclure(id)); continue }
        };
        agir(&mut choix, net.invite, &mut envoi, r);
    }
    if choix.is_changed() || saisie.is_changed() || net.is_changed() || ecran.is_empty() {
        for e in &ecran { commands.entity(e).despawn(); }
        dessiner(&mut commands, &look, &c, &choix, &net, &saisie);
    }
    if let Ok((mut col, e)) = etat.single_mut() && e.0 { col.0 = hex(GOLD).with_alpha(0.85 + 0.15 * (time.elapsed_secs() * std::f32::consts::TAU / 1.2).cos()); }
}

// the keys into the field typed in: the first name kept and told as it changes, a room's code (its 5 letters, Entrée joins)
pub(super) fn taper(mut keys: MessageReader<KeyboardInput>, mut s: ResMut<Saisie>, mut choix: ResMut<Choix>, net: Res<Reseau>, mut envoi: MessageWriter<Regle>, mut aller: MessageWriter<Aller>) {
    let Some(champ) = s.champ else { keys.clear(); return };
    for k in keys.read() {
        if !k.state.is_pressed() { continue; }
        let avant = s.prenom.clone();
        match (&k.logical_key, champ) {
            (Key::Enter, Champ::Code) if s.code.len() == 5 => { aller.write(Aller(Some(s.code.clone()))); s.champ = None; }
            (Key::Enter | Key::Escape | Key::Tab, _) => s.champ = None,
            (Key::Backspace, Champ::Prenom) => { s.prenom.pop(); }
            (Key::Backspace, Champ::Code) => { s.code.pop(); }
            _ => for ch in k.text.as_deref().unwrap_or("").chars() {
                match champ {
                    Champ::Prenom if !ch.is_control() && s.prenom.chars().count() < 16 => s.prenom.push(ch),
                    Champ::Code if s.code.len() < 5 && ch.is_ascii() && LETTRES.contains(&(ch.to_ascii_uppercase() as u8)) => s.code.push(ch.to_ascii_uppercase()),
                    _ => {}
                }
            },
        }
        if s.prenom != avant {
            if let Some(f) = crate::sons::volumes::fichier("prenom") { let _ = f.parent().map(std::fs::create_dir_all); let _ = std::fs::write(f, &s.prenom); }
            agir(&mut choix, net.invite, &mut envoi, Regle::Nom(s.prenom.clone()));
        }
    }
}
