// The deaths (poc/joueurs.js draws them, the game will once the new heroes are in): each one a weapon can give, so every one can happen in a match (user, 2026-12-01)
export const MORTS = ["", "criblé", "pelote d'épingles", "trou béant", "statue de glace", "coupé en deux", "tranché", "carbonisé", "fondu", "aplati", "décapité", "explosé", "électrocuté", "volatilisé"];

// the death the killer's weapon gives, by its species' name, the piece the last blow took and whether it came from a burst's zone rather than straight on
export const mortPar = (espece, { tete = false, torse = false, zone = false } = {}) =>
  ({
    Morse: torse ? 3 : 4, // the harpoon: through the torso, else frozen
    Manchot: 1,
    Fennec: tete ? 10 : 5,
    Varan: zone ? 7 : 11, // the fire ball straight on blows up; its burning ground chars
    Bouquetin: tete && !zone ? 9 : 12, // the thunder stone landed on the head crushes; anywhere else, and its shards, the thunder electrocutes (user 03/12: électrocuté was too rare, the zone kill only)
    Chouette: tete ? 10 : 6,
    Grenouille: tete ? 13 : 8, // acid on the head dissolves it at once, elsewhere it melts
    Lapin: 2,
  })[espece] ?? 0;

// the world's own: lava chars, icy water freezes, an icicle runs through, the void takes the body out of sight (none)
export const DECOR = { lava: 7, water: 4, icicle: 3, fall: 0 };
// the monsters, by their kind: the ice giant, the turtle, the dragon, the great eagle
export const MONSTRE = { freeze: 4, blunt: 9, melt: 11, cut: 6 };
// the rest (the actions, a trap), by the kind of harm: a shove crushes, fire chars, a bite riddles
export const PAR_TYPE = { blunt: 9, melt: 7, pierce: 1, freeze: 4, shatter: 4, cut: 6 };
