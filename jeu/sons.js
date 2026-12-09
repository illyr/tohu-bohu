// Tohu-Bohu : les bruitages (passe son du 04/12, user : « je m'attends à ce que tous les sons du jeu et la musique soient faits »).
// Tous libres : freesound en CC0 (crédits dans sons/bruits/credits.json) et les bruitages de VSCO 2 CE (CC0). Jamais ElevenLabs.
// Chaque événement du jeu (EV) pose une ou plusieurs couches, une variante au hasard, la hauteur un peu changée à chaque fois ; placé dans le monde (PannerNode,
// l'écouteur sur la caméra) quand il a un lieu. Les ambiances (vent, eau, le ronflement du dieu) passent d'une région à l'autre en fondu. Coupé par localStorage muted=1 (les tests) ; le joueur règle le volume au panneau ♪ (plus de touche J ni de « coupé » retenu : user 05/12).
import { Vector3 } from "three";

const BRUITS = {"abeille": 2, "annonce": 2, "arbreacloches": 2, "atterrit": 3, "avalanche": 1, "boing": 3, "bois": 2, "boomerang": 2, "bouclier": 1, "boulefeu": 2, "bulles": 2, "caillou_impact": 3, "carillon": 2, "carton": 2, "claque": 2, "dieu_baille": 2, "dieu_eternue": 2, "dieu_rit": 2, "dieu_rote": 2, "chair": 3, "chat": 3, "charabia": 21, "chute_corps": 3, "clic": 2, "cliquet": 1, "cloche_pied": 3, "cor_guerre": 1, "coup": 4, "crachat": 3, "craque_bois": 2, "cri_aigle": 1, "cri_bouquetin": 2, "cri_chouette": 2, "cri_fennec": 1, "cri_grenouille": 1, "cri_lapin": 2, "cri_manchot": 2, "cri_morse": 2, "cri_varan": 2, "crue": 1, "cuilleres": 1, "defaite": 2, "ding": 2, "eboulement": 1, "ecureuil": 2, "electrique": 3, "envol": 2, "essence": 1, "etoiles": 2, "explosion": 3, "fanfare": 1, "flechette": 3, "flexatone": 2, "flexlong": 1, "gel": 2, "glace_casse": 3, "glace_tir": 1, "glisse": 2, "go": 2, "gonfle": 1, "gongfrotte": 1, "gresille": 1, "harpon": 1, "hypnose": 2, "lance_pierre": 1, "lave": 1, "metal": 4, "pas_bois": 4, "pas_eau": 4, "pas_geant": 2, "pas_herbe": 4, "pas_neige": 4, "pas_pave": 4, "pas_roche": 4, "pas_sable": 4, "pie": 1, "piege": 1, "pigeon": 2, "plante": 3, "plouf": 2, "poele": 1, "poisson": 2, "pop": 2, "pouf": 3, "powerup": 3, "raclement": 2, "ramasse": 1, "rat": 2, "roar_dragon": 2, "roar_geant": 2, "roar_tortue": 1, "rougegorge": 2, "saut": 1, "sifflet_chute": 1, "sirene": 1, "slapstick": 2, "soin": 2, "souffle": 4, "splat": 4, "squelch": 3, "swish": 3, "taupe": 1, "tic": 2, "tremplin": 1, "vautour": 1, "verre": 4, "vibraslap": 2, "victoire": 1, "zap": 3, "zoom": 1}; // clé → nombre de variantes (sons/bruits/<clé>-<i>.mp3)
const BOUCLES = ["brise", "ronfle", "ruisseau", "vent_desert", "vent_froid", "vent_montagne"]; // les ambiances, chargées en entrant dans leur région (sons/bruits/<clé>.mp3)

// le gain (dB) qui met chaque clé au même niveau perçu (−18 dB momentané, 400 ms), +8 dB au plus : un harpon sec et un cri tenu sonnent pareil à volume égal (généré)
const NIV = {"abeille": -0.9, "annonce": 4.2, "arbreacloches": -2.3, "atterrit": 3.2, "avalanche": -1.3, "boing": 0.9, "bois": 5.5, "boomerang": -0.2, "bouclier": -1.6, "boulefeu": -1.5, "bulles": -3.7, "caillou_impact": 8, "carillon": -3.5, "carton": 1.5, "claque": 4, "dieu_baille": 0, "dieu_eternue": 0, "dieu_rit": 0, "dieu_rote": 0.5, "chair": 4.2, "chat": -1.6, "charabia": 0, "chute_corps": 1.5, "clic": 2.4, "cliquet": 0.3, "cloche_pied": -0.8, "cor_guerre": -4.5, "coup": 4.3, "crachat": 4.6, "craque_bois": 3.9, "cri_aigle": -2.7, "cri_bouquetin": 1.9, "cri_chouette": -2.9, "cri_fennec": -3.0, "cri_grenouille": -1.6, "cri_lapin": -1.7, "cri_manchot": -1.1, "cri_morse": -0.8, "cri_varan": 2.0, "crue": 1.4, "cuilleres": 8, "defaite": -2.0, "ding": 1.8, "eboulement": -1.7, "ecureuil": 0.6, "electrique": 2.9, "envol": 6.5, "essence": -1.7, "etoiles": 0.6, "explosion": 1.6, "fanfare": -2.8, "flechette": 4.3, "flexatone": 0.1, "flexlong": -0.6, "gel": -2.4, "glace_casse": 7.0, "glace_tir": 4.9, "glisse": -0.3, "go": -1.3, "gonfle": -2.1, "gongfrotte": -2.7, "gresille": -3.2, "harpon": 7.0, "hypnose": -0.6, "lance_pierre": 8, "lave": -0.3, "metal": 0.7, "pas_bois": 2.2, "pas_eau": 8, "pas_geant": -1.7, "pas_herbe": 7.4, "pas_neige": 2.3, "pas_pave": 5.6, "pas_roche": 3.4, "pas_sable": 7.8, "pie": -1.2, "piege": 2.0, "pigeon": -1.6, "plante": 3.4, "plouf": -0.9, "poele": 2.2, "poisson": 8, "pop": 2.5, "pouf": 0.9, "powerup": -1.0, "raclement": -0.2, "ramasse": -3.5, "rat": 0.7, "roar_dragon": -1.7, "roar_geant": -2.7, "roar_tortue": -2.6, "rougegorge": 0.2, "saut": 2.0, "sifflet_chute": -2.8, "sirene": -6, "slapstick": 8, "soin": -2.2, "souffle": 2.2, "splat": 4.1, "squelch": 5.1, "swish": 2.7, "taupe": 3.5, "tic": 4.8, "tremplin": 0.0, "vautour": -0.6, "verre": 8, "vibraslap": 1.3, "victoire": -2.8, "zap": 3.7, "zoom": 8};

// [clé, volume, hauteur, aléa de hauteur] ; hauteur 1 par défaut, aléa ±6 %
const EV = {
  // les tirs, par espèce
  "tir.Morse": [["harpon", 0.9], ["souffle", 0.5, 0.8]],
  "tir.Manchot": [["glace_tir", 0.8, 1.3, 0.12]],
  "tir.Fennec": [["boomerang", 0.85], ["swish", 0.3, 0.9]],
  "tir.Varan": [["boulefeu", 0.85]],
  "tir.Bouquetin": [["lance_pierre", 0.85], ["souffle", 0.35, 0.7]],
  "tir.Chouette": [["swish", 0.8, 1.2, 0.1]],
  "tir.Grenouille": [["crachat", 0.85]],
  "tir.Lapin": [["flechette", 0.75, 1.2, 0.1]],
  tir: [["souffle", 0.7]],
  zoom: [["zoom", 0.5]],
  // les impacts : dans un corps (par genre), au sol, la tête (un bonk de dessin animé), un membre perdu
  "touche.pierce": [["plante", 0.6], ["chair", 0.4]],
  "touche.cut": [["chair", 0.7], ["swish", 0.25, 1.4]],
  "touche.melt": [["gresille", 0.5, 1.2], ["splat", 0.4]],
  "touche.freeze": [["glace_casse", 0.7]],
  "touche.blunt": [["coup", 0.8], ["caillou_impact", 0.4]],
  tete: [["poele", 0.45, 1.1], ["metal", 0.2, 1.3]],
  "sol.pierce": [["plante", 0.45, 1.1]],
  "sol.cut": [["plante", 0.4, 0.9]],
  "sol.freeze": [["glace_casse", 0.5, 1.2]],
  "sol.melt": [["splat", 0.7], ["gresille", 0.4]],
  "sol.blunt": [["caillou_impact", 0.7], ["explosion", 0.35, 1.3]],
  zap: [["electrique", 0.45], ["zap", 0.3]],
  membre: [["squelch", 0.8], ["slapstick", 0.4, 1.2]],
  // les morts : le cri de l'espèce (en dessin animé : plus haut), puis le genre de la mort et la chute
  "cri.Morse": [["cri_morse", 0.85]],
  "cri.Manchot": [["cri_manchot", 0.85]],
  "cri.Fennec": [["cri_fennec", 0.85, 1.2]],
  "cri.Varan": [["cri_varan", 0.85]],
  "cri.Bouquetin": [["cri_bouquetin", 0.85]],
  "cri.Chouette": [["cri_chouette", 0.85]],
  "cri.Grenouille": [["cri_grenouille", 0.85]],
  "cri.Lapin": [["cri_lapin", 0.85, 1.2]],
  "mort.shot": [["chute_corps", 0.6]],
  "mort.cut": [["squelch", 0.7], ["chute_corps", 0.5]],
  "mort.melt": [["gresille", 0.7], ["bulles", 0.4]],
  "mort.freeze": [["gel", 0.6], ["verre", 0.3]],
  "mort.shatter": [["verre", 0.8], ["glace_casse", 0.6, 0.8]],
  "mort.blunt": [["coup", 0.8, 0.8], ["slapstick", 0.6], ["chute_corps", 0.5]],
  "mort.lava": [["gresille", 0.9, 0.8], ["bulles", 0.5]],
  "mort.fall": [["sifflet_chute", 0.7]],
  "mort.water": [["plouf", 0.8]],
  "mort.icicle": [["glace_casse", 0.7], ["chute_corps", 0.5]],
  "mort.self": [["pouf", 0.6], ["chute_corps", 0.5]],
  "mort.11": [["explosion", 0.9, 0.9]], // explosé
  "mort.12": [["electrique", 0.8, 0.8], ["zap", 0.5]], // électrocuté
  // ce qu'on ramasse
  "essence.nait": [["essence", 0.5]],
  essence: [["ramasse", 0.7], ["carillon", 0.4, 1.2]],
  bonus: [["powerup", 0.7]],
  "bonus.revient": [["arbreacloches", 0.3, 1.2]],
  coeur: [["soin", 0.7]],
  piege: [["piege", 0.9], ["slapstick", 0.4]],
  // se déplacer
  tremplin: [["tremplin", 0.7], ["boing", 0.7]],
  saut: [["saut", 0.5]],
  atterrit: [["atterrit", 0.6]],
  "pas.neige": [["pas_neige", 0.13]],
  "pas.sable": [["pas_sable", 0.13, 0.85]], // a little lower: the small ones play their steps higher, and sand went shrill (user 04/12, the fennec)
  "pas.roche": [["pas_roche", 0.13]],
  "pas.herbe": [["pas_herbe", 0.13]],
  "pas.pave": [["pas_pave", 0.13]],
  "pas.bois": [["pas_bois", 0.13]],
  "pas.cloche": [["cloche_pied", 0.26, 1, 0.01]], // on one leg, each hop lands on a hollow log drum bong + a little spring, a note up every other hop (user 05/12: « bong bong », fun)
  "pas.eau": [["pas_eau", 0.13]],
  "pas.glace": [["glisse", 0.11, 1.3]], // les pas : −20 % puis −5 dB et adoucis (user 04/12, « on n'entend que ça »)
  plouf: [["plouf", 0.5, 1.3]],
  etoiles: [["etoiles", 0.5]],
  // les actions E, le bouclier M
  "sort.danse": [["flexlong", 0.6], ["carillon", 0.3]],
  "sort.glacon": [["gel", 0.7], ["verre", 0.4, 1.4]],
  "sort.mirage": [["pouf", 0.7], ["arbreacloches", 0.5]],
  "sort.piment": [["boulefeu", 0.6, 1.3], ["sirene", 0.4]],
  "sort.boule": [["boing", 0.8, 0.8], ["slapstick", 0.4]],
  "sort.hypnose": [["hypnose", 0.6], ["vibraslap", 0.3]],
  "sort.gonfle": [["gonfle", 0.7]],
  // les armes secondaires (R, essai 05/12)
  "arme2.poupee": [["gongfrotte", 0.5, 1.5], ["cliquet", 0.3, 0.8]],
  "arme2.epingle": [["flechette", 0.5, 1.6], ["chair", 0.35, 1.3]],
  "arme2.ecureuil": [["swish", 0.6, 0.9], ["ecureuil", 0.6, 1.2]],
  "arme2.morsure": [["chair", 0.45, 1.4], ["ecureuil", 0.25, 1.5]],
  "arme2.dentier": [["cliquet", 0.6, 1.4], ["cuilleres", 0.45, 1.2]],
  "arme2.claque": [["cuilleres", 0.45, 1.6], ["chair", 0.4, 1.2]],
  "arme2.poussins": [["cri_manchot", 0.5, 1.8], ["glisse", 0.3, 1.4]],
  "arme2.calin": [["gel", 0.5, 1.4], ["cri_manchot", 0.35, 2.0]],
  "arme2.cactus": [["boing", 0.5, 0.9], ["plante", 0.5]],
  "arme2.serre": [["flechette", 0.45, 1.2], ["squelch", 0.35, 1.3]],
  "arme2.broche": [["metal", 0.6, 0.8], ["boulefeu", 0.5, 0.8]],
  "arme2.grille": [["gresille", 0.55, 1.1], ["poele", 0.25, 1.2]],
  "arme2.cor": [["cor_guerre", 1, 1, 0.02]], // un cor de guerre grave, deux appels (user 05/12 : « plus distinct », l'appel au combat)
  "arme2.fromage": [["coup", 0.5, 0.8], ["boing", 0.35, 0.7]],
  "arme2.plume": [["swish", 0.6, 1.3], ["envol", 0.4, 1.4]],
  "arme2.trait": [["swish", 0.4, 2.2], ["ding", 0.3, 1.2]], // a flick of the quill and a little « ding », the work done (user 05/12: the scrape was unpleasant)
  "sort.chapeau": [["pouf", 0.7, 1.2], ["bois", 0.4]],
  degonfle: [["pop", 0.8]],
  "glacon.casse": [["glace_casse", 0.8]],
  bouclier: [["bouclier", 0.6]],
  "bouclier.fin": [["pop", 0.4, 0.8]],
  // la partie
  capture: [["fanfare", 0.6]],
  "capture.perdue": [["annonce", 0.6, 0.8]],
  orbe: [["carillon", 0.6], ["arbreacloches", 0.4]],
  "orbe.prise": [["powerup", 0.7, 0.8], ["gongfrotte", 0.5]],
  "monstre.froid": [["roar_geant", 0.9]],
  "monstre.campagne": [["roar_tortue", 0.9]],
  "monstre.desert": [["roar_dragon", 0.9]],
  "monstre.montagne": [["cri_aigle", 0.9, 0.7]],
  "monstre.coup": [["explosion", 0.8, 0.7], ["pas_geant", 0.6]],
  danger: [["annonce", 0.7, 0.7]],
  // le dieu Tohu-Bohu (monstres.js dieu) : grave, c'est un gros hippopotame
  "dieu.baille": [["dieu_baille", 0.9, 0.7, 0.04]],
  "dieu.rit": [["dieu_rit", 0.95, 0.75, 0.04]],
  "dieu.rote": [["dieu_rote", 0.95, 0.6, 0.04]],
  "dieu.eternue": [["dieu_eternue", 0.95, 0.65, 0.04]],
  "dieu.claque": [["claque", 0.9, 0.6, 0.08]],
  "dieu.tape": [["pas_geant", 0.9, 0.8], ["caillou_impact", 0.4, 0.7]],
  "dieu.roule": [["pas_geant", 0.8, 0.6], ["raclement", 0.4, 0.6]],
  eboulement: [["eboulement", 0.9]],
  avalanche: [["avalanche", 0.9]],
  crue: [["crue", 0.9]],
  lave: [["lave", 0.9], ["bulles", 0.5, 0.7]],
  pont: [["craque_bois", 0.9]],
  tic: [["tic", 0.6]],
  go: [["go", 0.5]],
  victoire: [["victoire", 0.7]],
  defaite: [["defaite", 0.7]],
  tue: [["ding", 0.5]], // mon coup a tué
  exploit: [["arbreacloches", 0.5, 1.1]],
  clic: [["clic", 0.4]],
  // la vie du monde
  envol: [["envol", 0.5]],
  pie: [["pie", 0.35]],
  pigeon: [["pigeon", 0.35]],
  rougegorge: [["rougegorge", 0.35]],
  manchot: [["cri_manchot", 0.3, 1.4, 0.15]],
  vautour: [["vautour", 0.5]],
  aigle: [["cri_aigle", 0.5]],
  ecureuil: [["ecureuil", 0.4]],
  rat: [["rat", 0.35]],
  chat: [["chat", 0.4]],
  abeille: [["abeille", 0.25]],
  poisson: [["poisson", 0.4]],
  taupe: [["taupe", 0.4]],
  marmotte: [["ecureuil", 0.35, 1.4]],
  hermine: [["rat", 0.3, 1.4]],
  scorpion: [["cliquet", 0.3, 1.6]],
  // la cinématique (cine.js) : les cartons du narrateur
  "cine.carton": [["carton", 0.3, 1]], // a soft page turn, the card turning over (user 06/12: the crackle, then the piano chord, unwanted)
};
// pour le banc 7 Son (?debug) : chaque événement rangé par famille, [événement, nom, quand il sonne en jeu] (le « quand » : l'infobulle du tableau)
export const FAMILLES = [
  ["Tirs", [
    ["tir.Morse", "Morse : harpon", "chaque harpon tiré par Moumoute (clic gauche ou F)"],
    ["tir.Manchot", "Manchot : éclat de glace", "chaque éclat de glace tiré par Glagla"],
    ["tir.Fennec", "Fennec : boomerang", "chaque boomerang lancé par Fenfen"],
    ["tir.Varan", "Varan : boule de feu", "chaque boule de feu crachée par Feufeu"],
    ["tir.Bouquetin", "Bouquetin : pierre-tonnerre", "chaque pierre-tonnerre lancée en cloche par Boumboum"],
    ["tir.Chouette", "Chouette : plumes-lames", "chaque volée de plumes-lames de Houhou"],
    ["tir.Grenouille", "Grenouille : crachat", "chaque crachat acide de Croacroa"],
    ["tir.Lapin", "Lapin : piquants", "chaque gerbe de piquants de Pinpin (une seule fois par gerbe)"],
    ["tir", "sans corps", "un tir sans personnage incarné (touche 0, mode debug)"],
    ["zoom", "lunette du morse (clic droit)", "Moumoute ouvre ou ferme sa lunette (clic droit)"]]],
  ["Impacts", [
    ["touche.pierce", "dans un corps : perçant", "un harpon, un piquant ou une plume entre dans un corps"],
    ["touche.cut", "dans un corps : tranchant", "un boomerang ou une lame entaille un corps"],
    ["touche.melt", "dans un corps : brûlant", "une boule de feu ou un crachat acide touche un corps"],
    ["touche.freeze", "dans un corps : glaçant", "un éclat de glace touche un corps"],
    ["touche.blunt", "dans un corps : contondant", "une pierre-tonnerre frappe un corps"],
    ["tete", "à la tête (en plus)", "en plus de l'impact, quand le coup touche la tête : le bonk de dessin animé"],
    ["sol.pierce", "au sol : perçant", "un tir perçant se plante au sol ou dans un mur"],
    ["sol.cut", "au sol : tranchant", "un tir tranchant tombe au sol"],
    ["sol.melt", "au sol : brûlant (flaque)", "une boule de feu ou un crachat fait sa flaque au sol"],
    ["sol.freeze", "au sol : glaçant", "un éclat de glace se brise au sol"],
    ["sol.blunt", "au sol : pierre", "une pierre-tonnerre s'écrase au sol"],
    ["zap", "éclats électriques", "la pierre-tonnerre de Boumboum crépite en étincelles jaunes, au sol ou sur celui qu’elle touche"],
    ["membre", "membre arraché", "un membre est arraché (patte, bras, queue, tête)"]]],
  ["Cris", [
    ["cri.Morse", "Moumoute", "Moumoute est blessé (« aïe ») ou meurt"],
    ["cri.Manchot", "Glagla", "Glagla est blessé (« aïe ») ou meurt"],
    ["cri.Fennec", "Fenfen", "Fenfen est blessé (« aïe ») ou meurt"],
    ["cri.Varan", "Feufeu", "Feufeu est blessé (« aïe ») ou meurt"],
    ["cri.Bouquetin", "Boumboum", "Boumboum est blessé (« aïe ») ou meurt"],
    ["cri.Chouette", "Houhou", "Houhou est blessé (« aïe ») ou meurt"],
    ["cri.Grenouille", "Croacroa", "Croacroa est blessé (« aïe ») ou meurt"],
    ["cri.Lapin", "Pinpin", "Pinpin est blessé (« aïe ») ou meurt"]]],
  ["Morts", [
    ["mort.shot", "criblé, transpercé", "une mort par tir perçant, après le cri"],
    ["mort.cut", "tranché", "une mort par tir tranchant"],
    ["mort.melt", "fondu", "une mort par feu ou acide"],
    ["mort.freeze", "gelé", "une mort par le froid : le corps gèle"],
    ["mort.shatter", "brisé en éclats", "un corps gelé se brise en éclats"],
    ["mort.blunt", "écrasé", "une mort par pierre ou par coup de monstre"],
    ["mort.lava", "dans la lave", "un héros tombe dans la lave"],
    ["mort.fall", "dans le vide", "un héros tombe dans le vide"],
    ["mort.water", "noyé", "un héros se noie dans l'eau glacée"],
    ["mort.icicle", "danger de zone", "un héros meurt d'un danger de zone (éboulement, avalanche, crue, stalactite)"],
    ["mort.self", "suicide (K)", "la touche K : une mort au hasard"],
    ["mort.11", "explosé", "la mort « explosé »"],
    ["mort.12", "électrocuté", "la mort « électrocuté » (les éclats de la pierre-tonnerre)"],
    ["tue", "« ding » : ton coup a tué", "ton propre coup vient de tuer quelqu'un (toi seul l'entends)"]]],
  ["Ramassage", [
    ["essence.nait", "une essence apparaît", "un corps brûlé laisse son essence, à la fin des 6,5 s de mort"],
    ["essence", "essence ramassée", "un ennemi passe sur une essence et prend ses points"],
    ["bonus", "bonus pris", "quelqu'un prend un des 8 bonus de la carte"],
    ["bonus.revient", "bonus de retour", "un bonus réapparaît à sa place, 60 s après"],
    ["coeur", "cœur (soin)", "quelqu'un ramasse un cœur et se soigne"],
    ["piege", "piège refermé", "un piège se referme sur quelqu'un"]]],
  ["Déplacement", [
    ["pas.neige", "pas : neige", "chaque pas sur la neige (la Grelotte)"],
    ["pas.sable", "pas : sable", "chaque pas sur le sable (le Sablazar)"],
    ["pas.roche", "pas : roche", "chaque pas sur la roche (le Rocabrupt)"],
    ["pas.herbe", "pas : herbe", "chaque pas dans l'herbe (la Verdouille)"],
    ["pas.pave", "pas : pavés", "chaque pas sur les pavés (Tohubourg)"],
    ["pas.bois", "pas : pont en bois", "chaque pas sur un pont ou un ponton en bois"],
    ["pas.cloche", "pas : à cloche-pied", "chaque saut sur une jambe, à l'atterrissage : bong (une note plus haut un saut sur deux)"],
    ["pas.eau", "pas : dans l'eau", "chaque pas dans l'eau peu profonde"],
    ["pas.glace", "pas : glace", "chaque pas sur la glace (une glissade)"],
    ["plouf", "entrer dans l'eau", "un héros entre dans l'eau"],
    ["saut", "saut (Espace)", "un héros saute (Espace)"],
    ["atterrit", "atterrissage", "un héros retombe après un saut, une chute ou un tremplin"],
    ["tremplin", "tremplin", "un héros marche sur un tremplin et s'envole"],
    ["etoiles", "étourdi", "un héros poussé fort ou sonné voit les étoiles"]]],
  ["Actions E et bouclier", [
    ["sort.danse", "Morse : la Danse", "Moumoute fait danser sa cible (E)"],
    ["sort.glacon", "Manchot : le Glaçon", "Glagla enferme sa cible dans un glaçon (E)"],
    ["glacon.casse", "Glaçon : Espace le fend", "la cible du Glaçon le casse en sautant (Espace)"],
    ["sort.mirage", "Fennec : le Mirage", "Fenfen lance son Mirage (E) : des faux Fenfen apparaissent"],
    ["sort.piment", "Varan : le Piment", "Feufeu donne le Piment à sa cible (E)"],
    ["sort.boule", "Bouquetin : le Ressort", "Boumboum met sa cible sur ressort (E)"],
    ["sort.hypnose", "Chouette : l'Hypnose", "Houhou hypnotise sa cible (E)"],
    ["sort.gonfle", "Grenouille : la Gonfle", "Croacroa gonfle sa cible comme un ballon (E)"],
    ["degonfle", "Gonfle : un saut dégonfle", "la cible gonflée se dégonfle d'un saut (Espace)"],
    ["sort.chapeau", "Lapin : le Chapeau", "Pinpin coiffe sa cible d'un chapeau (E)"],
    ["bouclier", "M : bouclier ouvert", "la touche M : la carte et le bouclier s'ouvrent"],
    ["bouclier.fin", "M : bouclier fermé", "le bouclier se ferme (M encore, ou 20 s passées)"]]],
  ["Armes secondaires (R)", [
    ["arme2.poupee", "Lapin : la poupée vaudou", "Pinpin sort sa poupée vaudou (R)"],
    ["arme2.epingle", "Poupée : une épingle", "chacune des 6 épingles plantées dans la poupée, entendue chez la cible"],
    ["arme2.ecureuil", "Grenouille : écureuil lancé", "Croacroa lance un écureuil enragé (R)"],
    ["arme2.morsure", "Écureuil : une morsure", "chaque bouchée de l'écureuil accroché (toutes les 0,5 s)"],
    ["arme2.dentier", "Morse : dentier lâché", "Moumoute lâche son dentier à remontoir (R)"],
    ["arme2.claque", "Dentier : un claquement", "chaque morsure du dentier accroché (toutes les 0,5 s)"],
    ["arme2.poussins", "Manchot : bébés manchots", "Glagla envoie sa file de 6 bébés manchots (R)"],
    ["arme2.calin", "Bébé manchot : un câlin", "chaque câlin glacé d'un bébé manchot"],
    ["arme2.cactus", "Fennec : cactus lancé", "Fenfen lance son cactus câlin (R)"],
    ["arme2.serre", "Cactus : un serrage", "chaque serrage du cactus, épines plantées (toutes les 0,5 s)"],
    ["arme2.broche", "Varan : la broche", "Feufeu met sa cible à la broche (R)"],
    ["arme2.grille", "Broche : une brûlure", "chaque face grillée sur les braises (toutes les 0,4 s)"],
    ["arme2.cor", "Bouquetin : le cor de guerre", "Boumboum sonne le cor avant l'avalanche de fromages (R)"],
    ["arme2.fromage", "Fromage : un écrasement", "chaque meule qui écrase une partie du corps"],
    ["arme2.plume", "Chouette : la plume lancée", "Houhou lance sa plume d'artiste (R)"],
    ["arme2.trait", "Art contemporain : un dessin", "chaque dessin sur le corps (toutes les 0,5 s)"]]],
  ["Partie", [
    ["tic", "3 2 1", "le compte à rebours du départ : 3, 2, 1"],
    ["go", "Go !", "le départ de la partie"],
    ["capture", "monument pris par ton équipe", "ton équipe prend un monument"],
    ["capture.perdue", "monument pris par l'ennemi", "une équipe ennemie prend un monument"],
    ["orbe", "l'orbe apparaît", "la bille de Tohu-Bohu roule près de lui"],
    ["orbe.prise", "l'orbe ramassée", "quelqu'un ramasse l'orbe : un monstre va se réveiller"],
    ["monstre.froid", "réveil : géant de glace", "l'orbe réveille le géant de glace de la Grelotte"],
    ["monstre.campagne", "réveil : tortue", "l'orbe réveille la tortue de la Verdouille"],
    ["monstre.desert", "réveil : dragon", "l'orbe réveille le dragon du Sablazar"],
    ["monstre.montagne", "réveil : aigle géant", "l'orbe réveille l'aigle géant du Rocabrupt"],
    ["monstre.coup", "coup du monstre", "le monstre frappe la zone où il y a le plus d'ennemis"],
    ["dieu.baille", "le dieu bâille", "Tohu-Bohu bâille au centre (intro)"],
    ["dieu.rit", "le dieu rit", "Tohu-Bohu éclate de rire (fin de partie)"],
    ["dieu.rote", "le dieu rote", "Tohu-Bohu rote : la lave déborde"],
    ["dieu.eternue", "le dieu éternue", "Tohu-Bohu éternue : le fleuve déborde"],
    ["dieu.claque", "le dieu applaudit", "Tohu-Bohu claque des mains : le combat commence"],
    ["dieu.tape", "le dieu tape", "Tohu-Bohu tape le sol : le pont tombe"],
    ["dieu.roule", "le dieu se roule", "Tohu-Bohu se roule sur le dos : les rochers tombent"],
    ["danger", "annonce d'un danger", "un danger de zone est annoncé (toutes les 150 s)"],
    ["eboulement", "éboulement", "l'éboulement tombe (le Rocabrupt)"],
    ["avalanche", "avalanche", "l'avalanche dévale (la Grelotte)"],
    ["crue", "crue du fleuve", "le fleuve déborde (la Verdouille)"],
    ["lave", "la lave déborde", "la lave déborde (le Sablazar)"],
    ["pont", "le pont tombe", "le pont tombe (Tohubourg)"],
    ["exploit", "exploit", "un exploit (sa carte s'affiche pour tous), si tu es près"],
    ["victoire", "victoire", "la partie finit et ton équipe gagne"],
    ["defaite", "défaite", "la partie finit et ton équipe perd"],
    ["clic", "boutons", "un clic sur un bouton de l'interface"]]],
  ["Vie du monde", [
    ["envol", "envol d'oiseaux effrayés", "un vol d'oiseaux s'enfuit ou se pose"],
    ["pie", "pies (Tohubourg)", "une pie proche chante, de temps en temps"],
    ["pigeon", "pigeons (Tohubourg)", "un pigeon proche roucoule"],
    ["rat", "rats (Tohubourg)", "un rat proche couine"],
    ["chat", "chats (Tohubourg)", "un chat proche miaule"],
    ["poisson", "poissons qui sautent", "un poisson saute hors de l'eau"],
    ["manchot", "manchots (la Grelotte)", "un manchot proche crie"],
    ["hermine", "hermines (la Grelotte)", "une hermine proche couine"],
    ["scorpion", "scorpions (le Sablazar)", "un scorpion proche cliquette"],
    ["vautour", "vautours (le Sablazar)", "un vautour crie au-dessus de toi"],
    ["marmotte", "marmottes (le Rocabrupt)", "une marmotte proche siffle"],
    ["aigle", "aigles (le Rocabrupt)", "un aigle crie au-dessus de toi"],
    ["ecureuil", "écureuils (la Verdouille)", "un écureuil proche jacasse"],
    ["taupe", "taupes (la Verdouille)", "une taupe proche sort de terre"],
    ["rougegorge", "rouges-gorges (la Verdouille)", "un rouge-gorge proche chante"],
    ["abeille", "abeilles (la Verdouille)", "des abeilles bourdonnent près de toi"]]],
  ["Cinématique", [
    ["cine.carton", "carton du narrateur", "un carton de film muet s'affiche (intro, fin)"]]],
];
// les bus de mixage : chaque événement passe par celui de sa famille ; les réglages du joueur (volumes.js) les montent ou les baissent
const ANNONCES = new Set(["cine.carton", "tic", "go", "capture", "capture.perdue", "orbe", "orbe.prise", "danger", "exploit", "victoire", "defaite", "clic", "tue"]);
const BUS = Object.fromEntries(FAMILLES.flatMap(([f, l]) => l.map(([ev]) => [ev, ANNONCES.has(ev) ? "interface" : f === "Cris" ? "voix" : f === "Vie du monde" ? "monde" : "effets"])));
// les ambiances par région : [boucle, volume]
const AMB = {
  froid: [["vent_froid", 0.6]],
  desert: [["vent_desert", 0.6]],
  montagne: [["vent_montagne", 0.6], ["ruisseau", 0.15]],
  campagne: [["brise", 0.6], ["ruisseau", 0.2]],
  centre: [["brise", 0.3]], // la ville est vide (user 04/12) : un peu de vent, plus de foule ; le dieu ronfle, une boucle placée
};
// le dieu Tohu-Bohu couché en 0, 0 (il a remplacé la fontaine 09/12) ronfle : une boucle placée dans le monde, pleine à 6 m, puis −9 dB à chaque doublement (user 04/12 : « doit dépendre de la distance ») ; chargée à moins de 55 m
const DIEU = { x: 0, y: 2, z: 0, vol: 0.6, ref: 6, pente: 1.5, loin: 45 };

export const sons = (() => {
  let forceZ, ctx = null, out = null, on = true, volume = 0.8, voix = 0, amb = {}, zone = null, ronfle = null;
  const gains = { voix: 1, effets: 0.9, monde: 0.8, ambiance: 0.6, interface: 0.8 }, bus = {};
  const bufs = {}, enCours = {}, dernier = {}, vifs = new WeakMap();
  try { on = localStorage.getItem("muted") !== "1"; } catch {}
  const charge = (fichier) => (enCours[fichier] ??= fetch(new URL(`sons/bruits/${fichier}.mp3`, import.meta.url)).then((r) => r.arrayBuffer()).then((a) => ctx.decodeAudioData(a)).then((b) => (bufs[fichier] = b)).catch(() => null));
  const start = () => {
    if (ctx || !on || !window.AudioContext) return ctx?.state === "suspended" && on && ctx.resume();
    ctx = new AudioContext();
    out = ctx.createGain(); out.gain.value = volume;
    for (const k in gains) { bus[k] = ctx.createGain(); bus[k].gain.value = gains[k]; bus[k].connect(out); }
    // au bout : un compresseur rapide puis un écrêtage doux, pour qu'un pic (8 tirs d'un coup) ne craque jamais
    const comp = ctx.createDynamicsCompressor(); comp.threshold.value = -8; comp.knee.value = 6; comp.ratio.value = 8; comp.attack.value = 0.001; comp.release.value = 0.15;
    const doux = ctx.createWaveShaper(), c = new Float32Array(1025);
    for (let i = 0; i < c.length; i++) { const x = i / 512 - 1, a = Math.abs(x); c[i] = a < 0.7 ? x : Math.sign(x) * (0.7 + 0.3 * Math.tanh((a - 0.7) / 0.3)); }
    doux.curve = c;
    out.connect(comp).connect(doux).connect(ctx.destination);
    for (const [k, n] of Object.entries(BRUITS)) for (let i = 0; i < n; i++) charge(`${k}-${i}`); // les courts : tous d'un coup (≈ 3 Mo)
  };
  for (const ev of ["pointerdown", "keydown"]) addEventListener(ev, start); // le navigateur n'ouvre le son qu'après un geste
  const allumer = (b) => { on = b; if (!on) ctx?.suspend(); else start(); }; // le banc Son : jusqu'au rechargement seulement
  addEventListener("click", (e) => { const b = e.target.closest?.("button"); if (b && !b.closest(".banc-grand, .essai")) joue("clic"); }); // tous les boutons de l'interface (pas ceux où l'on écoute un son : le tableau des bruitages, les ▶ du panneau ♪ ; user 04/12)

  const LOIN = 70; // au-delà, rien
  const couche = ([k, v = 1, h = 1, a = 0.06], at, o, b = "effets") => {
    const n = BRUITS[k], buf = n && bufs[`${k}-${o.force ?? Math.floor(Math.random() * n)}`];
    if (!buf || voix >= 40) return;
    const src = ctx.createBufferSource(), g = ctx.createGain();
    src.buffer = buf; src.playbackRate.value = h * (o.hauteur ?? 1) * (1 + (Math.random() * 2 - 1) * a);
    g.gain.value = v * (o.vol ?? 1) * 10 ** ((NIV[k] ?? 0) / 20);
    let fin = g;
    if (at) { const p = ctx.createPanner(); Object.assign(p, { panningModel: "equalpower", distanceModel: "inverse", refDistance: o.ref ?? 4, rolloffFactor: 1.2, maxDistance: LOIN }); p.positionX.value = at.x; p.positionY.value = at.y ?? 0; p.positionZ.value = at.z; g.connect(p); fin = p; }
    fin.connect(bus[b]);
    if (o.coupe) { const f = ctx.createBiquadFilter(); Object.assign(f, { type: "lowpass" }); f.frequency.value = o.coupe; f.Q.value = 0.5; src.connect(f); f.connect(g); } else src.connect(g);
    voix++; src.onended = () => voix--;
    src.start();
    if (o.duree) { const t = ctx.currentTime + o.duree; g.gain.setValueAtTime(g.gain.value, t - 0.05); g.gain.linearRampToValueAtTime(0, t); src.stop(t); } // coupé net, fondu 50 ms : un « aïe » par épingle de la poupée, sans chevauchement
  };
  const ecoute = { x: 0, y: 0, z: 0 };
  // un événement : at = {x, y, z} dans le monde (sans lui : à l'oreille) ; o.vol, o.hauteur, o.ref (la distance du plein volume), o.duree (coupé au bout de tant de secondes)
  const joue = (ev, at = null, o = {}) => {
    if (!ctx || !on || ctx.state !== "running") return;
    const l = EV[ev]; if (!l) return;
    if (at && (at.x - ecoute.x) ** 2 + ((at.y ?? 0) - ecoute.y) ** 2 + (at.z - ecoute.z) ** 2 > LOIN * LOIN) return;
    const t = ctx.currentTime, cle = at ? ev : `${ev}!`; // le même, trop serré, une seule fois (une gerbe de piquants, 8 bots)
    if (t - (dernier[cle] ?? -1) < (o.ecart ?? 0.04)) return;
    dernier[cle] = t;
    if (ev.startsWith("pas.")) o = { coupe: 2400, ...o }; // les pas adoucis : sans le claquant de l'aigu (user 04/12, « pas super agréables »)
    try { for (const c of l) couche(c, at, o, BUS[ev]); } catch (e) { console.warn(`son ${ev}`, e); } // a bad value (NaN) loses the sound, never the frame (user 05/12: the screen froze on the baby penguins)
  };
  // à chaque image : l'oreille sur la caméra, l'ambiance de la région
  const update = (cam, z) => {
    if (!ctx || ctx.state !== "running") return;
    const L = ctx.listener, p = cam.position, t = ctx.currentTime;
    cam.getWorldDirection(dir);
    Object.assign(ecoute, { x: p.x, y: p.y, z: p.z });
    if (L.positionX) { L.positionX.value = p.x; L.positionY.value = p.y; L.positionZ.value = p.z; L.forwardX.value = dir.x; L.forwardY.value = dir.y; L.forwardZ.value = dir.z; L.upX.value = 0; L.upY.value = 1; L.upZ.value = 0; }
    else { L.setPosition(p.x, p.y, p.z); L.setOrientation(dir.x, dir.y, dir.z, 0, 1, 0); }
    const d = Math.hypot(p.x - DIEU.x, p.z - DIEU.z), ici = forceZ === "centre"; // l'ambiance Tohubourg imposée au banc 7 : le dieu à l'oreille
    if (!ronfle && (d < DIEU.loin + 10 || ici)) {
      const g = ctx.createGain(), pa = ctx.createPanner();
      Object.assign(pa, { panningModel: "equalpower", distanceModel: "exponential", refDistance: DIEU.ref, rolloffFactor: DIEU.pente });
      g.gain.value = 0; g.connect(pa); pa.connect(bus.ambiance);
      ronfle = { g, pa, on: null };
      charge("ronfle").then((b) => { if (!b) return; const s = ctx.createBufferSource(); s.buffer = b; s.loop = true; s.connect(g); s.start(); });
    }
    if (ronfle) {
      const on = forceZ === undefined || ici, [x, y, zz] = ici ? [p.x, p.y, p.z] : [DIEU.x, DIEU.y, DIEU.z];
      ronfle.pa.positionX.value = x; ronfle.pa.positionY.value = y; ronfle.pa.positionZ.value = zz;
      if (ronfle.on !== on) { ronfle.on = on; ronfle.g.gain.cancelScheduledValues(t); ronfle.g.gain.setValueAtTime(ronfle.g.gain.value, t); ronfle.g.gain.linearRampToValueAtTime(on ? DIEU.vol : 0, t + 1.5); }
    }
    if (forceZ !== undefined) z = forceZ;
    if (z === zone) return;
    zone = z;
    const veut = Object.fromEntries((AMB[z] ?? []).map(([k, v]) => [k, v]));
    for (const k of new Set([...Object.keys(amb), ...Object.keys(veut)])) {
      if (!amb[k] && veut[k]) { // une boucle qui commence
        const g = ctx.createGain(); g.gain.value = 0; g.connect(bus.ambiance);
        amb[k] = { g, src: null };
        charge(k).then((b) => { const a = amb[k]; if (!b || !a || a.src) return; a.src = ctx.createBufferSource(); a.src.buffer = b; a.src.loop = true; a.src.connect(a.g); a.src.start(); });
      }
      const a = amb[k]; a.g.gain.cancelScheduledValues(t); a.g.gain.setValueAtTime(a.g.gain.value, t); a.g.gain.linearRampToValueAtTime(veut[k] ?? 0, t + 2.5);
    }
  };
  const dir = new Vector3();
  return {
    joue, update, allumer,
    // a babble (cine.js, the intro's bubbles): n syllables round f0 Hz, each a short blip gliding, softened by a low-pass; at the ear, on the voices' bus
    babil(f0 = 300, n = 6, forme = "triangle") {
      if (!ctx || !on || ctx.state !== "running") return;
      let t = ctx.currentTime + 0.02;
      for (let i = 0; i < n; i++) {
        const d = 0.06 + Math.random() * 0.06, p = f0 * (0.8 + Math.random() * 0.5) * (i === n - 1 ? 0.8 : 1), o = ctx.createOscillator(), f = ctx.createBiquadFilter(), g = ctx.createGain();
        o.type = forme; o.frequency.setValueAtTime(p, t); o.frequency.exponentialRampToValueAtTime(p * (0.7 + Math.random() * 0.6), t + d);
        f.type = "lowpass"; f.frequency.value = Math.min(5000, p * 5); f.Q.value = 4;
        g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.16, t + 0.012); g.gain.exponentialRampToValueAtTime(0.0001, t + d);
        o.connect(f).connect(g).connect(bus.voix); o.start(t); o.stop(t + d + 0.02);
        t += d + 0.02 + Math.random() * 0.05;
      }
    },
    // the cine's tohubien (cine.js, user 06/12: « utiliser les cris des perso … altérer leur voix pour simuler des phrases », « plus cartoon »): d seconds of syllables cut from a CC0 cartoon voice (charabia-v)
    // with now and then one from the species' cry (cri), each at h (the species' pitch) under a sentence's tune, words parted by short silences; fort: angry, higher and jerkier; false when not loaded (cine falls back on babil)
    charabia(v, h, d, cri, fort = false) {
      const forts = (buf) => { // where a buffer is loud (its syllables, not its breaths), once per buffer
        let o = vifs.get(buf); if (o) return o;
        const x = buf.getChannelData(0), n = Math.floor(buf.sampleRate * 0.02), rms = [];
        for (let i = 0; i + n < x.length; i += n) { let q = 0; for (let k = i; k < i + n; k++) q += x[k] * x[k]; rms.push(Math.sqrt(q / n)); }
        const m = Math.max(...rms); o = rms.flatMap((r, i) => (r > m * 0.3 && (i + 4) * n < x.length ? [(i * n) / buf.sampleRate] : []));
        vifs.set(buf, o.length ? o : [0]); return vifs.get(buf);
      };
      const b = ctx && on && ctx.state === "running" && bufs[`charabia-${v}`];
      if (!b) return false;
      const cris = cri ? [0, 1].map((i) => bufs[`${cri}-${i}`]).filter(Boolean) : [], t0 = ctx.currentTime + 0.02, fin = t0 + d;
      let t = t0, mot = 2 + Math.floor(Math.random() * 4);
      while (t < fin - 0.06) {
        const src = cris.length && Math.random() < (fort ? 0.35 : 0.15) ? cris[Math.floor(Math.random() * cris.length)] : b, u = (t - t0) / d;
        const ton = fort ? 1.08 + Math.random() * 0.2 : 1 + 0.1 * Math.sin(Math.PI * Math.min(1, u * 1.3)) - (u > 0.8 ? 0.08 : 0); // up through the sentence, down at its end
        const g = Math.min(fin - t, (fort ? 0.06 : 0.075) + Math.random() * 0.07), r = h * ton * (0.92 + Math.random() * 0.16);
        const s = ctx.createBufferSource(), e = ctx.createGain();
        s.buffer = src; s.playbackRate.value = r;
        e.gain.setValueAtTime(0, t); e.gain.linearRampToValueAtTime(0.85, t + 0.012); e.gain.setValueAtTime(0.85, t + g * 0.6); e.gain.linearRampToValueAtTime(0, t + g);
        const o = forts(src); s.connect(e).connect(bus.voix); s.start(t, o[Math.floor(Math.random() * o.length)]); s.stop(t + g + 0.01);
        t += g + (--mot > 0 ? 0.008 : (mot = 2 + Math.floor(Math.random() * 4), 0.07 + Math.random() * 0.07));
      }
      return true;
    },
    get on() { return on; },
    // volume : le général ; bus : { voix, effets, monde, ambiance, interface }, de 0 à 1
    regle({ volume: v, bus: b } = {}) {
      if (v != null) { volume = v; if (out) out.gain.value = v; }
      for (const k in b ?? {}) if (k in gains) { gains[k] = b[k]; if (bus[k]) bus[k].gain.value = b[k]; }
    },
    etat: () => ({ on, ctx: ctx?.state, volume, bus: { ...gains }, voix, zone, ronfle: ronfle && { on: ronfle.on, gain: +ronfle.g.gain.value.toFixed(2), x: ronfle.pa.positionX.value, z: ronfle.pa.positionZ.value }, charges: Object.keys(bufs).filter((k) => /-\d+$/.test(k)).length, total: Object.values(BRUITS).reduce((a, b) => a + b, 0) }),
    liste: () => Object.keys(EV),
    bus: (ev) => BUS[ev],
    couches: (ev) => EV[ev] ?? [],
    variantes: (k) => BRUITS[k] ?? 0,
    pret: (k, i) => !!bufs[`${k}-${i}`],
    variante(k, i) { if (!ctx || !on) return; couche([k, 1, 1, 0], null, { force: i }); }, // une variante précise, à l'oreille
    ambiances: AMB,
    ecouteAmbiance(z) { forceZ = z; }, // le banc force la région entendue (undefined : selon la caméra)
    get forceZ() { return forceZ; },
    manque: () => [...new Set(Object.values(EV).flat().map(([k]) => k))].filter((k) => !BRUITS[k]), // une clé sans fichier : le test le dit
    sansBus: () => Object.keys(EV).filter((ev) => !BUS[ev]), // un événement hors du tableau : le test le dit
  };
})();
