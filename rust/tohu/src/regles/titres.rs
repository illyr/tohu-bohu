// The live titles (jeu/titres.js; user 03/12: « on a son qualificatif amusant qui évolue dans le tableau des scores … il en faut beaucoup pour que chacun ait son
// qualificatif dédié sans redondance »): each player gets what sets it apart the most in this game, one title per player, never twice; redone every 10 s (regles/).
// Mostly objects and compound nouns, so a title fits any animal whatever its gender.
use super::Stat;

type Mesure = fn(&Stat) -> f32;
// what it measures, the least to be named for it, its titles from the most deserved down, what it means for the players
pub(crate) const TRAITS: [(Mesure, f32, &[&str], &str); 19] = [
    (|s| s.kills as f32, 2.0, &["Hachoir sur pattes", "Moissonneuse-batteuse", "Terreur des prés", "Faucheuse en peluche", "Machine à câlins mortels", "Mixeur ambulant"], "le plus d'ennemis abattus"),
    (|s| s.limbs as f32, 3.0, &["Découpe-tout", "Ciseaux à volaille", "Taille-haie", "Éplucheur de pattes", "Tronçonneuse affectueuse", "Kit de bricolage"], "le plus de membres arrachés"),
    (|s| s.heads as f32, 2.0, &["Décapsuleur", "Coupe-têtes", "Guillotine de poche", "Ouvre-boîte", "Taille-crayon"], "le plus de têtes coupées"),
    (|s| s.push as f32, 1.0, &["Pousse-au-crime", "Bulldozer câlin", "Chasse-neige", "Main dans le dos", "Pousse-mémé", "Tremplin vivant"], "le plus d'ennemis poussés dans la lave, le vide ou l'eau"),
    (|s| s.best as f32, 3.0, &["Rouleau compresseur", "Inarrêtable", "Fléau ambulant", "Machine infernale", "Boule de démolition"], "la plus longue série sans mourir"),
    (|s| s.feats as f32, 3.0, &["Bête de scène", "Feu d'artifice", "Tête d'affiche", "Artiste du carnage", "Clou du spectacle"], "le plus d'exploits"),
    (|s| s.take as f32 + s.hold as f32 / 3.0, 1.0, &["Plante-drapeau", "Cadastre ambulant", "Garde-monument", "Pique-drapeau", "Bail emphytéotique"], "le plus de monuments pris ou tenus"),
    (|s| s.essences as f32, 2.0, &["Pique-assiette", "Croque-mort", "Vide-poches", "Ramasse-miettes", "Aspirateur à âmes", "Charognard poli"], "le plus d'essences ramassées"),
    (|s| s.deaths as f32, 3.0, &["Sac de frappe", "Aimant à baffes", "Souffre-douleur", "Punching-ball", "Paillasson officiel", "Cible préférée", "Piñata"], "le plus de morts"),
    (|s| s.wild as f32, 2.0, &["Catastrophe naturelle", "Tête en l'air", "Accident ambulant", "Pas-de-chance", "Chat noir"], "le plus de morts sans l'aide de personne"),
    (|s| s.fate[0] as f32, 2.0, &["Barbecue vivant", "Saucisse grillée", "Fondue savoyarde", "Merguez"], "le plus de morts dans la lave"),
    (|s| s.fate[1] as f32, 2.0, &["Champion de plongeon", "Saut de l'ange", "Parachute oublié", "Pierre qui roule"], "le plus de chutes dans le vide"),
    (|s| s.fate[2] as f32, 2.0, &["Sorbet", "Esquimau", "Bâtonnet glacé", "Surgelé"], "le plus de morts dans l'eau glacée ou sous un glaçon"),
    (|s| s.kind[0] as f32, 2.0, &["Chalumeau", "Fer à souder", "Barbecue portatif"], "le plus d'ennemis brûlés ou fondus"),
    (|s| s.kind[1] as f32, 2.0, &["Congélateur", "Bac à glaçons", "Climatiseur"], "le plus d'ennemis gelés ou brisés"),
    (|s| s.kind[2] as f32, 2.0, &["Pique-brochette", "Écumoire", "Pelote d'épingles"], "le plus d'ennemis transpercés"),
    (|s| s.kind[3] as f32, 2.0, &["Rouleau à pâtisserie", "Presse-purée", "Attendrisseur"], "le plus d'ennemis assommés"),
    (|s| if s.deaths == 0 { s.kills as f32 } else { 0.0 }, 2.0, &["Savonnette", "Courant d'air", "Anguille", "Insaisissable"], "des victimes sans jamais mourir"),
    (|s| s.kills.min(s.deaths) as f32, 3.0, &["Kamikaze", "Tête brûlée", "Casse-cou", "Trompe-la-mort"], "beaucoup de victimes et beaucoup de morts"),
];
pub(crate) const CALME: [&str; 17] = ["Touriste", "Figurant", "Plante verte", "Pique-nique", "Doudou", "Pot de fleurs", "Bisounours", "Carte postale", "Paysage", "Chausson", "Bouillotte", "Coussin péteur", "Nuage rose", "Chaussette perdue", "Croissant au beurre", "Pantoufle", "Biscotte"];
pub const CALME_SENS: &str = "rien qui sorte du lot pour l'instant";

/// a title's meaning (the tooltips, the kill list's line)
pub fn sens(titre: &str) -> &'static str {
    TRAITS.iter().find(|t| t.2.contains(&titre)).map_or(if CALME.contains(&titre) { CALME_SENS } else { "" }, |t| t.3)
}

/// the titles of the ones who play (joue), from their stats; before: the last ones, a player keeps its title's trait against a close rival (no flicker every 10 s)
pub fn titrer(stats: &[Stat; 8], joue: [bool; 8], before: &[&'static str; 8]) -> [&'static str; 8] {
    let ids: Vec<usize> = (0..8).filter(|&k| joue[k]).collect();
    let mut pairs = vec![];
    for &id in &ids {
        for (t, (f, min, titles, _)) in TRAITS.iter().enumerate() {
            let v = f(&stats[id]);
            if v < *min { continue; }
            let others: Vec<f32> = ids.iter().filter(|&&o| o != id).map(|&o| f(&stats[o])).collect();
            let mean = others.iter().sum::<f32>() / others.len().max(1) as f32;
            pairs.push((id, t, v / (mean + 1.0) * (1.0 + 0.15 * v) * if titles.contains(&before[id]) { 1.4 } else { 1.0 })); // standing out first, the sheer count next
        }
    }
    pairs.sort_by(|a, b| b.2.total_cmp(&a.2));
    let (mut out, mut used) = ([""; 8], vec![]);
    let mut prendre = |id: usize, titles: &[&'static str], out: &mut [&'static str; 8]| {
        let keep = before[id];
        if let Some(t) = if titles.contains(&keep) && !used.contains(&keep) { Some(keep) } else { titles.iter().copied().find(|x| !used.contains(x)) } { out[id] = t; used.push(t); }
    };
    for (id, t, _) in pairs { if out[id].is_empty() { prendre(id, TRAITS[t].2, &mut out); } }
    for &id in &ids { if out[id].is_empty() { prendre(id, &CALME, &mut out); } }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn un_titre_chacun() {
        let mut s = [Stat::default(); 8];
        (s[0].kills, s[1].deaths, s[2].fate[0], s[3].kills) = (6, 5, 3, 1);
        let t = titrer(&s, [true; 8], &[""; 8]);
        assert_eq!((t[0], t[1], t[2]), ("Hachoir sur pattes", "Sac de frappe", "Barbecue vivant"));
        assert!(t.iter().all(|x| !x.is_empty()) && (0..8).all(|i| (0..i).all(|j| t[i] != t[j])), "{t:?}"); // all named, never twice
        assert_eq!(sens(t[2]), "le plus de morts dans la lave");
        s[3].kills = 5; // a close rival: the first keeps its title
        assert_eq!(titrer(&s, [true; 8], &t)[0], "Hachoir sur pattes");
    }
}
