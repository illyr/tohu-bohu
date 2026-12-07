// Each species in the new smooth look (rendered once in poc/joueurs.html, cut out by depth): standing, three-quarter front, for the room, the recap, the sheets and the maps; its head for the game's faces
import { SPECIES } from "./especes.js";

export const portrait = (name, kind = "pied") => new URL(`./portraits/${name.toLowerCase()}-${kind}.png`, import.meta.url).href;
export const portraits = () => new Map(SPECIES.map((f) => [f.card.name, portrait(f.card.name)]));
export { SPECIES };
