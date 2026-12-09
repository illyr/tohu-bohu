// The game's sound table (jeu/sons.js: BRUITS, BOUCLES, NIV, EV, BUS, AMB, DIEU) as Rust data, written as assets/sons.json, which sons/ loads
// (outils/exporter-sons.mjs wrote it from the JS before). EV's layers with sons.js couche's defaults written out: [file key, volume, pitch 1, ± random pitch 0.06].
use super::ecrits::{ecrire, js};
use serde_json::{json, Map, Value};

// clé → nombre de variantes (sons/bruits/<clé>-<i>.mp3)
pub const BRUITS: &[(&str, usize)] = &[("abeille", 2), ("annonce", 2), ("arbreacloches", 2), ("atterrit", 3), ("avalanche", 1), ("boing", 3), ("bois", 2), ("boomerang", 2), ("bouclier", 1), ("boulefeu", 2), ("bulles", 2), ("caillou_impact", 3), ("carillon", 2), ("carton", 2), ("claque", 2), ("dieu_baille", 2), ("dieu_eternue", 2), ("dieu_rit", 2), ("dieu_rote", 2), ("chair", 3), ("chat", 3), ("charabia", 21), ("chute_corps", 3), ("clic", 2), ("cliquet", 1), ("cloche_pied", 3), ("cor_guerre", 1), ("coup", 4), ("crachat", 3), ("craque_bois", 2), ("cri_aigle", 1), ("cri_bouquetin", 2), ("cri_chouette", 2), ("cri_fennec", 1), ("cri_grenouille", 1), ("cri_lapin", 2), ("cri_manchot", 2), ("cri_morse", 2), ("cri_varan", 2), ("crue", 1), ("cuilleres", 1), ("defaite", 2), ("ding", 2), ("eboulement", 1), ("ecureuil", 2), ("electrique", 3), ("envol", 2), ("essence", 1), ("etoiles", 2), ("explosion", 3), ("fanfare", 1), ("flechette", 3), ("flexatone", 2), ("flexlong", 1), ("gel", 2), ("glace_casse", 3), ("glace_tir", 1), ("glisse", 2), ("go", 2), ("gonfle", 1), ("gongfrotte", 1), ("gresille", 1), ("harpon", 1), ("hypnose", 2), ("lance_pierre", 1), ("lave", 1), ("metal", 4), ("pas_bois", 4), ("pas_eau", 4), ("pas_geant", 2), ("pas_herbe", 4), ("pas_neige", 4), ("pas_pave", 4), ("pas_roche", 4), ("pas_sable", 4), ("pie", 1), ("piege", 1), ("pigeon", 2), ("plante", 3), ("plouf", 2), ("poele", 1), ("poisson", 2), ("pop", 2), ("pouf", 3), ("powerup", 3), ("raclement", 2), ("ramasse", 1), ("rat", 2), ("roar_dragon", 2), ("roar_geant", 2), ("roar_tortue", 1), ("rougegorge", 2), ("saut", 1), ("sifflet_chute", 1), ("sirene", 1), ("slapstick", 2), ("soin", 2), ("souffle", 4), ("splat", 4), ("squelch", 3), ("swish", 3), ("taupe", 1), ("tic", 2), ("tremplin", 1), ("vautour", 1), ("verre", 4), ("vibraslap", 2), ("victoire", 1), ("zap", 3), ("zoom", 1)];
pub const BOUCLES: &[&str] = &["brise", "ronfle", "ruisseau", "vent_desert", "vent_froid", "vent_montagne"]; // les ambiances, chargées en entrant dans leur région (sons/bruits/<clé>.mp3)

// le gain (dB) qui met chaque clé au même niveau perçu (−18 dB momentané, 400 ms), +8 dB au plus : un harpon sec et un cri tenu sonnent pareil à volume égal (généré)
pub const NIV: &[(&str, f64)] = &[("abeille", -0.9), ("annonce", 4.2), ("arbreacloches", -2.3), ("atterrit", 3.2), ("avalanche", -1.3), ("boing", 0.9), ("bois", 5.5), ("boomerang", -0.2), ("bouclier", -1.6), ("boulefeu", -1.5), ("bulles", -3.7), ("caillou_impact", 8.0), ("carillon", -3.5), ("carton", 1.5), ("claque", 4.0), ("dieu_baille", 0.0), ("dieu_eternue", 0.0), ("dieu_rit", 0.0), ("dieu_rote", 0.5), ("chair", 4.2), ("chat", -1.6), ("charabia", 0.0), ("chute_corps", 1.5), ("clic", 2.4), ("cliquet", 0.3), ("cloche_pied", -0.8), ("cor_guerre", -4.5), ("coup", 4.3), ("crachat", 4.6), ("craque_bois", 3.9), ("cri_aigle", -2.7), ("cri_bouquetin", 1.9), ("cri_chouette", -2.9), ("cri_fennec", -3.0), ("cri_grenouille", -1.6), ("cri_lapin", -1.7), ("cri_manchot", -1.1), ("cri_morse", -0.8), ("cri_varan", 2.0), ("crue", 1.4), ("cuilleres", 8.0), ("defaite", -2.0), ("ding", 1.8), ("eboulement", -1.7), ("ecureuil", 0.6), ("electrique", 2.9), ("envol", 6.5), ("essence", -1.7), ("etoiles", 0.6), ("explosion", 1.6), ("fanfare", -2.8), ("flechette", 4.3), ("flexatone", 0.1), ("flexlong", -0.6), ("gel", -2.4), ("glace_casse", 7.0), ("glace_tir", 4.9), ("glisse", -0.3), ("go", -1.3), ("gonfle", -2.1), ("gongfrotte", -2.7), ("gresille", -3.2), ("harpon", 7.0), ("hypnose", -0.6), ("lance_pierre", 8.0), ("lave", -0.3), ("metal", 0.7), ("pas_bois", 2.2), ("pas_eau", 8.0), ("pas_geant", -1.7), ("pas_herbe", 7.4), ("pas_neige", 2.3), ("pas_pave", 5.6), ("pas_roche", 3.4), ("pas_sable", 7.8), ("pie", -1.2), ("piege", 2.0), ("pigeon", -1.6), ("plante", 3.4), ("plouf", -0.9), ("poele", 2.2), ("poisson", 8.0), ("pop", 2.5), ("pouf", 0.9), ("powerup", -1.0), ("raclement", -0.2), ("ramasse", -3.5), ("rat", 0.7), ("roar_dragon", -1.7), ("roar_geant", -2.7), ("roar_tortue", -2.6), ("rougegorge", 0.2), ("saut", 2.0), ("sifflet_chute", -2.8), ("sirene", -6.0), ("slapstick", 8.0), ("soin", -2.2), ("souffle", 2.2), ("splat", 4.1), ("squelch", 5.1), ("swish", 2.7), ("taupe", 3.5), ("tic", 4.8), ("tremplin", 0.0), ("vautour", -0.6), ("verre", 8.0), ("vibraslap", 1.3), ("victoire", -2.8), ("zap", 3.7), ("zoom", 8.0)];

// [clé, volume, hauteur, aléa de hauteur] ; hauteur 1 par défaut, aléa ±6 %
pub const EV: &[(&str, &[(&str, f64, f64, f64)])] = &[
    // les tirs, par espèce
    ("tir.Morse", &[("harpon", 0.9, 1.0, 0.06), ("souffle", 0.5, 0.8, 0.06)]),
    ("tir.Manchot", &[("glace_tir", 0.8, 1.3, 0.12)]),
    ("tir.Fennec", &[("boomerang", 0.85, 1.0, 0.06), ("swish", 0.3, 0.9, 0.06)]),
    ("tir.Varan", &[("boulefeu", 0.85, 1.0, 0.06)]),
    ("tir.Bouquetin", &[("lance_pierre", 0.85, 1.0, 0.06), ("souffle", 0.35, 0.7, 0.06)]),
    ("tir.Chouette", &[("swish", 0.8, 1.2, 0.1)]),
    ("tir.Grenouille", &[("crachat", 0.85, 1.0, 0.06)]),
    ("tir.Lapin", &[("flechette", 0.75, 1.2, 0.1)]),
    ("tir", &[("souffle", 0.7, 1.0, 0.06)]),
    ("zoom", &[("zoom", 0.5, 1.0, 0.06)]),
    // les impacts : dans un corps (par genre), au sol, la tête (un bonk de dessin animé), un membre perdu
    ("touche.pierce", &[("plante", 0.6, 1.0, 0.06), ("chair", 0.4, 1.0, 0.06)]),
    ("touche.cut", &[("chair", 0.7, 1.0, 0.06), ("swish", 0.25, 1.4, 0.06)]),
    ("touche.melt", &[("gresille", 0.5, 1.2, 0.06), ("splat", 0.4, 1.0, 0.06)]),
    ("touche.freeze", &[("glace_casse", 0.7, 1.0, 0.06)]),
    ("touche.blunt", &[("coup", 0.8, 1.0, 0.06), ("caillou_impact", 0.4, 1.0, 0.06)]),
    ("tete", &[("poele", 0.45, 1.1, 0.06), ("metal", 0.2, 1.3, 0.06)]),
    ("sol.pierce", &[("plante", 0.45, 1.1, 0.06)]),
    ("sol.cut", &[("plante", 0.4, 0.9, 0.06)]),
    ("sol.freeze", &[("glace_casse", 0.5, 1.2, 0.06)]),
    ("sol.melt", &[("splat", 0.7, 1.0, 0.06), ("gresille", 0.4, 1.0, 0.06)]),
    ("sol.blunt", &[("caillou_impact", 0.7, 1.0, 0.06), ("explosion", 0.35, 1.3, 0.06)]),
    ("zap", &[("electrique", 0.45, 1.0, 0.06), ("zap", 0.3, 1.0, 0.06)]),
    ("membre", &[("squelch", 0.8, 1.0, 0.06), ("slapstick", 0.4, 1.2, 0.06)]),
    // les morts : le cri de l'espèce (en dessin animé : plus haut), puis le genre de la mort et la chute
    ("cri.Morse", &[("cri_morse", 0.85, 1.0, 0.06)]),
    ("cri.Manchot", &[("cri_manchot", 0.85, 1.0, 0.06)]),
    ("cri.Fennec", &[("cri_fennec", 0.85, 1.2, 0.06)]),
    ("cri.Varan", &[("cri_varan", 0.85, 1.0, 0.06)]),
    ("cri.Bouquetin", &[("cri_bouquetin", 0.85, 1.0, 0.06)]),
    ("cri.Chouette", &[("cri_chouette", 0.85, 1.0, 0.06)]),
    ("cri.Grenouille", &[("cri_grenouille", 0.85, 1.0, 0.06)]),
    ("cri.Lapin", &[("cri_lapin", 0.85, 1.2, 0.06)]),
    ("mort.shot", &[("chute_corps", 0.6, 1.0, 0.06)]),
    ("mort.cut", &[("squelch", 0.7, 1.0, 0.06), ("chute_corps", 0.5, 1.0, 0.06)]),
    ("mort.melt", &[("gresille", 0.7, 1.0, 0.06), ("bulles", 0.4, 1.0, 0.06)]),
    ("mort.freeze", &[("gel", 0.6, 1.0, 0.06), ("verre", 0.3, 1.0, 0.06)]),
    ("mort.shatter", &[("verre", 0.8, 1.0, 0.06), ("glace_casse", 0.6, 0.8, 0.06)]),
    ("mort.blunt", &[("coup", 0.8, 0.8, 0.06), ("slapstick", 0.6, 1.0, 0.06), ("chute_corps", 0.5, 1.0, 0.06)]),
    ("mort.lava", &[("gresille", 0.9, 0.8, 0.06), ("bulles", 0.5, 1.0, 0.06)]),
    ("mort.fall", &[("sifflet_chute", 0.7, 1.0, 0.06)]),
    ("mort.water", &[("plouf", 0.8, 1.0, 0.06)]),
    ("mort.icicle", &[("glace_casse", 0.7, 1.0, 0.06), ("chute_corps", 0.5, 1.0, 0.06)]),
    ("mort.self", &[("pouf", 0.6, 1.0, 0.06), ("chute_corps", 0.5, 1.0, 0.06)]),
    ("mort.11", &[("explosion", 0.9, 0.9, 0.06)]), // explosé
    ("mort.12", &[("electrique", 0.8, 0.8, 0.06), ("zap", 0.5, 1.0, 0.06)]), // électrocuté
    // ce qu'on ramasse
    ("essence.nait", &[("essence", 0.5, 1.0, 0.06)]),
    ("essence", &[("ramasse", 0.7, 1.0, 0.06), ("carillon", 0.4, 1.2, 0.06)]),
    ("bonus", &[("powerup", 0.7, 1.0, 0.06)]),
    ("bonus.revient", &[("arbreacloches", 0.3, 1.2, 0.06)]),
    ("coeur", &[("soin", 0.7, 1.0, 0.06)]),
    ("piege", &[("piege", 0.9, 1.0, 0.06), ("slapstick", 0.4, 1.0, 0.06)]),
    // se déplacer
    ("tremplin", &[("tremplin", 0.7, 1.0, 0.06), ("boing", 0.7, 1.0, 0.06)]),
    ("saut", &[("saut", 0.5, 1.0, 0.06)]),
    ("atterrit", &[("atterrit", 0.6, 1.0, 0.06)]),
    ("pas.neige", &[("pas_neige", 0.13, 1.0, 0.06)]),
    ("pas.sable", &[("pas_sable", 0.13, 0.85, 0.06)]), // a little lower: the small ones play their steps higher, and sand went shrill (user 04/12, the fennec)
    ("pas.roche", &[("pas_roche", 0.13, 1.0, 0.06)]),
    ("pas.herbe", &[("pas_herbe", 0.13, 1.0, 0.06)]),
    ("pas.pave", &[("pas_pave", 0.13, 1.0, 0.06)]),
    ("pas.bois", &[("pas_bois", 0.13, 1.0, 0.06)]),
    ("pas.cloche", &[("cloche_pied", 0.26, 1.0, 0.01)]), // on one leg, each hop lands on a hollow log drum bong + a little spring, a note up every other hop (user 05/12: « bong bong », fun)
    ("pas.eau", &[("pas_eau", 0.13, 1.0, 0.06)]),
    ("pas.glace", &[("glisse", 0.11, 1.3, 0.06)]), // les pas : −20 % puis −5 dB et adoucis (user 04/12, « on n'entend que ça »)
    ("plouf", &[("plouf", 0.5, 1.3, 0.06)]),
    ("etoiles", &[("etoiles", 0.5, 1.0, 0.06)]),
    // les actions E, le bouclier M
    ("sort.danse", &[("flexlong", 0.6, 1.0, 0.06), ("carillon", 0.3, 1.0, 0.06)]),
    ("sort.glacon", &[("gel", 0.7, 1.0, 0.06), ("verre", 0.4, 1.4, 0.06)]),
    ("sort.mirage", &[("pouf", 0.7, 1.0, 0.06), ("arbreacloches", 0.5, 1.0, 0.06)]),
    ("sort.piment", &[("boulefeu", 0.6, 1.3, 0.06), ("sirene", 0.4, 1.0, 0.06)]),
    ("sort.boule", &[("boing", 0.8, 0.8, 0.06), ("slapstick", 0.4, 1.0, 0.06)]),
    ("sort.hypnose", &[("hypnose", 0.6, 1.0, 0.06), ("vibraslap", 0.3, 1.0, 0.06)]),
    ("sort.gonfle", &[("gonfle", 0.7, 1.0, 0.06)]),
    // les armes secondaires (R, essai 05/12)
    ("arme2.poupee", &[("gongfrotte", 0.5, 1.5, 0.06), ("cliquet", 0.3, 0.8, 0.06)]),
    ("arme2.epingle", &[("flechette", 0.5, 1.6, 0.06), ("chair", 0.35, 1.3, 0.06)]),
    ("arme2.ecureuil", &[("swish", 0.6, 0.9, 0.06), ("ecureuil", 0.6, 1.2, 0.06)]),
    ("arme2.morsure", &[("chair", 0.45, 1.4, 0.06), ("ecureuil", 0.25, 1.5, 0.06)]),
    ("arme2.dentier", &[("cliquet", 0.6, 1.4, 0.06), ("cuilleres", 0.45, 1.2, 0.06)]),
    ("arme2.claque", &[("cuilleres", 0.45, 1.6, 0.06), ("chair", 0.4, 1.2, 0.06)]),
    ("arme2.poussins", &[("cri_manchot", 0.5, 1.8, 0.06), ("glisse", 0.3, 1.4, 0.06)]),
    ("arme2.calin", &[("gel", 0.5, 1.4, 0.06), ("cri_manchot", 0.35, 2.0, 0.06)]),
    ("arme2.cactus", &[("boing", 0.5, 0.9, 0.06), ("plante", 0.5, 1.0, 0.06)]),
    ("arme2.serre", &[("flechette", 0.45, 1.2, 0.06), ("squelch", 0.35, 1.3, 0.06)]),
    ("arme2.broche", &[("metal", 0.6, 0.8, 0.06), ("boulefeu", 0.5, 0.8, 0.06)]),
    ("arme2.grille", &[("gresille", 0.55, 1.1, 0.06), ("poele", 0.25, 1.2, 0.06)]),
    ("arme2.cor", &[("cor_guerre", 1.0, 1.0, 0.02)]), // un cor de guerre grave, deux appels (user 05/12 : « plus distinct », l'appel au combat)
    ("arme2.fromage", &[("coup", 0.5, 0.8, 0.06), ("boing", 0.35, 0.7, 0.06)]),
    ("arme2.plume", &[("swish", 0.6, 1.3, 0.06), ("envol", 0.4, 1.4, 0.06)]),
    ("arme2.trait", &[("swish", 0.4, 2.2, 0.06), ("ding", 0.3, 1.2, 0.06)]), // a flick of the quill and a little « ding », the work done (user 05/12: the scrape was unpleasant)
    ("sort.chapeau", &[("pouf", 0.7, 1.2, 0.06), ("bois", 0.4, 1.0, 0.06)]),
    ("degonfle", &[("pop", 0.8, 1.0, 0.06)]),
    ("glacon.casse", &[("glace_casse", 0.8, 1.0, 0.06)]),
    ("bouclier", &[("bouclier", 0.6, 1.0, 0.06)]),
    ("bouclier.fin", &[("pop", 0.4, 0.8, 0.06)]),
    // la partie
    ("capture", &[("fanfare", 0.6, 1.0, 0.06)]),
    ("capture.perdue", &[("annonce", 0.6, 0.8, 0.06)]),
    ("orbe", &[("carillon", 0.6, 1.0, 0.06), ("arbreacloches", 0.4, 1.0, 0.06)]),
    ("orbe.prise", &[("powerup", 0.7, 0.8, 0.06), ("gongfrotte", 0.5, 1.0, 0.06)]),
    ("monstre.froid", &[("roar_geant", 0.9, 1.0, 0.06)]),
    ("monstre.campagne", &[("roar_tortue", 0.9, 1.0, 0.06)]),
    ("monstre.desert", &[("roar_dragon", 0.9, 1.0, 0.06)]),
    ("monstre.montagne", &[("cri_aigle", 0.9, 0.7, 0.06)]),
    ("monstre.coup", &[("explosion", 0.8, 0.7, 0.06), ("pas_geant", 0.6, 1.0, 0.06)]),
    ("danger", &[("annonce", 0.7, 0.7, 0.06)]),
    // le dieu Tohu-Bohu (monstres.js dieu) : grave, c'est un gros hippopotame
    ("dieu.baille", &[("dieu_baille", 0.9, 0.7, 0.04)]),
    ("dieu.rit", &[("dieu_rit", 0.95, 0.75, 0.04)]),
    ("dieu.rote", &[("dieu_rote", 0.95, 0.6, 0.04)]),
    ("dieu.eternue", &[("dieu_eternue", 0.95, 0.65, 0.04)]),
    ("dieu.claque", &[("claque", 0.9, 0.6, 0.08)]),
    ("dieu.tape", &[("pas_geant", 0.9, 0.8, 0.06), ("caillou_impact", 0.4, 0.7, 0.06)]),
    ("dieu.roule", &[("pas_geant", 0.8, 0.6, 0.06), ("raclement", 0.4, 0.6, 0.06)]),
    ("eboulement", &[("eboulement", 0.9, 1.0, 0.06)]),
    ("avalanche", &[("avalanche", 0.9, 1.0, 0.06)]),
    ("crue", &[("crue", 0.9, 1.0, 0.06)]),
    ("lave", &[("lave", 0.9, 1.0, 0.06), ("bulles", 0.5, 0.7, 0.06)]),
    ("pont", &[("craque_bois", 0.9, 1.0, 0.06)]),
    ("tic", &[("tic", 0.6, 1.0, 0.06)]),
    ("go", &[("go", 0.5, 1.0, 0.06)]),
    ("victoire", &[("victoire", 0.7, 1.0, 0.06)]),
    ("defaite", &[("defaite", 0.7, 1.0, 0.06)]),
    ("tue", &[("ding", 0.5, 1.0, 0.06)]), // mon coup a tué
    ("exploit", &[("arbreacloches", 0.5, 1.1, 0.06)]),
    ("clic", &[("clic", 0.4, 1.0, 0.06)]),
    // la vie du monde
    ("envol", &[("envol", 0.5, 1.0, 0.06)]),
    ("pie", &[("pie", 0.35, 1.0, 0.06)]),
    ("pigeon", &[("pigeon", 0.35, 1.0, 0.06)]),
    ("rougegorge", &[("rougegorge", 0.35, 1.0, 0.06)]),
    ("manchot", &[("cri_manchot", 0.3, 1.4, 0.15)]),
    ("vautour", &[("vautour", 0.5, 1.0, 0.06)]),
    ("aigle", &[("cri_aigle", 0.5, 1.0, 0.06)]),
    ("ecureuil", &[("ecureuil", 0.4, 1.0, 0.06)]),
    ("rat", &[("rat", 0.35, 1.0, 0.06)]),
    ("chat", &[("chat", 0.4, 1.0, 0.06)]),
    ("abeille", &[("abeille", 0.25, 1.0, 0.06)]),
    ("poisson", &[("poisson", 0.4, 1.0, 0.06)]),
    ("taupe", &[("taupe", 0.4, 1.0, 0.06)]),
    ("marmotte", &[("ecureuil", 0.35, 1.4, 0.06)]),
    ("hermine", &[("rat", 0.3, 1.4, 0.06)]),
    ("scorpion", &[("cliquet", 0.3, 1.6, 0.06)]),
    // la cinématique (cine.js) : les cartons du narrateur
    ("cine.carton", &[("carton", 0.3, 1.0, 0.06)]), // a soft page turn, the card turning over (user 06/12: the crackle, then the piano chord, unwanted)
];
// the families of the bench 7 Son (sons.js FAMILLES), here only for the buses: each event, in its family
pub const FAMILLES: &[(&str, &[&str])] = &[
    ("Tirs", &["tir.Morse", "tir.Manchot", "tir.Fennec", "tir.Varan", "tir.Bouquetin", "tir.Chouette", "tir.Grenouille", "tir.Lapin", "tir", "zoom"]),
    ("Impacts", &["touche.pierce", "touche.cut", "touche.melt", "touche.freeze", "touche.blunt", "tete", "sol.pierce", "sol.cut", "sol.melt", "sol.freeze", "sol.blunt", "zap", "membre"]),
    ("Cris", &["cri.Morse", "cri.Manchot", "cri.Fennec", "cri.Varan", "cri.Bouquetin", "cri.Chouette", "cri.Grenouille", "cri.Lapin"]),
    ("Morts", &["mort.shot", "mort.cut", "mort.melt", "mort.freeze", "mort.shatter", "mort.blunt", "mort.lava", "mort.fall", "mort.water", "mort.icicle", "mort.self", "mort.11", "mort.12", "tue"]),
    ("Ramassage", &["essence.nait", "essence", "bonus", "bonus.revient", "coeur", "piege"]),
    ("Déplacement", &["pas.neige", "pas.sable", "pas.roche", "pas.herbe", "pas.pave", "pas.bois", "pas.cloche", "pas.eau", "pas.glace", "plouf", "saut", "atterrit", "tremplin", "etoiles"]),
    ("Actions E et bouclier", &["sort.danse", "sort.glacon", "glacon.casse", "sort.mirage", "sort.piment", "sort.boule", "sort.hypnose", "sort.gonfle", "degonfle", "sort.chapeau", "bouclier", "bouclier.fin"]),
    ("Armes secondaires (R)", &["arme2.poupee", "arme2.epingle", "arme2.ecureuil", "arme2.morsure", "arme2.dentier", "arme2.claque", "arme2.poussins", "arme2.calin", "arme2.cactus", "arme2.serre", "arme2.broche", "arme2.grille", "arme2.cor", "arme2.fromage", "arme2.plume", "arme2.trait"]),
    ("Partie", &["tic", "go", "capture", "capture.perdue", "orbe", "orbe.prise", "monstre.froid", "monstre.campagne", "monstre.desert", "monstre.montagne", "monstre.coup", "dieu.baille", "dieu.rit", "dieu.rote", "dieu.eternue", "dieu.claque", "dieu.tape", "dieu.roule", "danger", "eboulement", "avalanche", "crue", "lave", "pont", "exploit", "victoire", "defaite", "clic"]),
    ("Vie du monde", &["envol", "pie", "pigeon", "rat", "chat", "poisson", "manchot", "hermine", "scorpion", "vautour", "marmotte", "aigle", "ecureuil", "taupe", "rougegorge", "abeille"]),
    ("Cinématique", &["cine.carton"]),
];
pub const ANNONCES: &[&str] = &["cine.carton", "tic", "go", "capture", "capture.perdue", "orbe", "orbe.prise", "danger", "exploit", "victoire", "defaite", "clic", "tue"];
// les bus de mixage : chaque événement passe par celui de sa famille ; les réglages du joueur (volumes.js) les montent ou les baissent
fn bus(famille: &str, ev: &str) -> &'static str { if ANNONCES.contains(&ev) { "interface" } else if famille == "Cris" { "voix" } else if famille == "Vie du monde" { "monde" } else { "effets" } }
// les ambiances par région : [boucle, volume]
pub const AMB: &[(&str, &[(&str, f64)])] = &[
    ("froid", &[("vent_froid", 0.6)]),
    ("desert", &[("vent_desert", 0.6)]),
    ("montagne", &[("vent_montagne", 0.6), ("ruisseau", 0.15)]),
    ("campagne", &[("brise", 0.6), ("ruisseau", 0.2)]),
    ("centre", &[("brise", 0.3)]), // la ville est vide (user 04/12) : un peu de vent, plus de foule ; le dieu ronfle, une boucle placée
];
// le dieu Tohu-Bohu couché en 0, 0 (il a remplacé la fontaine 09/12) ronfle : une boucle placée dans le monde, pleine à 6 m, puis −9 dB à chaque doublement (user 04/12 : « doit dépendre de la distance ») ; chargée à moins de 55 m
const DIEU: [(&str, f64); 7] = [("x", 0.0), ("y", 2.0), ("z", 0.0), ("vol", 0.6), ("ref", 6.0), ("pente", 1.5), ("loin", 45.0)];

pub fn sons() -> Value {
    let paires = |l: &[(&str, f64)]| Value::Object(l.iter().map(|&(k, v)| (k.to_string(), js(v))).collect::<Map<_, _>>());
    json!({
        "bruits": BRUITS.iter().map(|&(k, n)| (k.to_string(), json!(n))).collect::<Map<_, _>>(),
        "boucles": BOUCLES,
        "niv": paires(NIV),
        "ev": EV.iter().map(|&(k, l)| (k.to_string(), json!(l.iter().map(|&(c, v, h, r)| json!([c, js(v), js(h), js(r)])).collect::<Vec<_>>()))).collect::<Map<_, _>>(),
        "bus": FAMILLES.iter().flat_map(|&(f, l)| l.iter().map(move |&e| (e.to_string(), json!(bus(f, e))))).collect::<Map<_, _>>(),
        "amb": AMB.iter().map(|&(z, l)| (z.to_string(), json!(l.iter().map(|&(b, v)| json!([b, js(v)])).collect::<Vec<_>>()))).collect::<Map<_, _>>(),
        "dieu": paires(&DIEU),
    })
}

/// writes <dir>/sons.json
pub fn ecrire_sons(dir: &str) { ecrire(&format!("{dir}/sons.json"), &sons(), false); }

#[cfg(test)]
mod tests {
    #[test]
    fn sons_comme_le_js() {
        let d = super::super::ecrits::ecarts(&super::sons(), &super::super::ecrits::temoin("sons-js.json"));
        assert!(d.is_empty(), "{} écarts : {:?}", d.len(), &d[..d.len().min(20)]);
    }
}
