// Lot 4a, the game's HUD, as jeu/vignette.js's #hud (its CSS and screen()/card()/board()/note()/announce()): bevy_ui nodes over the eye.
// Bottom left the walker's card (vie.rs), the crosshair and the blow's wedge (visee.rs), top left the ranking (classement.rs), top centre the news,
// top right the maps (cartes.rs) and the kills (fil.rs), top centre the monument's panel and the orb (haut.rs) over the news (fil.rs),
// at the bottom « Retour dans N » (haut.rs), low in the middle the feats', spells' and world's cards (exploits.rs). Thin and light as the JS: 1 px edges, glass panels (no blur: bevy_ui has none), Fredoka and Lilita One.
// Icons, faces, cards and words come from the JS by outils/exporter-hud.mjs (assets/hud/). Hidden in a view (me.fly) and under TOHU_SANS=hud.
// Grows as the JS's echelle(): 1 up to 800 px high, then with the screen, 2.2 at most.
use bevy::{prelude::*, ui_render::prelude::UiMaterialPlugin, window::PrimaryWindow};
use serde::Deserialize;
use std::collections::HashMap;

mod anneau;
mod cartes;
mod exploits;
mod classement;
pub use classement::Score;
mod fil;
mod haut;
mod nouvelles;
mod vie;
mod visee;
pub use exploits::{carte, said3, subi, Carte, Mot, Rieur, Sorte};
pub use fil::{annonce, don, ligne, Ligne};
pub use visee::Visee;

#[derive(Deserialize)]
pub struct Espece { pub name: String, pub nick: String, pub hue: String, pub home: String, pub action: String, #[serde(default)] pub arme: String, pub body: String, pub weapon: String, pub act: String, pub pouvoir: String } // body…pouvoir: its sheet's words (« Nom : ce qu'il fait »)
#[derive(Deserialize)]
pub struct Terre { pub monument: String, pub sol: String, pub dangers: String } // a home's land, on its sheets
// assets/hud/hud.json: the cards, the teams (« de la Grelotte », colour) by home, the deaths' words (morts.js), the fates (FATE), the boons (name, colour, what it does, at once), the regions' names (Grelotte, la Grelotte) and where the big map writes them, the monsters' (le Dragon) by zone
#[derive(Resource, Deserialize)]
pub struct Cartes { pub especes: Vec<Espece>, pub equipes: HashMap<String, (String, String)>, pub morts: Vec<String>, pub fate: HashMap<String, String>, pub bonus: Vec<(String, String, String, bool)>, pub regions: HashMap<String, (String, String)>, pub monstres: HashMap<String, String>, pub spots: std::collections::BTreeMap<String, [f32; 2]>, pub terres: HashMap<String, Terre> }
impl Cartes {
    pub fn hue(&self, sp: usize) -> Color { hex(&self.especes[sp].hue) }
    pub fn equipe(&self, sp: usize) -> &(String, String) { &self.equipes[&self.especes[sp].home] }
}

// the HUD's fonts and pictures (assets/hud/<k>.png: coeur, couronne, how-*, e-*, r-*, tete-*)
#[derive(Resource, Clone)]
pub struct Look { pub fredoka: Handle<Font>, pub lilita: Handle<Font>, pub shantell: Handle<Font>, assets: AssetServer } // shantell: the room's and the recap's titles (BNCE and INFM at 100, wght 500, fixed in the file)
impl Look {
    pub fn img(&self, k: &str) -> Handle<Image> { self.assets.load(format!("hud/{k}.png")) }
    pub fn tete(&self, c: &Cartes, sp: usize) -> Handle<Image> { self.img(&format!("tete-{}", c.especes[sp].name.to_lowercase())) }
    pub fn rire(&self, c: &Cartes, sp: usize) -> Handle<Image> { self.img(&format!("rire-{}", c.especes[sp].name.to_lowercase())) }
    pub fn fredoka(&self, px: f32, w: u16) -> TextFont { TextFont { font: self.fredoka.clone().into(), font_size: bevy::text::FontSize::Px(px), weight: bevy::text::FontWeight(w), ..default() } }
    pub fn lilita(&self, px: f32) -> TextFont { TextFont { font: self.lilita.clone().into(), font_size: bevy::text::FontSize::Px(px), ..default() } }
    pub fn shantell(&self, px: f32) -> TextFont { TextFont { font: self.shantell.clone().into(), font_size: bevy::text::FontSize::Px(px), ..default() } }
    pub fn pied(&self, c: &Cartes, sp: usize) -> Handle<Image> { self.img(&format!("pied-{}", c.especes[sp].name.to_lowercase())) }
}

pub fn hex(s: &str) -> Color { Srgba::hex(s.trim_start_matches('#')).map_or(Color::WHITE, Color::from) }
pub const GOLD: &str = "#FFD84A";
pub fn glass() -> BackgroundColor { BackgroundColor(hex("#1c1626a8")) }
pub fn edge() -> BorderColor { BorderColor::all(hex("#ffffff2e")) }
pub fn ombre() -> BoxShadow { BoxShadow::new(hex("#0000004d"), Val::ZERO, Val::Px(6.0), Val::ZERO, Val::Px(22.0)) }
pub fn mix(a: Color, b: Color, k: f32) -> Color { a.mix(&b, 1.0 - k) } // CSS color-mix(a k, b)

// the HUD's root: everything hangs from it, hidden at once
#[derive(Component)]
pub struct Hud;

pub struct HudPlugin;
impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        if !crate::heros::jeu_actif() || std::env::var("TOHU_SANS").is_ok_and(|s| s.contains("hud")) { return; }
        bevy::asset::embedded_asset!(app, "anneau.wesl");
        let path = format!("{}/hud/hud.json", crate::ASSETS);
        let cartes: Cartes = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e} (outils/exporter-hud.mjs l'écrit)"))).unwrap();
        app.insert_resource(cartes).init_resource::<Visee>().add_plugins(UiMaterialPlugin::<anneau::Anneau>::default())
            .add_systems(Startup, ((racine, (vie::poser, visee::poser, classement::poser, cartes::poser, haut::poser, fil::poser, exploits::poser)).chain(), chauffer))
            .add_systems(Update, (echelle, vie::tenir, visee::tenir, classement::tenir, nouvelles::tenir, fil::tenir, cartes::tenir, haut::tenir, exploits::tenir).chain().after(crate::tirs::Tirs));
    }
}

// the ring's shader built behind the room (macOS builds it the frame it is first drawn: part of 0.15 s frozen at the count's « 1 »): a clear pixel till the count
fn chauffer(mut commands: Commands, mut rings: ResMut<Assets<anneau::Anneau>>) {
    commands.spawn((MaterialNode(rings.add(anneau::Anneau::new(1.0, 0.5, 1.0, Color::NONE))), Node { position_type: PositionType::Absolute, width: Val::Px(1.0), height: Val::Px(1.0), ..default() }, DespawnOnExit(crate::salle::Phase::Salle)));
}

fn racine(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Look { fredoka: assets.load("polices/fredoka.ttf"), lilita: assets.load("polices/lilita-one.ttf"), shantell: assets.load("polices/shantell-sans.ttf"), assets: assets.clone() });
    commands.spawn((Hud, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
}

/// the player's text size (pages/son.rs), times the screen's
#[derive(Resource)]
pub struct Texte(pub f32);

// the zoom (volumes.js echelle: --k = the screen's × the player's), and the whole HUD off in a view
fn echelle(win: Query<&Window, With<PrimaryWindow>>, me: Res<crate::marche::Moi>, phase: Option<Res<State<crate::salle::Phase>>>, texte: Option<Res<Texte>>, mut ui: ResMut<UiScale>, mut hud: Query<&mut Visibility, With<Hud>>) {
    if let Ok(w) = win.single() { let e = (w.height() / 800.0).clamp(1.0, 2.2) * texte.map_or(1.0, |t| t.0); if ui.0 != e { ui.0 = e; } }
    if let Ok(mut v) = hud.single_mut() { v.set_if_neq(if me.fly || phase.is_some_and(|p| matches!(p.get(), crate::salle::Phase::Salle | crate::salle::Phase::Recap)) { Visibility::Hidden } else { Visibility::Inherited }); }
}
