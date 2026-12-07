// the stories round a game (user 05/12: « une petite introduction animée racontant une histoire pour expliquer le contexte », « la fin de partie doit être plus léchée … une fin de partie digne »)
// « Le vœu de la fontaine »: silent-film cards tell the story, the heroes gather round the fountain of Tohubourg and each team says its wish, the title, then the camera swoops down into the walker's eyes during 3 2 1;
// at the end the world slows down, a card tells what the wish did to the world (snow, embers, cheese, carrots and flies), the winners speak, the others moan, then the recap.
// The beasts speak tohubien (user 06/12, voix.md): hand-drawn glyphs in hand-drawn bubbles with a CC0 gibberish voice, never translated; the narrator's cards tell what they want (user 06/12).
// Everything here is a look: the bodies are only drawn elsewhere (their game state stays put) and the camera is taken after the frame placed it. vignette.js drives it (lancer, step, finir).
import * as THREE from "three";
import { sons } from "./sons.js";
import { nom } from "./carte.js";
const Nom = (z) => { const s = nom(z, "le"); return s[0].toUpperCase() + s.slice(1); };

const ORDRE = ["Froid", "Désert", "Montagne", "Campagne"];
const ANGLE = { Froid: Math.PI, Désert: Math.PI / 2, Montagne: -Math.PI / 2, Campagne: 0 }; // each team on its region's side of the fountain (the Grelotte is north, −z)
const R = 7.5, R_GAGNE = 5.2, R_PERD = 9; // the circle round the fountain; at the end the winners step in
// each species: [its cartoon voice (charabia-N, names in SOURCES), its pitch, the synthetic fallback f0 and wave]; the debug's « Voix des persos » (bench 7) overrides the first two in localStorage tohu-voix
export const SOURCES = ["goofi", "bum bum", "monstre", "mamie", "téléphone", "cartoon", "tamia", "alien", "charabia grave", "bébé 30", "bébé 4", "bébé 3", "gobelin", "gremlin", "grogne grave", "grogne aiguë", "gêné", "loweush", "croasse", "cartoon pop", "bébé 2"];
export const VOIX = { Morse: [0, 0.75, 105, "sawtooth"], Manchot: [4, 1.15, 520, "square"], Fennec: [5, 1, 440, "triangle"], Varan: [2, 0.9, 170, "sawtooth"], Bouquetin: [3, 0.8, 240, "sawtooth"], Chouette: [4, 0.75, 330, "sine"], Grenouille: [18, 1, 135, "square"], Lapin: [6, 1.15, 620, "triangle"] };
export const voix = (n) => { const d = VOIX[n] ?? [0, 1, 300, "triangle"]; try { const o = JSON.parse(localStorage.getItem("tohu-voix") || "{}")[n]; if (o) return [o[0], o[1], d[2], d[3]]; } catch {} return d; };
export const parler = (n, d, fort) => { const [v, h, f, forme] = voix(n); return sons.charabia(v, h, d, `cri_${n.toLowerCase()}`, fort) || (sons.babil(f, Math.max(3, Math.round(d * 8)), forme), false); }; // false: the recording was not loaded, the synth spoke
// each species inks the same alphabet its own way: angular or curved strokes, slant, weight
const PLUME = { Morse: [1, -6, 2.7], Manchot: [1, 5, 2.2], Fennec: [0, 10, 2], Varan: [0, -4, 2.8], Bouquetin: [1, 0, 3], Chouette: [0, 8, 1.8], Grenouille: [0, -10, 2.6], Lapin: [0, 13, 1.9] };

// a line: g glyphs, never translated (user 06/12: « les personnages ne parlent qu'en sigles incompréhensibles sans traduction, le narrateur se charge du contexte »); tirade: the babble's seconds; rouge: red ink, shaking
const VOEU = { // carton: the narrator's card after the team babbled its wish
  Froid: { carton: `${Nom("froid")} veut que rien ne change. Et que tout gèle.`, dit: [{ g: 6 }, { g: 2 }], fin: "Le monde gela. Depuis, c'est très calme.", gagne: { g: 5 } },
  Désert: { carton: `${Nom("desert")} veut réchauffer les cœurs. Et les voisins.`, dit: [{ g: 6 }, { g: 3 }], fin: "Le monde fut grillé à point. La critique salua la cuisson.", gagne: { g: 5 } },
  Montagne: { carton: `${Nom("montagne")} veut du fromage pour tous. Sur tous.`, dit: [{ g: 7 }, { g: 4 }], fin: "Le monde finit sous le fromage. Une pâte dure, disent les savants.", gagne: { g: 5 } },
  Campagne: { carton: `${Nom("campagne")} veut plus de nature. Surtout des mouches.`, dit: [{ g: 6 }, { g: 4 }], fin: "Les mouches héritèrent de la Terre. Elles n'ont rien remarqué.", gagne: { g: 4 } },
};
const PERD = [{ g: 3 }, { g: 5 }, { g: 30, tirade: 1.8, rouge: true }]; // whoever wished, one line per loser, the swearing last
const PERD_CARTON = "Les perdants félicitèrent les gagnants. Pendant quatre minutes.";
const CARTONS = [`${nom("centre")}. Même les fantômes sont partis.`, "Dialogues non traduits. Croyez-nous, c'est mieux."]; // short (user 06/12: « messages du narrateur un peu plus courts »)
const LENT = 1.8, VOILE = 2.15; // the end: slow motion, then the dark, then the fountain
const lire = (s) => Math.max(2.6, (0.7 + s.length * 0.036) * 1.1); // a card's seconds, 10 % over a quick reader (user 06/12: « laisse 10 % de plus … humain lent pour lire »)

// ---- the timing of a line, fixed once (the same on every machine: the intro is the game's compte): the glyphs come with the babble, then a beat to look at them
let nLignes = 0;
const prepare = (L) => { const v = L.tirade ?? Math.min(1.1, 0.35 + L.g * 0.07); return { ...L, id: nLignes++, voix: v, duree: v + 0.5 }; }; // quick: nobody reads the glyphs (user 06/12: « un peu plus rapide … dialogues plus courts »)
for (const V of Object.values(VOEU)) { V.dit = V.dit.map(prepare); V.gagne = prepare(V.gagne); }
PERD.forEach((L, i) => (PERD[i] = prepare(L)));

// ---- tohubien: 30 signs of 2 or 3 hand strokes (a stem, a crossing, sometimes a hook or a dot), never symmetric; a word always gets the same signs
const ALPHA = (() => {
  let s = 20261206; const r = () => (s = (s * 16807) % 2147483647) / 2147483647, p = (x0, x1, y0, y1) => [x0 + r() * (x1 - x0), y0 + r() * (y1 - y0)];
  return Array.from({ length: 30 }, () => {
    const g = [[p(2, 10, 2, 7), p(0, 12, 8, 15), p(2, 10, 17, 22)], [p(0, 4, 6, 18), p(4, 8, 2, 22), p(8, 12, 6, 18)]];
    if (r() < 0.45) g.push(r() < 0.5 ? [p(3, 9, 1, 4)] : [p(6, 12, 14, 20), p(9, 13, 17, 23), p(4, 9, 20, 23)]);
    return g;
  });
})();
const f1 = (q) => `${q[0].toFixed(1)} ${q[1].toFixed(1)}`;
const hache = (s) => { let h = 2166136261; for (const c of s) h = Math.imul(h ^ c.charCodeAt(0), 16777619); return h >>> 0; };
const signe = (i, ang) => ALPHA[i].map((q) => (q.length === 1 ? `M${f1(q[0])}h.1` : ang ? `M${f1(q[0])}L${f1(q[1])}L${f1(q[2])}` : `M${f1(q[0])}Q${f1(q[1])} ${f1(q[2])}`)).join("");
const glyphes = (txt, n, [ang, pente, epais]) => { // one svg of n signs for a word (or a piece of tirade)
  const h = hache(txt), g = Array.from({ length: n }, (_, i) => `<path transform="translate(${i * 13 + 1} ${((h >> i) & 3) - 1.5})" d="${signe(hache(txt + i) % 30, ang)}"/>`).join("");
  return `<svg class="gl" viewBox="0 -2 ${n * 13} 27" style="width:${((n * 13) / 27) * 1.4}em" stroke-width="${epais * 1.15}"><g transform="skewX(${pente})">${g}</g></svg>`;
};

// ---- the hand-drawn bubble: a fat superellipse whose radius wobbles at low frequency (its own per line), smoothed into curves; its tail is redrawn each frame towards the mouth
const blob = (w, h, s) => {
  const n = 26, p = [], a = w / 2, c = h / 2;
  for (let i = 0; i < n; i++) {
    const t = (i / n) * Math.PI * 2, co = Math.cos(t), si = Math.sin(t), k = 1 + 0.03 * Math.sin(2 * t + s * 1.7) + 0.022 * Math.sin(3 * t + s * 2.9) + 0.012 * Math.sin(5 * t + s * 0.6);
    p.push([a + Math.sign(co) * Math.abs(co) ** 0.4 * (a + 4) * k, c + Math.sign(si) * Math.abs(si) ** 0.4 * (c + 4) * k]);
  }
  let d = `M${f1(p[0])}`;
  for (let i = 0; i < n; i++) { const p0 = p[(i + n - 1) % n], p1 = p[i], p2 = p[(i + 1) % n], p3 = p[(i + 2) % n]; d += `C${f1([p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6])} ${f1([p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6])} ${f1(p2)}`; }
  return d + "Z";
};
const queue = (w, h, tx, ty) => { // a comma-shaped tail from the bubble's foot (or its side, when the mouth is beside it) towards (tx, ty), stopping a little short
  const cote = ty < h + 10 && (tx < 0 || tx > w) ? Math.sign(tx) : 0, ux = cote, uy = cote ? 0 : 1; // the edge the tail leaves from, as an outward axis
  const bx = cote ? (cote < 0 ? 14 : w - 14) : Math.max(34, Math.min(w - 34, tx * 0.6 + w * 0.2)), by = cote ? Math.max(30, Math.min(h - 30, ty)) : h - 14;
  const dx = tx - bx, dy = ty - by, L = Math.hypot(dx, dy) || 1, l = Math.max(30, Math.min(L - 8, 100)), X = bx + (dx / L) * l, Y = by + (dy / L) * l, nx = -dy / L, ny = dx / L;
  const a = [bx + 18 * uy, by - 18 * ux], b = [bx - 18 * uy, by + 18 * ux];
  return `M${f1(a)}Q${f1([(a[0] + X) / 2 + nx * 4, (a[1] + Y) / 2 + ny * 4])} ${f1([X, Y])}Q${f1([(b[0] + X) / 2 + nx * 10, (b[1] + Y) / 2 + ny * 10])} ${f1(b)}Z`; // drawn the bubble's way round, or their overlap would be a hole
};

const CSS = `
#cine { position: fixed; inset: 0; z-index: 54; pointer-events: none; display: none; color: #fff; -webkit-font-smoothing: antialiased; }
#cine.on { display: block; }
#cine .bande { position: absolute; left: 0; right: 0; height: 0; background: #0d0a14; transition: height 0.6s ease; }
#cine .haut { top: 0; } #cine .bas { bottom: 0; }
#cine.cadre .bande { height: 8vh; }
#cine .carton { position: absolute; left: 50%; top: 50%; zoom: var(--k, 1); width: min(700px, calc(86vw / var(--k, 1))); box-sizing: border-box; padding: 40px 58px 36px; transform: translate(-50%, -46%) scale(0.97); opacity: 0; transition: opacity 0.45s, transform 0.6s ease-out;
  background: radial-gradient(ellipse at 50% 42%, #2e241a, #140e09 78%); color: #f1e2bf; text-align: center; border-radius: 5px; box-shadow: 0 0 0 3px #140e09, 0 0 0 5px #c9b386, 0 0 0 8px #140e09, 0 22px 70px #000d; }
#cine .carton.on { opacity: 1; transform: translate(-50%, -50%); }
#cine .carton::before { content: ""; position: absolute; inset: 11px; border: 1.5px solid #c9b38677; border-radius: 3px; }
#cine .carton::after { content: ""; position: absolute; inset: 0; border-radius: 5px; opacity: 0.55; mix-blend-mode: screen; background: repeating-linear-gradient(90deg, #0000 0 41px, #fff2 41px 42px, #0000 42px 113px), radial-gradient(circle at 23% 31%, #fff3 0 1px, #0000 2px), radial-gradient(circle at 71% 64%, #fff2 0 1px, #0000 2px); animation: cine-rayures 0.24s steps(3) infinite; }
#cine .carton p { margin: 0; font: 500 30px/1.42 "Shantell Sans", Fredoka, sans-serif; letter-spacing: 0.015em; text-shadow: 0 0 10px #f1e2bf33; animation: cine-scintille 0.16s steps(2) infinite; }
#cine .carton i { display: block; font: normal 15px/1 Fredoka, sans-serif; color: #c9b386; letter-spacing: 0.6em; margin: 0 0 14px 0.6em; }
#cine .carton i + p + i { margin: 16px 0 0 0.6em; }
body.cine-sepia canvas { filter: sepia(0.75) brightness(0.6) contrast(1.08); }
body.cine canvas { transition: filter 0.5s; }
#cine .bulle { position: absolute; left: 0; top: 0; }
#cine .bulle .boite { zoom: var(--k, 1); width: max-content; transform-origin: 50% 100%; animation: cine-pop 0.42s cubic-bezier(0.25, 1.5, 0.5, 1) both; }
#cine .bulle .souffle { position: relative; transform-origin: 50% 100%; animation: cine-souffle 2.6s ease-in-out 0.45s infinite; }
#cine .bulle .forme { position: absolute; left: 0; top: 0; width: 100%; height: 100%; overflow: visible; filter: drop-shadow(0 7px 10px #0007); }
#cine .bulle .ink { fill: none; stroke: #1f1629; stroke-width: 9; stroke-linejoin: round; }
#cine .bulle .rim { fill: none; stroke: var(--hue); stroke-width: 5; stroke-linejoin: round; }
#cine .bulle .fond { fill: #fff8ea; }
#cine .bulle .corps { position: relative; max-width: 290px; padding: 12px 20px 15px; color: #2a1e36; }
#cine .bulle b { display: block; margin-bottom: 4px; font: 600 13px/1 "Shantell Sans", Fredoka, sans-serif; color: color-mix(in srgb, var(--hue) 60%, #000); }
#cine .bulle p { margin: 0; font: 500 19px/1.34 "Shantell Sans", Fredoka, sans-serif; }
#cine .bulle .bloc { color: var(--encre); }
#cine .bulle .m { display: inline-block; animation: cine-pousse 0.3s cubic-bezier(0.3, 1.8, 0.5, 1) both; }
#cine .bulle .gl { height: 1.4em; overflow: visible; fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; vertical-align: -0.25em; }
#cine .bulle .cache { display: none; }
#cine .bulle .bloc .gl { margin-right: 0.3em; }
#cine .bulle.rouge .bloc .gl { height: 1.5em; animation: cine-secoue 0.09s linear infinite; }
#cine .bulle.part .boite { animation: cine-pouf 0.26s ease-in forwards; }
#cine .bulle .pouf { position: absolute; width: 16px; height: 16px; border-radius: 50%; background: #fff8ea; border: 2px solid #1f1629; animation: cine-nuage 0.42s ease-out forwards; }
#cine .titre > * { zoom: var(--k, 1); }
#cine .titre { position: absolute; inset: 0; display: grid; place-content: center; text-align: center; opacity: 0; transition: opacity 0.4s; }
#cine .titre.on { opacity: 1; }
#cine .titre h1 { margin: 0; font: 600 128px/1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; color: #fff5dc; text-shadow: 0 6px 30px #000a; }
#cine .titre h1 span { display: inline-block; animation: cine-saut 0.6s cubic-bezier(0.3, 1.7, 0.5, 1) both; }
#cine .titre p { margin: 12px 0 0; font: 600 30px "Shantell Sans", sans-serif; color: #ffd84a; text-shadow: 0 2px 12px #000b; }
#cine .titre small { display: block; margin-top: 8px; font: 500 19px Fredoka, sans-serif; color: #f4eeff; text-shadow: 0 2px 8px #000b; }
#cine .passer { position: absolute; right: 22px; bottom: calc(8vh + 14px); font: 500 14px Fredoka, sans-serif; color: #fffd; background: #0007; padding: 6px 12px; border-radius: 999px; transition: opacity 0.3s; }
#cine .passer kbd { font: 600 12px Fredoka, sans-serif; border: 1px solid #fff9; border-radius: 5px; padding: 1px 6px; margin-right: 7px; }
#cine:not(.cadre) .passer { opacity: 0; }
#cine .voile { position: absolute; inset: 0; background: #0d0a14; opacity: 0; transition: opacity 0.35s; }
#cine .voile.on { opacity: 1; }
#cine .chaud { position: absolute; inset: 0; background: radial-gradient(ellipse at 50% 60%, transparent 35%, #ff7a2a55); opacity: 0; transition: opacity 1.5s; }
#cine .chaud.on { opacity: 1; }
body.cine #hud, body.cine #coin { opacity: 0 !important; }
@keyframes cine-saut { from { transform: translateY(-70px) scale(0.3); opacity: 0; } to { transform: none; opacity: 1; } }
@keyframes cine-pop { 0% { transform: scale(0.25, 0.12); opacity: 0; } 45% { transform: scale(1.1, 0.9); opacity: 1; } 72% { transform: scale(0.96, 1.05); } 100% { transform: none; } }
@keyframes cine-souffle { 50% { transform: scale(1.02, 0.985); } }
@keyframes cine-pousse { from { transform: scale(0.2) translateY(6px); opacity: 0; } }
@keyframes cine-secoue { 25% { transform: translate(1px, -1px) rotate(4deg); } 75% { transform: translate(-1px, 1px) rotate(-4deg); } }
@keyframes cine-pouf { to { transform: scale(1.18); opacity: 0; filter: blur(3px); } }
@keyframes cine-nuage { from { transform: translate(-50%, -50%) scale(0.4); opacity: 1; } to { transform: translate(calc(-50% + var(--dx)), calc(-50% + var(--dy))) scale(1.5); opacity: 0; } }
@keyframes cine-scintille { 50% { opacity: 0.93; } }
@keyframes cine-rayures { 33% { background-position: 37px 0, 3px 9px, -5px 2px; } 66% { background-position: -61px 0, -7px -4px, 6px -8px; } }
`;

const rond = (() => { const c = document.createElement("canvas"); c.width = c.height = 32; const g = c.getContext("2d"), r = g.createRadialGradient(16, 16, 0, 16, 16, 16); r.addColorStop(0, "#fff"); r.addColorStop(0.6, "#fffc"); r.addColorStop(1, "#fff0"); g.fillStyle = r; g.fillRect(0, 0, 32, 32); return new THREE.CanvasTexture(c); })();
const ease = (t) => (t <= 0 ? 0 : t >= 1 ? 1 : t * t * (3 - 2 * t));
const borne = (x, a, b) => Math.max(a, Math.min(b, x));

// C: { camera, scene, floor(x, z), gens() the bodies in the game, moi() the walker's, oeil() the walker's eye {x, y, z, yaw, pitch}, held (the first-person paws), TEAM, but() the goal's line,
// meule() a cheese wheel (kit.pouvoir), entier() everyone whole and alive, compte() the seconds left before « Go » }
export const cine = (C) => {
  const el = Object.assign(document.createElement("div"), { id: "cine", innerHTML: `<div class="chaud"></div><div class="bande haut"></div><div class="bande bas"></div><div class="carton"></div><div class="titre"></div><div class="passer"><kbd>Espace</kbd>passer</div><div class="voile"></div>` });
  document.head.append(Object.assign(document.createElement("style"), { textContent: CSS }));
  document.body.append(el);
  const $ = (s) => el.querySelector(s), carte = $(".carton"), titre = $(".titre");
  const P = new THREE.Vector3(), V = new THREE.Vector3(), Q = new THREE.Quaternion(), E = new THREE.Euler(0, 0, 0, "YXZ");
  let film = null; // the story playing: { kind: "intro" | "fete", plan: shots, ... }
  const sol0 = () => C.floor(0, 0);
  const vue = (px, py, pz, tx, ty, tz) => { C.camera.position.set(px, py, pz); C.camera.lookAt(V.set(tx, ty, tz)); };
  const orbite = (a, r, y, ty = 1.2) => vue(Math.sin(a) * r, sol0() + y, Math.cos(a) * r, 0, sol0() + ty, 0);

  const equipes = () => {
    const m = new Map(), ordre = Object.keys(VOIX);
    for (const b of C.gens().sort((p, q) => ordre.indexOf(p.card.name) - ordre.indexOf(q.card.name))) { if (!m.has(b.card.home)) m.set(b.card.home, []); m.get(b.card.home).push(b); }
    return ORDRE.filter((h) => m.has(h)).map((h) => [h, m.get(h)]);
  };
  const spot = (h, i, n, r) => { const a = ANGLE[h], o = (i - (n - 1) / 2) * 1.8; return { x: Math.sin(a) * r + Math.cos(a) * o, z: Math.cos(a) * r - Math.sin(a) * o }; };
  const centre = (h, r) => ({ x: Math.sin(ANGLE[h]) * r, z: Math.cos(ANGLE[h]) * r });
  // a team's close-up: from outside the circle, a little to the side, slowly pushing in (t from 0 to about 4.6 over the shot)
  const gros = (h, r, t, d = 4.4) => { const c = centre(h, r), a = ANGLE[h] + 0.3 - t * 0.05, y = C.floor(c.x, c.z); vue(c.x + Math.sin(a) * (d - t * 0.2), y + 1.55, c.z + Math.cos(a) * (d - t * 0.2), c.x, y + 1.3, c.z); };

  // ---- the bodies on stage: their own rotation kept, given back when the stage ends
  const garde = new Map();
  const pose = (b, x, z, fx, fz, saut = 0, triste = false) => {
    if (!garde.has(b)) garde.set(b, { ry: b.g.rotation.y, rx: b.g.rotation.x });
    b.g.visible = true;
    b.g.position.set(x, C.floor(x, z) + saut, z);
    b.g.rotation.y = Math.atan2(fx - x, fz - z);
    b.g.rotation.x = triste ? 0.16 : 0;
  };
  const rend = () => { for (const [b, g] of garde) { b.g.rotation.y = g.ry; b.g.rotation.x = g.rx; } garde.clear(); };

  // ---- the bubbles, held over the heads: the glyphs come word by word with the babble
  const bulles = new Map(); // body → { d, L, els, corps, paths, seed, w, h, prev }
  const tete = (b) => P.set(b.g.position.x, b.g.position.y + (b.height ?? 1.2) + 0.25, b.g.position.z);
  const dire = (b, L) => {
    const pl = PLUME[b.card.name] ?? PLUME.Lapin, d = Object.assign(document.createElement("div"), { className: `bulle${L.rouge ? " rouge" : ""}` });
    d.style.setProperty("--hue", b.card.hue);
    d.style.setProperty("--encre", L.rouge ? "#c42a2a" : `color-mix(in srgb, ${b.card.hue} 68%, #1d1426)`);
    const mots = []; for (let n = L.g, i = 0; n > 0; i++) { const k = Math.min(n, 2 + (hache(`${L.id}:${i}`) % 4)); mots.push(`<span class="m cache">${glyphes(`${L.id}-${i}`, k, pl)}</span>`); n -= k; } // words of 2 to 5 signs, never even
    d.innerHTML = `<div class="boite"><div class="souffle"><svg class="forme"><path class="ink"/><path class="rim"/><path class="fond"/></svg><div class="corps"><b>${b.card.nick}${b === C.moi() ? " · toi" : ""}</b><p class="bloc">${mots.join(" ")}</p></div></div></div>`;
    el.append(d);
    bulles.set(b, { d, L, els: [...d.querySelectorAll(".m")], corps: d.querySelector(".corps"), svg: d.querySelector(".forme"), paths: [...d.querySelectorAll(".forme path")], seed: (L.id * 97) % 1000, cote: hache(b.card.nick) & 1 ? 1 : -1, prev: -1 });
  };
  const taire = (b) => { // the bubble puffs out in a little cloud
    const B = bulles.get(b); if (!B) return; bulles.delete(b);
    const d = B.d, k = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--k")) || 1, W = (B.w ?? 100) * k, H = (B.h ?? 50) * k;
    d.classList.add("part");
    for (let i = 0; i < 7; i++) { const a = i * 0.9 + 0.3, o = Object.assign(document.createElement("i"), { className: "pouf" }); o.style.cssText = `left:${W / 2 + Math.cos(a) * W * 0.45}px;top:${H / 2 + Math.sin(a) * H * 0.45}px;--dx:${Math.cos(a) * 22}px;--dy:${Math.sin(a) * 18}px;animation-delay:${i * 0.02}s`; d.append(o); }
    setTimeout(() => d.remove(), 480);
  };
  const anime = (b, B, ts) => { // the line's state at ts seconds: a pure function of time (the intro jumps when skipped), the babble only on the way
    const L = B.L, n = B.els.length;
    B.els.forEach((e, i) => e.classList.toggle("cache", ts < (L.voix * i) / n));
    if (B.prev < 0 && ts >= 0 && ts < 0.3) parler(b.card.name, L.voix, L.rouge);
    B.prev = ts;
  };
  const suivre = () => {
    C.camera.updateMatrixWorld();
    const k = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--k")) || 1, bande = innerHeight * 0.08 + 8;
    for (const [b, B] of bulles) {
      tete(b).project(C.camera); const vu = P.z < 1; B.d.style.display = vu ? "" : "none"; if (!vu) continue;
      const mx = ((P.x + 1) / 2) * innerWidth, my = ((1 - P.y) / 2) * innerHeight, w = B.corps.offsetWidth, h = B.corps.offsetHeight;
      if (w !== B.w || h !== B.h) { B.w = w; B.h = h; B.forme = blob(w, h, B.seed); B.svg.setAttribute("viewBox", `0 0 ${w} ${h}`); } // a word pushed in: the same wobble, stretched
      let x = mx - (w * k) / 2 + B.cote * w * k * 0.18, y = my - h * k - 56 * k;
      if (y < 10) { y = my - h * k * 0.75; x = mx > innerWidth / 2 ? mx - w * k - 70 * k : mx + 70 * k; } // no room above the head: beside it, on the roomier side
      x = borne(x, 16, innerWidth - 16 - w * k); y = borne(y, 10, innerHeight - bande - h * k);
      B.d.style.left = `${x}px`; B.d.style.top = `${y}px`;
      const dq = B.forme + queue(w, h, (mx - x) / k, (my - y) / k - 6);
      for (const p of B.paths) p.setAttribute("d", dq);
    }
  };
  const dialogue = (lignes, ts) => { // lines [body, from, prepared line]: each bubble in its window of the shot, one at a time
    for (const D of lignes) {
      const [b, t0, L] = D, on = ts >= t0 && ts < t0 + L.duree;
      if (on && !D.vu) { D.vu = true; taire(b); dire(b, L); }
      if (D.vu && !D.fini && ts >= t0 + L.duree) { D.fini = true; taire(b); }
      const B = on && bulles.get(b); if (B && B.L === L) anime(b, B, ts - t0);
    }
  };
  const parle = (lignes, b, ts) => lignes.some(([x, t0, L]) => x === b && ts >= t0 && ts - t0 < L.voix); // the head bobs while it babbles
  const carton = (lignes, ts, sepia = false) => { // the narrator: silent-film cards [from, to, text]
    const L = lignes.find((l) => ts >= l[0] && ts < l[1]), s = L?.[2] ?? "";
    if (carte.dataset.t === s) return;
    carte.dataset.t = s; carte.classList.toggle("on", !!s);
    document.body.classList.toggle("cine-sepia", !!s && sepia);
    if (s) { carte.innerHTML = `<i>✦ ✦ ✦</i><p>${s}</p><i>✦ ✦ ✦</i>`; sons.joue("cine.carton"); }
  };
  const suite = (cs, t = 0.3) => cs.map((s) => { const a = t; t += lire(s) + 0.35; return [a, a + lire(s), s]; }); // cards one after the other

  // ---- the wishes granted: what the fountain throws over the town, by the winning team
  const effet = (h) => {
    const objets = [], tics = [], hue = new THREE.Color(C.TEAM[h][1]);
    const nuage = (n, couleur, taille, place, bouge, additif = false) => { // points: place(i, a) puts point i, bouge(a, i, dt) moves it
      const pos = new Float32Array(n * 3), g = new THREE.BufferGeometry();
      for (let i = 0; i < n; i++) place(i, pos.subarray(i * 3, i * 3 + 3), true);
      g.setAttribute("position", new THREE.BufferAttribute(pos, 3));
      const m = new THREE.Points(g, new THREE.PointsMaterial({ color: couleur, size: taille, map: rond, transparent: true, depthWrite: false, blending: additif ? THREE.AdditiveBlending : THREE.NormalBlending }));
      m.frustumCulled = false; C.scene.add(m); objets.push(m);
      tics.push((dt) => { for (let i = 0; i < n; i++) bouge(pos.subarray(i * 3, i * 3 + 3), i, dt); g.attributes.position.needsUpdate = true; });
    };
    const y0 = sol0(), vit = new Float32Array(400 * 3);
    nuage(400, hue, 0.22, (i, a) => { a[0] = 0; a[1] = y0 - 50; a[2] = 0; vit[i * 3 + 1] = -1 - Math.random() * 3; }, (a, i, dt) => { // the fountain spouts in the winners' colour
      const v = vit.subarray(i * 3, i * 3 + 3);
      if (a[1] < y0 + 0.5) { const s = Math.random() * Math.PI * 2, w = 0.6 + Math.random() * 1.6; a[0] = Math.sin(s) * 0.3; a[1] = y0 + 1.6; a[2] = Math.cos(s) * 0.3; v[0] = Math.sin(s) * w; v[1] = 7 + Math.random() * 5; v[2] = Math.cos(s) * w; }
      v[1] -= 9.8 * dt; a[0] += v[0] * dt; a[1] += v[1] * dt; a[2] += v[2] * dt;
    }, true);
    const pluie = (n, fait, haut = 14) => { // things raining over the plaza, landing and staying
      for (let i = 0; i < n; i++) { const o = fait(), r = 2 + Math.random() * 13, s = Math.random() * Math.PI * 2; o.position.set(Math.sin(s) * r, -99, Math.cos(s) * r); o.userData.p = { t: Math.random() * 3.5, y: y0 + haut + Math.random() * 8, vy: 0, w: new THREE.Vector3(Math.random() - 0.5, Math.random() - 0.5, Math.random() - 0.5).normalize(), dort: false }; C.scene.add(o); objets.push(o); }
      tics.push((dt) => { for (const o of objets) { const p = o.userData.p; if (!p || p.dort || (p.t -= dt) > 0) continue; p.vy -= 9.8 * dt; p.y += p.vy * dt; const g = C.floor(o.position.x, o.position.z) + 0.15; if (p.y < g) { p.y = g; p.vy *= -0.35; if (Math.abs(p.vy) < 1) p.dort = true; } else o.rotateOnAxis(p.w, dt * 6); o.position.y = p.y; } });
    };
    const zone = (a, haut) => { const r = Math.random() * 24, s = Math.random() * Math.PI * 2; a[0] = Math.sin(s) * r; a[1] = y0 + Math.random() * haut; a[2] = Math.cos(s) * r; };
    const sol = { Froid: "snow", Désert: "sand", Montagne: "grass", Campagne: "meadow" }[h], bord = (x, z) => { const a = Math.atan2(z, x); return 1 + 0.12 * Math.sin(3 * a + 1.3) + 0.07 * Math.sin(7 * a + h.length); }; // the winners' soil spreads from the fountain over the town (user 06/12), an uneven front, the canals kept
    let rs = 0, pas = 0;
    tics.push((dt) => { if (rs > 70 || (pas -= dt) > 0) return; pas = 0.12; rs += 1; C.repeindre?.((x, z, k) => (k !== 5 && Math.hypot(x, z) < rs * bord(x, z) ? sol : null), rs * 1.2 + 1); });
    objets.push({ userData: {}, removeFromParent: () => C.repeindre?.(null) }); // as built again when the stage ends
    if (h === "Froid") nuage(1600, 0xffffff, 0.16, (i, a) => zone(a, 18), (a, i, dt) => { a[1] -= (1.3 + (i % 7) * 0.15) * dt; a[0] += Math.sin(i + a[1]) * dt * 0.4; if (a[1] < y0) a[1] += 18; });
    if (h === "Désert") { $(".chaud").classList.add("on"); nuage(900, 0xff8a2a, 0.13, (i, a) => zone(a, 10), (a, i, dt) => { a[1] += (0.8 + (i % 5) * 0.3) * dt; a[0] += Math.sin(i * 3 + a[1] * 2) * dt * 0.5; if (a[1] > y0 + 10) a[1] = y0; }, true); }
    if (h === "Montagne") pluie(36, () => { const o = C.meule(), g = o.g ?? o; g.scale.setScalar(1.6); return g; });
    if (h === "Campagne") { // the carrot leaves turned by hand: three's rotation is read-only (an Object.assign threw, the Verdouille's end stayed black)
      const carotte = new THREE.ConeGeometry(0.09, 0.5, 8).rotateX(Math.PI), fane = new THREE.ConeGeometry(0.035, 0.22, 5).translate(0, 0.33, 0), orange = new THREE.MeshStandardMaterial({ color: 0xe8752a, roughness: 0.7 }), vert = new THREE.MeshStandardMaterial({ color: 0x5aa83a, roughness: 0.8 });
      pluie(44, () => { const g = new THREE.Group(); g.add(new THREE.Mesh(carotte, orange)); for (const k of [-1, 0, 1]) { const f = new THREE.Mesh(fane, vert); f.rotation.z = k * 0.35; g.add(f); } g.scale.setScalar(1.6); return g; });
      nuage(260, 0x1a1420, 0.09, (i, a) => { zone(a, 2.5); a[1] += 0.5; }, (a, i, dt) => { const t = performance.now() / 1000 + i; a[0] += Math.sin(t * 7.3) * dt * 2.5; a[2] += Math.cos(t * 6.1) * dt * 2.5; a[1] += Math.sin(t * 9.7) * dt * 1.2; }); // the flies
    }
    return { tick: (dt) => tics.forEach((f) => f(dt)), stop: () => { for (const o of objets) { o.removeFromParent(); o.geometry?.dispose?.(); } $(".chaud").classList.remove("on"); } };
  };

  // ---- the intro: mode "long" (the first game of the evening), "court" (the title only) or none; returns the seconds before « Go » (the game's compte)
  const intro = (mode) => {
    arret();
    if (!mode) return 3;
    const eq = equipes(), plan = [], moi = C.moi()?.card.home, a0 = ANGLE[moi] ?? 0;
    if (mode === "long") {
      const c = suite(CARTONS), d0 = c.at(-1)[1] + 0.4;
      plan.push({ d: d0, cam: (t) => { const u = t / d0; orbite(a0 + 0.9 + u * 0.7, 26 - u * 11, 24 - u * 10, 1.5); }, carton: c, sepia: true });
      for (const [h, bs] of eq) {
        const [L1, L2] = VOEU[h].dit, b2 = bs[1] ?? bs[0], t1 = 0.25, t2 = t1 + L1.duree + 0.1, c = suite([VOEU[h].carton], t2 + L2.duree + 0.2), d = c[0][1] + 0.35; // they babble, then the narrator says what they meant (user 06/12: « ça paraît plus logique après qu'avant »)
        plan.push({ d, h, cam: (t) => gros(h, R, (t / d) * 4.6), carton: c, sepia: true, dit: [[bs[0], t1, L1], [b2, t2, L2]] });
      }
    }
    plan.push({ d: 2.6, cam: (t) => orbite(a0 + 0.4 + t * 0.12, 12 - t * 0.4, 22 - t * 1.2, 0), titre: true });
    plan.push({ d: 3, plonge: true });
    film = { kind: "intro", plan, eq, total: plan.reduce((n, s) => n + s.d, 0), k: -1 };
    el.className = "on cadre"; document.body.classList.add("cine");
    return film.total;
  };
  const scene = (eq, ts, shot, gagne = null) => { // the stage: everyone round the fountain; the team in the shot faces the camera, the speaker hops on its babble
    const cam = C.camera.position;
    for (const [h, bs] of eq) bs.forEach((b, i) => {
      const fin = gagne !== null, w = h === gagne, r = fin ? (w ? R_GAGNE : R_PERD) : R, s = spot(h, i, bs.length, r), face = shot?.h === h || w;
      const saut = parle(shot?.dit ?? [], b, ts) ? Math.abs(Math.sin(ts * 9)) * 0.12 : w ? Math.abs(Math.sin(ts * 7 + i * 1.3)) * 0.4 : 0;
      pose(b, s.x, s.z, face ? cam.x : 0, face ? cam.z : 0, saut, fin && !w);
    });
  };
  const coupe = () => { for (const b of [...bulles.keys()]) taire(b); carton([], 0); };
  const tickIntro = () => {
    const t = film.total - C.compte();
    if (C.compte() <= 0) return arret();
    let k = 0, t0 = 0; while (k < film.plan.length - 1 && t >= t0 + film.plan[k].d) t0 += film.plan[k++].d;
    const shot = film.plan[k], ts = t - t0;
    if (k !== film.k) { // a new shot
      const avant = film.plan[film.k]; film.k = k;
      coupe();
      if (avant?.titre || shot.plonge) { titre.classList.remove("on"); el.classList.remove("cadre"); }
      if (shot.titre) { titre.innerHTML = `<h1>${[..."Tohu-Bohu"].map((c, i) => `<span style="animation-delay:${(i * 0.06).toFixed(2)}s">${c}</span>`).join("")}</h1><p>Que le meilleur vœu gagne !</p><small>${C.but()}</small>`; titre.classList.add("on"); }
      if (shot.plonge) { rend(); film.de = { p: C.camera.position.clone(), q: C.camera.quaternion.clone() }; }
    }
    if (shot.plonge) { // down into the walker's eyes, over an arc: at « Go » the camera is exactly where the game puts it
      const e = ease(ts / shot.d), o = C.oeil();
      C.camera.position.lerpVectors(film.de.p, P.set(o.x, o.y, o.z), e); C.camera.position.y += Math.sin(Math.PI * e) * 10 * (1 - e);
      C.camera.quaternion.slerpQuaternions(film.de.q, Q.setFromEuler(E.set(o.pitch, o.yaw, 0)), e);
      C.held.visible = false;
      return;
    }
    shot.cam(ts);
    scene(film.eq, ts, shot);
    dialogue(shot.dit ?? [], ts); carton(shot.carton ?? [], ts, shot.sepia); suivre();
    C.held.visible = false;
  };

  // ---- the end: fete(card, fin) when card's team won; fin() is called when it is over (the recap)
  const fete = (card, fin) => { arret(); film = { kind: "fete", h: card.home, fin, debut: performance.now(), k: -1, last: performance.now() }; };
  const tickFete = () => {
    const now = performance.now(), t = (now - film.debut) / 1000, dt = Math.min(0.05, (now - film.last) / 1000); film.last = now;
    if (t < LENT) return;
    if (!film.noir) { film.noir = true; el.className = "on"; $(".voile").classList.add("on"); }
    if (t < VOILE) return;
    if (!film.plan) {
      C.entier();
      const h = film.h, V0 = VOEU[h], eq = equipes(), w = eq.find(([x]) => x === h)?.[1] ?? [], perdants = eq.filter(([x]) => x !== h).map(([, bs]) => bs[0]);
      const pl = PERD.slice(3 - Math.min(3, perdants.length)), c = suite([V0.fin], 0.4), dc = c[0][1] + 0.5; // one line per loser, the untranslatable always there
      let tm = 0.3; const moans = perdants.slice(0, 3).map((b, i) => { const D = [b, tm, pl[i]]; tm += pl[i].duree + 0.15; return D; });
      film.eq = eq; film.fx = effet(h);
      film.plan = [
        { d: dc, cam: (ts) => orbite(ANGLE[h] + 0.2 + ts * 0.06, 16, 9 + ts * 0.3, 1.5), carton: c },
        ...(w[0] ? [{ d: 0.3 + V0.gagne.duree + 0.2, h, cam: (ts) => gros(h, R_GAGNE, ts, 5.2), dit: [[w[0], 0.3, V0.gagne]] }] : []),
        ...(moans.length ? [{ d: tm + 0.1, cam: (ts) => orbite(ANGLE[h] + 0.2 + ts * 0.06, 12.5, 12 - ts * 0.25, 0.8), dit: moans }] : []),
        ...(moans.length ? [{ d: lire(PERD_CARTON) + 0.6, cam: (ts) => orbite(ANGLE[h] + 0.2 + (tm + 0.1 + ts) * 0.06, 12.5, 12 - (tm + 0.1 + ts) * 0.25, 0.8), carton: suite([PERD_CARTON], 0.15) }] : []),
      ];
      el.className = "on cadre"; document.body.classList.add("cine");
      $(".voile").classList.remove("on");
      if (document.pointerLockElement) document.exitPointerLock();
    }
    const tp = t - VOILE;
    let k = 0, t0 = 0; while (k < film.plan.length && tp >= t0 + film.plan[k].d) t0 += film.plan[k++].d;
    if (k >= film.plan.length) return passer();
    const shot = film.plan[k], ts = tp - t0;
    if (k !== film.k) { film.k = k; coupe(); }
    film.fx.tick(dt);
    shot.cam(ts);
    scene(film.eq, ts, shot, film.h);
    dialogue(shot.dit ?? [], ts); carton(shot.carton ?? [], ts); suivre();
    C.held.visible = false;
  };

  const arret = () => { // stops whatever plays, nothing called back
    if (!film) return;
    film.fx?.stop(); film = null;
    bulles.clear(); el.querySelectorAll(".bulle").forEach((d) => d.remove());
    rend(); carton([], 0); titre.classList.remove("on"); $(".voile").classList.remove("on");
    el.className = ""; document.body.classList.remove("cine", "cine-sepia");
  };
  const passer = () => { if (film?.kind === "fete") { const f = film.fin; arret(); f(); } }; // the end skipped (Espace) or over; the intro is skipped by the game (its compte, for everyone)
  return {
    intro, fete, passer, arret,
    tick: () => (film?.kind === "intro" ? tickIntro() : film?.kind === "fete" ? tickFete() : null),
    on: () => !!film,
    fin: () => film?.kind === "fete",
    vitesse: () => (film?.kind === "fete" && performance.now() - film.debut < LENT * 1000 ? 0.3 : 1), // the last blow in slow motion
    cible: () => (film && (film.kind === "fete" ? film.plan : film.plan[film.k] && !film.plan[film.k].plonge) ? { x: 0, z: 0 } : null), // the shadows follow the stage, not the walker
  };
};
