// Lot 4d, the room, the start and the recap (jeu/accueil.js show(), #compte, showRecap(); vignette.js lancer, versAccueil, survol): the game's phases.
// Salle: no bot, no body, the eye flying round the god, the room over it (ecran.rs): the walker's species, the bots, their level, how the game ends.
// « Jouer »: the cast born (the species picked and the bots), the rules, the orb and the boons new, the walker at its bed; « 3 2 1 Go ! » (Compte: nobody
// moves); the game (Jeu); a team wins: the slow motion, the feast (Fin, film.rs), the recap (recap.rs), from which « Revanche » or « Retour à la room ».
// Captures and measures (TOHU_CAPTURE) start in the game straight away, all eight in it, as before the room; TOHU_SALLE=1 shows the room there too,
// =jouer picks TOHU_ESPECE (1–8) and plays after 2 s, =recap the same in a 40 s game « au temps » (to see the count and the recap), =fin the same, its team winning 3 s after « Go » (the feast). Before the count, the intro (film.rs).
// Over the network (lot 6a, reseau/): the room is the host's, its state (Choix) played by the host's rules (regle, accueil.js rule) on everyone's clicks and
// sent whole to each guest after each change; « Jouer » (go) starts the count on every machine that picked an animal.
// shortcut: no stats nor map in the room (the rules book and the sheets: pages/)
#![allow(deprecated)] // Interaction, Button: bevy_ui's picking widgets would need the picking feature for a few buttons
use bevy::{prelude::*, window::{CursorGrabMode, CursorOptions, PrimaryWindow}};
use crate::{bots::{Bot, Niveau}, hud::{hex, Cartes, Look, GOLD}, marche::{sol::Sol, Moi}, regles::{Regles, ZONES}};
use serde::{Deserialize, Serialize};

mod bulle;
pub(crate) mod ecran;
mod film;
mod recap;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase { #[default] Salle, Compte, Jeu, Fin, Recap } // Fin: the end's feast (film.rs)

// straight into the game (the captures), else the room first
pub fn direct() -> bool { (std::env::var("TOHU_CAPTURE").is_ok() || crate::equilibre::actif()) && std::env::var("TOHU_SALLE").is_err() }
// the room exists (and the network with it): a game with its HUD
pub fn active() -> bool { crate::heros::jeu_actif() && !std::env::var("TOHU_SANS").is_ok_and(|s| s.contains("hud")) }
// the walk, the bots and the rules run in the game only (always, without the room)
pub fn en_jeu(p: Option<Res<State<Phase>>>) -> bool { p.is_none_or(|p| *p.get() == Phase::Jeu) }

pub const NIVEAUX: [&str; 3] = ["facile", "normal", "difficile"];

// what the room settles (accueil.js state): its players (the host first, id 1) and their animals, the bots, their level, « au temps » or « aux points »
// and its minutes, the game launched (go: how many, en_cours till the host is back in the room); toi: this machine's player, moi: its animal
#[derive(Resource, Clone, Serialize, Deserialize)]
pub struct Choix { pub joueurs: Vec<Joueur>, pub bots: [bool; 8], pub niveau: usize, pub temps: bool, pub lim: u32, pub min: u32, pub go: u32, pub en_cours: bool, pub toi: u32, #[serde(skip)] pub moi: Option<usize> }
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Joueur { pub id: u32, pub pick: Option<usize>, pub nom: Option<String> }
impl Default for Choix { // all bots: alone, a game needs them
    fn default() -> Choix { Choix { joueurs: vec![Joueur { id: 1, pick: None, nom: propre(&prenom_lu()) }], bots: [true; 8], niveau: 1, temps: false, lim: 20, min: 10, go: 0, en_cours: false, toi: 1, moi: None } }
}
/// a click in the room, played by the host (its own, or a guest's sent over)
#[derive(Message, Clone, Serialize, Deserialize, Debug)]
pub enum Regle { Pick(usize), Nom(String), Bot(usize), Tous, Aucun, Niveau(usize), Mode(bool), Minutes(i32), Go, Abandon } // Abandon: a guest gives up the game (reseau/)
impl Choix {
    pub fn cast(&self) -> [bool; 8] { std::array::from_fn(|k| self.bots[k] || self.pris(k).is_some()) }
    pub fn equipes(&self) -> usize { let c = self.cast(); let mut z: Vec<&str> = (0..8).filter(|&k| c[k]).map(|k| ZONES[k]).collect(); z.sort(); z.dedup(); z.len() }
    pub fn pret(&self) -> bool { self.tour().is_none() && self.equipes() >= 2 }
    pub fn pris(&self, sp: usize) -> Option<&Joueur> { self.joueurs.iter().find(|j| j.pick == Some(sp)) }
    pub fn tour(&self) -> Option<&Joueur> { self.joueurs.iter().find(|j| j.pick.is_none()) } // the first arrived who has not picked yet
    fn peut(&self, id: u32) -> bool { self.joueurs.iter().find(|j| j.id == id).is_some_and(|j| j.pick.is_some() || self.tour() == Some(j)) } // in turn, or switching
    pub fn moi(&self) -> Option<&Joueur> { self.joueurs.iter().find(|j| j.id == self.toi) }
    pub fn suivre(&mut self) { self.moi = self.moi().and_then(|j| j.pick); }
    // accueil.js rule: anyone picks in turn (a second click lets it go) and names itself; the rest is the host's (id 1); nothing while a game runs
    pub fn regle(&mut self, id: u32, r: Regle) {
        if self.en_cours { return; }
        let j = self.joueurs.iter().position(|j| j.id == id);
        match r {
            Regle::Pick(sp) if sp < 8 && self.peut(id) && let Some(j) = j => {
                let deja = self.joueurs[j].pick;
                if deja == Some(sp) { self.joueurs[j].pick = None; } else if self.pris(sp).is_none() { self.joueurs[j].pick = Some(sp); self.bots[sp] = false; } // it takes the species over from its bot
            }
            Regle::Nom(n) if let Some(j) = j => self.joueurs[j].nom = propre(&n),
            _ if id != 1 => {}
            Regle::Bot(sp) if sp < 8 && self.pris(sp).is_none() => self.bots[sp] = !self.bots[sp],
            Regle::Tous => self.bots = std::array::from_fn(|k| self.pris(k).is_none()),
            Regle::Aucun => self.bots = [false; 8],
            Regle::Niveau(n) if n < NIVEAUX.len() => self.niveau = n,
            Regle::Mode(t) => self.temps = t,
            Regle::Minutes(d) => { let m = if self.temps { &mut self.min } else { &mut self.lim }; *m = (*m as i32 + d).clamp(5, 60) as u32; }
            Regle::Go if self.pret() => (self.go, self.en_cours) = (self.go + 1, true),
            _ => {}
        }
        self.suivre();
    }
}
// a first name: short, plain text (accueil.js propre)
pub fn propre(n: &str) -> Option<String> { let n: String = n.chars().filter(|c| !c.is_control()).collect::<String>().trim().chars().take(16).collect(); (!n.is_empty()).then_some(n) }
// kept in ~/.config/tohu-bohu/prenom (localStorage disc-prenom)
pub fn prenom_lu() -> String { crate::sons::volumes::fichier("prenom").and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default().trim().to_string() }

// the count (#compte): its clock from « 3 »; the words shown
#[derive(Resource)]
struct Decompte(f32);
#[derive(Component)]
struct Chiffre;

pub struct SallePlugin;
impl Plugin for SallePlugin {
    fn build(&self, app: &mut App) {
        if !active() { return; } // the room is drawn with the HUD's looks
        app.insert_state(if direct() { Phase::Jeu } else { Phase::Salle }).init_resource::<Choix>().init_resource::<ecran::Saisie>().init_resource::<film::Films>().init_resource::<film::Repeint>()
            .add_systems(OnEnter(Phase::Salle), (vider, liberer)) // the screen drawn by ecran::tenir: the first OnEnter runs before Startup has laid the looks
            .add_systems(OnEnter(Phase::Compte), (lancer, film::filmer)) // the count starts at the film's dive
            .add_systems(OnEnter(Phase::Jeu), prendre)
            .add_systems(OnEnter(Phase::Fin), film::feter)
            .add_systems(OnEnter(Phase::Recap), (liberer, recap::poser, film::nettoyer))
            .add_systems(Update, (
                (survol, ecran::taper, ecran::tenir, auto).run_if(in_state(Phase::Salle)),
                partir,
                film::ralentir.run_if(in_state(Phase::Jeu)),
                (film::fete, film::repeindre).run_if(in_state(Phase::Fin)),
                compter,
                film::jouer.run_if(resource_exists::<film::Film>),
                (recap::tenir, recap::defiler).run_if(in_state(Phase::Recap)),
                survols,
            ));
    }
}

// the room's world: nobody in it, the walker bodiless; the host's room open again (accueil.js home: state.go = null)
fn vider(mut commands: Commands, bots: Query<Entity, Or<(With<Bot>, With<crate::pouvoirs::Leurre>, With<crate::heros::Essence>)>>, mut r: ResMut<Regles>, mut choix: ResMut<Choix>) {
    for e in &bots { commands.entity(e).despawn(); }
    crate::heros::incarner(&mut commands, 0);
    r.joue = [false; 8];
    if choix.en_cours { choix.en_cours = false; }
}

/// a click in the room: played here by the host, sent to it by a guest
pub fn agir(choix: &mut Choix, invite: bool, envoi: &mut MessageWriter<Regle>, r: Regle) {
    if invite { envoi.write(r); } else { let toi = choix.toi; choix.regle(toi, r); }
}

// a new go from the host: the count, for whoever picked an animal (arrived during a game: the next one); from the room or the recap (« Revanche »)
fn partir(choix: Res<Choix>, phase: Res<State<Phase>>, mut next: ResMut<NextState<Phase>>, mut joue: Local<u32>) {
    if !choix.en_cours || choix.go == *joue { return; }
    *joue = choix.go;
    if choix.moi.is_some() && matches!(phase.get(), Phase::Salle | Phase::Recap) { next.set(Phase::Compte); }
}

// TOHU_SALLE=jouer (Some(false)) or =recap (Some(true)): the room played by itself, TOHU_ESPECE picked as soon as TOHU_JOUEURS (1) are in, the host
// playing then (a guest picks only: TOHU_ROOM=<code> TOHU_SALLE=jouer)
fn pilote() -> Option<bool> { std::env::var("TOHU_SALLE").ok().and_then(|v| match v.as_str() { "jouer" | "fin" => Some(false), "recap" => Some(true), _ => None }) }
fn auto(time: Res<Time>, mut choix: ResMut<Choix>, reseau: Res<crate::reseau::Reseau>, mut envoi: MessageWriter<Regle>, mut t: Local<f32>) {
    let Some(recap) = pilote() else { return };
    *t += time.delta_secs();
    if *t < 2.0 || choix.joueurs.len() < crate::reglages::lire("TOHU_JOUEURS").unwrap_or(1) { return; }
    *t = 1.5; // again in half a second, the host's answer come
    if choix.moi.is_none() { return agir(&mut choix, reseau.invite, &mut envoi, Regle::Pick(crate::reglages::lire::<usize>("TOHU_ESPECE").unwrap_or(1).clamp(1, 8) - 1)); }
    if reseau.invite || !choix.pret() { return; }
    *t = f32::NEG_INFINITY; // once (Revanche stays by hand)
    choix.temps |= recap;
    agir(&mut choix, false, &mut envoi, Regle::Go);
}

// the mouse given back (the room, the recap)
fn liberer(mut w: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    if let Ok(mut c) = w.single_mut() { (c.grab_mode, c.visible) = (CursorGrabMode::None, true); }
}
// and taken at « Go » (no « clic pour jouer »), when the window has the focus
fn prendre(mut w: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>) {
    if let Ok((win, mut c)) = w.single_mut() && win.focused { (c.grab_mode, c.visible) = (CursorGrabMode::Locked, false); }
}

// vignette.js survol: round the god 62 m off, 34 m up, looking in
fn survol(time: Res<Time>, sol: Res<Sol>, mut me: ResMut<Moi>, mut tour: Local<Option<f32>>) {
    let t = tour.get_or_insert(0.6);
    *t += time.delta_secs().min(0.1) * 0.035;
    let (x, z) = (t.sin() * 62.0, t.cos() * 62.0);
    me.vue(&sol, x, z, x.atan2(z), (-16f32).to_radians(), Some(34.0));
}

// vignette.js lancer: the cast born, the rules new, the walker at its bed
#[allow(clippy::too_many_arguments)]
fn lancer(mut commands: Commands, choix: Res<Choix>, sol: Res<Sol>, mut me: ResMut<Moi>, mut r: ResMut<Regles>, mo: Option<ResMut<crate::monstres::Monstres>>, bo: Option<ResMut<crate::bonus::Bonus>>, ri: Option<ResMut<crate::dangers::zones::Risques>>,
    olds: Query<Entity, Or<(With<Bot>, With<crate::pouvoirs::Leurre>, With<crate::heros::Essence>)>>) {
    for e in &olds { commands.entity(e).despawn(); }
    let cast = choix.cast();
    crate::bots::naitre(&mut commands, &sol, cast);
    commands.insert_resource(Niveau::de(NIVEAUX[choix.niveau]));
    let duree = if pilote() == Some(true) { 40.0 } else { 60.0 * if choix.temps { choix.min } else { choix.lim } as f32 };
    r.nouvelle(cast, duree, choix.temps);
    if let Some(mut m) = mo { m.nouvelle(); }
    if let Some(mut b) = bo { b.nouvelle(); }
    if let Some(mut z) = ri { z.nouvelle(); }
    let sp = choix.moi.unwrap_or(0);
    let (x, z) = r.lit(sp, 0.5).map_or((0.0, 0.0), |(x, z, _)| (x, z));
    me.vue(&sol, x, z, x.atan2(z), 0.0, None);
    crate::heros::incarner(&mut commands, 0); // bodiless through the film (Revanche), embodied at its dive
}

// « 3 2 1 Go ! » one a second (accueil.js compte, #compte b): popping in, the last gold; the game from « Go »

fn compter(mut commands: Commands, time: Res<Time>, look: Res<Look>, d: Option<ResMut<Decompte>>, phase: Res<State<Phase>>, mut next: ResMut<NextState<Phase>>,
    mut mots: Query<(Entity, &mut UiTransform), With<Chiffre>>) {
    let Some(mut d) = d else { return };
    let t0 = d.0;
    d.0 += time.delta_secs().min(0.1);
    let (k0, k) = (t0.floor() as i32, d.0.floor() as i32);
    if t0 == 0.0 || k != k0 { // a new word
        for (e, _) in &mots { commands.entity(e).despawn(); }
        if k <= 3 {
            crate::sons::joue(if k < 3 { "tic" } else { "go" }, None);
            let (mot, px, col) = if k < 3 { ((3 - k).to_string(), 220.0, Color::WHITE) } else { ("Go !".into(), 170.0, hex(GOLD)) };
            let root = commands.spawn((Chiffre, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                UiTransform::default(), GlobalZIndex(55))).id();
            gros(&mut commands, root, look.lilita(px), &mot, col, 4.0);
        }
        if k == 3 && *phase.get() == Phase::Compte { next.set(Phase::Jeu); }
    }
    let u = d.0 - k as f32;
    for (_, mut tr) in &mut mots { tr.scale = Vec2::splat(if u < 0.25 { 1.6 - 0.6 * (u / 0.25).powf(0.5) } else { 1.0 }); }
    if d.0 > 3.8 { for (e, _) in &mots { commands.entity(e).despawn(); } commands.remove_resource::<Decompte>(); }
}

// big words outlined (bevy_text has no stroke: 8 dark copies round them, as fil.rs's news) and their shadow
pub(crate) fn gros(commands: &mut Commands, parent: Entity, font: TextFont, mot: &str, col: Color, w: f32) {
    let boite = commands.spawn((Node::default(), ChildOf(parent))).id();
    for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-0.7, -0.7), (0.7, -0.7), (-0.7, 0.7), (0.7, 0.7)] {
        commands.spawn((Text::new(mot), font.clone(), TextColor(hex("#2a1a30")), Node { position_type: PositionType::Absolute, left: Val::Px(x * w), top: Val::Px(y * w), ..default() }, ChildOf(boite)));
    }
    commands.spawn((Text::new(mot), font, TextColor(col), TextShadow { offset: Vec2::new(0.0, 10.0), color: hex("#00000066") }, ChildOf(boite)));
}

// a button's look: its colour, lighter under the mouse; a card rises (accueil.js :hover)
#[derive(Component)]
pub(crate) struct Survol { pub fond: Color, pub sur: Color, pub monte: bool }
fn survols(mut q: Query<(&Interaction, &Survol, &mut BackgroundColor, Option<&mut UiTransform>), Changed<Interaction>>) {
    for (i, s, mut bg, tr) in &mut q {
        let on = *i != Interaction::None;
        bg.0 = if on { s.sur } else { s.fond };
        if s.monte && let Some(mut tr) = tr { tr.translation = Val2::px(0.0, if on { -5.0 } else { 0.0 }); }
    }
}

// the teams' words: « de la Grelotte » for a zone, its colour
pub(crate) fn equipe(c: &Cartes, zone: &str) -> (String, Color) {
    let sp = (0..8).find(|&k| ZONES[k] == zone).unwrap_or(0);
    let (n, h) = c.equipe(sp);
    (n.clone(), hex(h))
}

#[cfg(test)]
mod tests {
    use super::*;

    // accueil.js rule: in turn, one animal each (its bot gives way), the rest the host's, « Jouer » once all picked and two teams, nothing during the game
    #[test]
    fn regles_de_la_room() {
        let mut c = Choix { joueurs: vec![Joueur { id: 1, pick: None, nom: None }, Joueur { id: 2, pick: None, nom: None }], bots: [false; 8], ..Choix::default() };
        c.regle(2, Regle::Pick(3));
        assert_eq!(c.joueurs[1].pick, None, "not its turn");
        c.bots[0] = true;
        c.regle(1, Regle::Pick(0));
        assert_eq!((c.joueurs[0].pick, c.bots[0], c.moi), (Some(0), false, Some(0)));
        c.regle(2, Regle::Pick(0));
        c.regle(2, Regle::Bot(5));
        assert_eq!((c.joueurs[1].pick, c.bots[5]), (None, false), "taken, and bots are the host's");
        c.regle(2, Regle::Pick(1));
        c.regle(1, Regle::Go);
        assert!(!c.en_cours, "one team");
        c.regle(2, Regle::Nom(" Zoé\u{7}  ".into()));
        assert_eq!(c.joueurs[1].nom.as_deref(), Some("Zoé"));
        c.regle(2, Regle::Pick(2));
        c.regle(2, Regle::Go);
        assert!(!c.en_cours, "a guest's go");
        c.regle(1, Regle::Go);
        assert!(c.en_cours && c.go == 1);
        c.regle(2, Regle::Pick(5));
        assert_eq!(c.joueurs[1].pick, Some(2), "frozen while playing");
        assert_eq!(c.cast(), [true, false, true, false, false, false, false, false]);
    }
}
