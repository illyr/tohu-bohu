// The HUD's tables (hud/ loads them), written as assets/hud/hud.json (outils/exporter-hud.mjs read them from the JS game before): the cards (especes.js: nick, hue,
// home, the action's name, the room's weapon line, the sheets' texts), the teams' names and colours (vignette.js TEAM), the deaths' and fates' words (morts.js MORTS,
// vignette.js FATE), the boons' names and colours (bonus.js BOONS), the regions' names (carte.js NOMS, bare and « le ») and where they are written on the big map
// (carte.js SPOT), the monsters' names, the lands (fiche.js LAND). The icons (assets/hud/*.png) are not made here.
use super::carte::SPOT;
use super::ecrits::{ecrire, js};
use serde_json::{json, Map, Value};

// carte.js NOMS, ART, nom(): a region's name, f "le" (la Grelotte), "du" (de la Grelotte), "au" (à la Grelotte), none (Grelotte)
pub const NOMS: [(&str, &str, &str); 5] = [("froid", "Grelotte", "la"), ("desert", "Sablazar", "le"), ("montagne", "Rocabrupt", "le"), ("campagne", "Verdouille", "la"), ("centre", "Tohubourg", "")]; // "": a town's name, no article
const ART: [(&str, [&str; 3]); 4] = [("la", ["la ", "de la ", "à la "]), ("le", ["le ", "du ", "au "]), ("les", ["les ", "des ", "aux "]), ("", ["", "de ", "à "])];
pub fn nom(zone: &str, f: Option<&str>) -> String {
    let &(_, n, a) = NOMS.iter().find(|x| x.0 == zone).unwrap_or_else(|| panic!("pas de région {zone}"));
    match f { None => n.into(), Some(f) => format!("{}{n}", ART.iter().find(|x| x.0 == a).unwrap().1[["le", "du", "au"].iter().position(|x| *x == f).unwrap()]) }
}
// the teams are the homes (user 2026-11-30): home, its zone, its colour on the board
pub const EQUIPES: [(&str, &str, &str); 4] = [("Froid", "froid", "#8fd0ff"), ("Désert", "desert", "#f0b050"), ("Montagne", "montagne", "#c0a080"), ("Campagne", "campagne", "#7ad060")];
pub const MORTS: [&str; 14] = ["", "criblé", "pelote d'épingles", "trou béant", "statue de glace", "coupé en deux", "tranché", "carbonisé", "fondu", "aplati", "décapité", "explosé", "électrocuté", "volatilisé"];
// a push to death (vignette.js PUSHED), and with nobody's blow in the last 6 s, the place that killed alone
pub const FATE: [(&str, &str); 4] = [("lava", "dans la lave"), ("fall", "dans le vide"), ("water", "dans l'eau glacée"), ("icicle", "sous un glaçon")];
// bonus.js BOONS: nick, css, say, now (taken at once)
pub const BONUS: [(&str, &str, &str, bool); 8] = [
    ("Crocs", "#ff5a4a", "dégâts ×1,35", false), ("Carapace", "#4ab0ff", "dégâts reçus ×0,65", false), ("Plume", "#7ee07a", "plus vite, sauts plus hauts", false),
    ("Rafale", "#ffd84a", "tirs ×1,8", false), ("Greffe", "#ff8fc8", "membres repoussés, +20 de vie", true), ("Camouflage", "#b07cff", "les autres ne te voient qu'à 8 m", false),
    ("Points ×2", "#ff9a2a", "chaque point compte double", false), ("Piège", "#a8b4c4", "tu sèmes des pièges à mâchoires", false),
];
// shortcut: the monsters' names duplicated from monstres.js (fabrique/monstres.rs's Bete.name), read them there once building them is cheap enough to run here
pub const MONSTRES: [(&str, &str); 4] = [("froid", "le Géant de glace"), ("campagne", "la Tortue de terre"), ("desert", "le Dragon"), ("montagne", "le Grand Aigle")];
// the lands on the sheets (fiche.js LAND, written by hand in hud.json since 09/12): home, monument, ground, dangers
pub const TERRES: [(&str, &str, &str, &str); 4] = [
    ("Froid", "Le Géant de neige", "La banquise glisse (on file plus vite, on tourne mal), la poudreuse du plateau ralentit", "Les trous dans la glace et l'eau glacée, les glaçons qui tombent, l'avalanche"),
    ("Désert", "La Tour", "Les dunes molles ralentissent ; les mesas ne se gagnent que par leur tremplin", "La lave, et sa crue qui monte d'un coup"),
    ("Montagne", "Le Pic", "Des corniches en étages, reliées par des tremplins", "Le vide au bord des corniches, l'éboulement"),
    ("Campagne", "Le Grand Arbre", "Prés et chemins ; on patauge (plus lent) dans les canaux et le gué", "Le torrent, la crue du fleuve, les ponts de corde qu'un tir peut couper"),
];

pub fn hud() -> Value {
    let avant = |s: &'static str| s.split(" :").next().unwrap();
    let arme = |s: &'static str| { let s = avant(s); match (s.find(" ("), s.rfind(')')) { (Some(a), Some(b)) if b > a => format!("{}{}", &s[..a], &s[b + 1..]), _ => s.into() } }; // the JS's .replace(/ \(.*\)/, '')
    json!({
        "especes": super::especes::especes().iter().map(|e| &e.card).map(|c| json!({ "name": c.name, "nick": c.nick, "hue": c.hue, "home": c.home, "action": avant(c.action), "arme": arme(c.weapon), "body": c.body, "weapon": c.weapon, "act": c.action, "pouvoir": c.pouvoir })).collect::<Vec<_>>(),
        "equipes": EQUIPES.iter().map(|&(h, z, col)| (h.to_string(), json!([nom(z, Some("du")), col]))).collect::<Map<_, _>>(),
        "morts": MORTS,
        "fate": FATE.iter().map(|&(k, v)| (k.to_string(), json!(v))).collect::<Map<_, _>>(),
        "bonus": BONUS.iter().map(|&(n, c, s, now)| json!([n, c, s, now])).collect::<Vec<_>>(),
        "regions": NOMS.iter().map(|&(z, _, _)| (z.to_string(), json!([nom(z, None), nom(z, Some("le"))]))).collect::<Map<_, _>>(),
        "monstres": MONSTRES.iter().map(|&(z, n)| (z.to_string(), json!(n))).collect::<Map<_, _>>(),
        "spots": SPOT.iter().map(|&(z, (x, y))| (z.to_string(), json!([js(x), js(y)]))).collect::<Map<_, _>>(),
        "terres": TERRES.iter().map(|&(h, m, s, d)| (h.to_string(), json!({ "monument": m, "sol": s, "dangers": d }))).collect::<Map<_, _>>(),
    })
}

/// writes <dir>/hud/hud.json, beside the icons
pub fn ecrire_hud(dir: &str) { std::fs::create_dir_all(format!("{dir}/hud")).unwrap(); ecrire(&format!("{dir}/hud/hud.json"), &hud(), true); }

#[cfg(test)]
mod tests {
    #[test]
    fn hud_comme_le_js() {
        let d = super::super::ecrits::ecarts(&super::hud(), &super::super::ecrits::temoin("hud-js.json"));
        assert!(d.is_empty(), "{} écarts : {:?}", d.len(), d);
    }
}
