// The live titles (user 03/12: « on a son qualificatif amusant qui évolue dans le tableau des scores … il en faut beaucoup pour que chacun ait son qualificatif
// dédié sans redondance »): each player gets what sets it apart the most in this game, one title per player, never twice. The tone: Happy Tree Friends.
// Mostly objects and compound nouns, so a title fits any animal whatever its gender.
const n = (o, k) => o?.[k] ?? 0;
const TRAITS = [ // [what it measures, the least to be named for it, its titles from the most deserved down, what it means for the players (user 06/12: « les titres … faut les expliquer »)]
  [(s) => s.kills, 2, ["Hachoir sur pattes", "Moissonneuse-batteuse", "Terreur des prés", "Faucheuse en peluche", "Machine à câlins mortels", "Mixeur ambulant"], "le plus d'ennemis abattus"],
  [(s) => s.limbs, 3, ["Découpe-tout", "Ciseaux à volaille", "Taille-haie", "Éplucheur de pattes", "Tronçonneuse affectueuse", "Kit de bricolage"], "le plus de membres arrachés"],
  [(s) => s.heads, 2, ["Décapsuleur", "Coupe-têtes", "Guillotine de poche", "Ouvre-boîte", "Taille-crayon"], "le plus de têtes coupées"],
  [(s) => n(s.par, "push") / 5, 1, ["Pousse-au-crime", "Bulldozer câlin", "Chasse-neige", "Main dans le dos", "Pousse-mémé", "Tremplin vivant"], "le plus d'ennemis poussés dans la lave, le vide ou l'eau"],
  [(s) => s.best, 3, ["Rouleau compresseur", "Inarrêtable", "Fléau ambulant", "Machine infernale", "Boule de démolition"], "la plus longue série sans mourir"],
  [(s) => s.feats, 3, ["Bête de scène", "Feu d'artifice", "Tête d'affiche", "Artiste du carnage", "Clou du spectacle"], "le plus d'exploits"],
  [(s) => n(s.par, "take") + n(s.par, "hold") / 3, 1, ["Plante-drapeau", "Cadastre ambulant", "Garde-monument", "Pique-drapeau", "Bail emphytéotique"], "le plus de monuments pris ou tenus"], // a monument taken (1 pt since 05/12) or 3 min held
  [(s) => n(s.par, "essence") / 3, 2, ["Pique-assiette", "Croque-mort", "Vide-poches", "Ramasse-miettes", "Aspirateur à âmes", "Charognard poli"], "le plus d'essences ramassées"],
  [(s) => s.deaths, 3, ["Sac de frappe", "Aimant à baffes", "Souffre-douleur", "Punching-ball", "Paillasson officiel", "Cible préférée", "Piñata"], "le plus de morts"],
  [(s) => s.wild, 2, ["Catastrophe naturelle", "Tête en l'air", "Accident ambulant", "Pas-de-chance", "Chat noir"], "le plus de morts sans l'aide de personne"],
  [(s) => n(s.fate, "lava"), 2, ["Barbecue vivant", "Saucisse grillée", "Fondue savoyarde", "Merguez"], "le plus de morts dans la lave"],
  [(s) => n(s.fate, "fall"), 2, ["Champion de plongeon", "Saut de l'ange", "Parachute oublié", "Pierre qui roule"], "le plus de chutes dans le vide"],
  [(s) => n(s.fate, "water") + n(s.fate, "icicle"), 2, ["Sorbet", "Esquimau", "Bâtonnet glacé", "Surgelé"], "le plus de morts dans l'eau glacée ou sous un glaçon"],
  [(s) => n(s.kind, "melt") + n(s.kind, "lava"), 2, ["Chalumeau", "Fer à souder", "Barbecue portatif"], "le plus d'ennemis brûlés ou fondus"],
  [(s) => n(s.kind, "freeze") + n(s.kind, "shatter"), 2, ["Congélateur", "Bac à glaçons", "Climatiseur"], "le plus d'ennemis gelés ou brisés"],
  [(s) => n(s.kind, "pierce"), 2, ["Pique-brochette", "Écumoire", "Pelote d'épingles"], "le plus d'ennemis transpercés"],
  [(s) => n(s.kind, "blunt"), 2, ["Rouleau à pâtisserie", "Presse-purée", "Attendrisseur"], "le plus d'ennemis assommés"],
  [(s) => (s.deaths ? 0 : s.kills), 2, ["Savonnette", "Courant d'air", "Anguille", "Insaisissable"], "des victimes sans jamais mourir"],
  [(s) => Math.min(s.kills, s.deaths), 3, ["Kamikaze", "Tête brûlée", "Casse-cou", "Trompe-la-mort"], "beaucoup de victimes et beaucoup de morts"],
];
const CALME = ["Touriste", "Figurant", "Plante verte", "Pique-nique", "Doudou", "Pot de fleurs", "Bisounours", "Carte postale", "Paysage", "Chausson", "Bouillotte", "Coussin péteur", "Nuage rose", "Chaussette perdue", "Croissant au beurre", "Pantoufle", "Biscotte"];
export const CALME_SENS = "rien qui sorte du lot pour l'instant";
export const LISTE = [...TRAITS.map(([, , t, d]) => [d, t]), [CALME_SENS, CALME]]; // the rules' card: each meaning with its titles
export const sens = (titre) => LISTE.find(([, t]) => t.includes(titre))?.[0] ?? ""; // a title's meaning, for the tooltips
export const NOMBRE = TRAITS.reduce((k, t) => k + t[2].length, 0) + CALME.length;

// stats: [[id, s]] with s = { kills, deaths, limbs, feats, best, heads, wild, par: { push, take, hold, essence }, fate: { lava, … }, kind: { melt, … } }
// before: the last titles by id; a player keeps its title's trait against a close rival (no title flickering every 10 s)
export const titrer = (stats, before = new Map()) => {
  const out = new Map(), used = new Set(), pairs = [];
  for (const [id, s] of stats) TRAITS.forEach(([f, min, titles], t) => {
    const v = f(s);
    if (v < min) return;
    const others = stats.filter(([o]) => o !== id).map(([, o]) => f(o)), mean = others.reduce((a, b) => a + b, 0) / Math.max(1, others.length);
    pairs.push({ id, t, w: (v / (mean + 1)) * (1 + 0.15 * v) * (titles.includes(before.get(id)) ? 1.4 : 1) }); // standing out among the others first, the sheer count next
  });
  pairs.sort((a, b) => b.w - a.w);
  for (const { id, t } of pairs) {
    if (out.has(id)) continue;
    const titles = TRAITS[t][2], keep = before.get(id), title = titles.includes(keep) && !used.has(keep) ? keep : titles.find((x) => !used.has(x));
    if (title) { out.set(id, title); used.add(title); }
  }
  for (const [id] of stats) if (!out.has(id)) { const keep = before.get(id), title = CALME.includes(keep) && !used.has(keep) ? keep : CALME.find((x) => !used.has(x)); out.set(id, title ?? ""); used.add(title); }
  return out;
};
