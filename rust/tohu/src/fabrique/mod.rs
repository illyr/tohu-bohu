// The world's generator, the JS's (jeu/carte.js, kit.js, the regions, lisse.js) in Rust: what monde/ then draws and marche/ walks on.
// Built in lots (README, step C), each checked against what the JS built: carte (the grid), formes (three.js's geometries)…
pub mod carte;
pub mod formes;
pub mod textures;
pub mod sol;
pub mod roche;
pub mod maisons;
pub mod kit;
pub mod scene;
pub mod batir;
pub mod maison;
pub mod ville;
pub mod relief;
pub mod vignette;
pub mod marche;
pub mod lisse;
pub mod lots;
pub mod ao;
pub mod props;
pub mod eau;
pub mod campagne;
pub mod desert;
pub mod montagne;
pub mod froid;
pub mod ecrits; pub mod sons; pub mod musique; pub mod regles; pub mod vues; pub mod hud; // the tables the game loads as JSON (outils/exporter-sons, -musique, -regles, -hud.mjs before)
pub mod dangers;
pub mod monstres;
pub mod especes;
pub mod armes2; // the ⭐ R powers' things and the rabid squirrel, assets/armes2.bin (outils/exporter-armes2.mjs before)
pub mod bonus; // the heart's and the boons' tokens and spots, assets/bonus.json (outils/exporter-bonus.mjs before)
pub mod icones; // the HUD's pictures, assets/hud/*.png (outils/exporter-hud.mjs drew them before)
pub mod heros; // the heroes' shaders and numbers, assets/heros/ (outils/exporter-heros.mjs + heros-wgsl.py before)

/// TOHU_FABRIQUE=<folder> (default assets/): the whole world built here, written as monde.bin and marche.json, the files the game loads (outils/exporter-monde.mjs
/// and exporter-marche.mjs made them from the JS before)
pub fn fabriquer(dir: &str) {
    use crate::monde::fichier::{ecrire, Fog, Hemi, Sun};
    let t = std::time::Instant::now();
    let v = vignette::vignette(&carte::Carte::new(), [true; 5], -165.0, -165.0, 165.0, 165.0, vignette::AO);
    dangers::ecrire_dangers(&v, dir);
    monstres::ecrire(dir);
    especes::ecrire_tirs(dir); especes::ecrire_coups(dir);
    heros::ecrire_heros(dir);
    armes2::ecrire_armes2(dir); bonus::ecrire_bonus(dir, &v.marche);
    sons::ecrire_sons(dir); musique::ecrire_musique(dir); vues::ecrire_vues(dir); hud::ecrire_hud(dir); icones::ecrire_icones(dir); regles::ecrire_regles(dir, &v.marche);
    let mut s = v.scene;
    // the centre's light and fog at the start, as the JS's export read them (vignette.js, its weather at the fountain); monde/meteo.rs then sets each region's
    s.sun = Some(Sun { dir: [-0.6748750753139536, 0.5668950632637211, -0.47241255271976756], color: [1.0, 0.8713671191959567, 0.6583748172725346], intensity: 2.9 });
    s.hemi = Some(Hemi { sky: [0.5394794890033748, 0.6724431569510133, 0.8227857543924378], ground: [0.19461783043107173, 0.14412847084818123, 0.09305896283800832], intensity: 1.9 });
    s.fog = Some(Fog { color: [0.6583748172725346, 0.7304607400847158, 0.7912979403281551], near: 60.0, far: 150.0 });
    s.fov = 75.0;
    let built = t.elapsed();
    ecrire(&format!("{dir}/monde.bin"), &s.fichier());
    std::fs::write(format!("{dir}/marche.json"), v.marche.to_string()).unwrap_or_else(|e| panic!("{dir}/marche.json : {e}"));
    println!("monde bâti en {built:?}, écrit dans {dir} en {:?} ({} objets)", t.elapsed() - built, s.objets.len());
}
