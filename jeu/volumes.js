// Les volumes du son, réglés par le joueur (user 04/12 : « des options en jeu pour régler les différents sons, séparer bien les sections »).
// Comme dans les jeux du commerce, chaque curseur part de 100 % : le mélange par défaut est déjà fait dans BASE, le joueur ne fait que baisser ou monter.
// BASE suit les repères du métier (Audiokinetic, Sony ASWG, Unity ; mesuré 04/12 en dB momentanés) : les voix au-dessus (≈ −21 dB),
// les effets juste en dessous (≈ −22), les bêtes autour de la musique (≈ −27), la musique en fond (≈ −27,5 LUFS : −3 dB le 04/12, « la musique doit baisser un peu », puis +2,5 dB, « j'entends plus la musique en jeu »), l'ambiance tout au fond (≈ −31).
import { ICONES, coin } from "./raccourcis.js";

export const BASE = { general: 0.8, musique: 0.28, voix: 1, effets: 0.9, monde: 1, ambiance: 0.6, interface: 0.8 };
export const SECTIONS = [ // [clé, nom, ce qu'il règle, l'événement qu'on écoute pour essayer]
  ["general", "Général", "tout le son du jeu", null],
  ["musique", "Musique", "les thèmes des régions", null],
  ["voix", "Voix", "les cris et les « aïe » des héros", "cri.Lapin"],
  ["effets", "Effets", "tirs, impacts, morts, actions E, pas", "tir.Morse"],
  ["monde", "Bêtes du monde", "oiseaux, écureuils, chats, abeilles…", "pigeon"],
  ["ambiance", "Ambiances", "le vent, l'eau, le dieu qui ronfle", null],
  ["interface", "Interface et annonces", "3 2 1, captures, victoire, boutons", "go"],
];
const CLE = "tohu-volumes";
// la taille du texte, dans la room et en jeu (user 06/12 : « une option "Taille des polices dans la room et dans le jeu" ») : --t le facteur du joueur, --e l'écran (les cartes), --k le texte du HUD (--e × --t)
export const TEXTES = [["Petite", 0.85], ["Normale", 1], ["Grande", 1.2], ["Très grande", 1.4]];
export const texte = () => { let f = 1; try { f = +localStorage.getItem("tohu-texte") || 1; } catch {} return TEXTES.some(([, v]) => v === f) ? f : 1; };
export const echelle = () => { const f = texte(), e = Math.min(2.2, Math.max(1, innerHeight / 800)), r = document.documentElement.style; r.setProperty("--t", f); r.setProperty("--e", e.toFixed(3)); r.setProperty("--k", (e * f).toFixed(3)); dispatchEvent(new Event("tohu-echelle")); };
export const lire = () => { let v = {}; try { v = JSON.parse(localStorage.getItem(CLE) ?? "{}") ?? {}; } catch {} return Object.fromEntries(SECTIONS.map(([k]) => [k, Number.isFinite(v[k]) ? Math.max(0, Math.min(100, v[k])) : 100])); };
const ecrire = (v) => { try { localStorage.setItem(CLE, JSON.stringify(v)); } catch {} };
// un curseur en % → un gain : au carré, pour que la moitié du curseur sonne à peu près « moitié moins fort » (−12 dB)
export const gains = (v) => Object.fromEntries(SECTIONS.map(([k]) => [k, BASE[k] * (v[k] / 100) ** 2]));
const appliquer = (v, sons, musique) => {
  const g = gains(v);
  sons.regle({ volume: g.general, bus: { voix: g.voix, effets: g.effets, monde: g.monde, ambiance: g.ambiance, interface: g.interface } });
  musique.regle({ volume: g.musique * g.general }); // la musique a son propre contexte : le général s'y applique ici
};

const CSS = `
#volumes .boite { zoom: var(--t, 1); }
#volumes h3 { margin: 16px 0 4px; font: 22px/1 "Lilita One", sans-serif; color: #ffd84a; }
#volumes .tailles { display: flex; flex-wrap: wrap; gap: 6px; padding: 8px 0; }
#volumes .tailles button { padding: 5px 12px; border: 1px solid #ffffff2e; border-radius: 12px; background: #ffffff14; color: #fff; font: 600 calc(14px * var(--f)) Fredoka, system-ui, sans-serif; cursor: pointer; }
#volumes .tailles button.on { border-color: #ffd84a; background: #ffd84a33; }
#volumes { position: fixed; inset: 0; z-index: 60; display: none; place-items: center; padding: 16px; background: #0007; }
#volumes.ouvert { display: grid; }
#volumes .boite { width: min(520px, 100%); max-height: 100%; overflow: auto; padding: 18px 22px 20px; border: 1px solid #ffffff2e; border-radius: 18px; background: #1c1626e6; backdrop-filter: blur(6px); box-shadow: 0 10px 30px #0006; color: #f6f2ff; font: 600 15px/1.4 Fredoka, system-ui, sans-serif; }
#volumes h2 { margin: 0 0 12px; font: 30px/1 "Lilita One", sans-serif; color: #ffd84a; }
#volumes .ligne { display: grid; grid-template-columns: 1fr 150px 44px 30px; align-items: center; gap: 4px 10px; padding: 9px 0; border-top: 1px solid #ffffff1a; }
#volumes .ligne.general { border-top: 0; padding-bottom: 14px; }
#volumes .ligne.general + .ligne { border-top: 1px solid #ffffff40; }
#volumes .ligne small { display: block; color: #c9bfdc; font-weight: 500; font-size: 12.5px; }
#volumes input[type=range] { width: 100%; accent-color: #ffd84a; }
#volumes output { text-align: right; font-variant-numeric: tabular-nums; color: #c9bfdc; }
#volumes .essai { width: 30px; height: 26px; padding: 0; border: 1px solid #ffffff2e; border-radius: 8px; background: #ffffff14; color: #fff; cursor: pointer; }
#volumes .bas { display: flex; justify-content: space-between; margin-top: 14px; }
#volumes .bas button { padding: 7px 16px; border: 1px solid #ffffff2e; border-radius: 12px; background: #ffffff1f; color: #fff; font: 600 15px Fredoka, system-ui, sans-serif; cursor: pointer; }
#volumes .bas button:hover, #volumes .essai:hover { background: #ffffff33; }
`;

// le bouton du son à côté de H, dans la room et en jeu, et son panneau : une ligne par section
export const reglagesSon = ({ sons, musique }) => {
  echelle(); addEventListener("resize", echelle);
  let v = lire();
  appliquer(v, sons, musique);
  document.head.append(Object.assign(document.createElement("style"), { textContent: CSS }));
  const ligne = ([k, nom, quoi, essai]) => `<label class="ligne ${k}"><span>${nom}<small>${quoi}</small></span><input type="range" min="0" max="100" step="5" data-k="${k}"><output data-k="${k}"></output>${essai ? `<button type="button" class="essai" data-ev="${essai}" title="Écouter">▶</button>` : "<span></span>"}</label>`;
  const panel = Object.assign(document.createElement("div"), { id: "volumes", innerHTML: `<div class="boite"><h2>Son et texte</h2>${SECTIONS.map(ligne).join("")}<h3>Texte</h3><div class="tailles">${TEXTES.map(([n, f]) => `<button type="button" data-f="${f}" style="--f:${f}">${n}</button>`).join("")}</div><div class="bas"><button type="button" class="defaut">Par défaut</button><button type="button" class="fermer">Fermer</button></div></div>` });
  const montre = () => {
    panel.querySelectorAll(".tailles button").forEach((b) => b.classList.toggle("on", +b.dataset.f === texte()));
    panel.querySelectorAll("input").forEach((i) => { i.value = v[i.dataset.k]; panel.querySelector(`output[data-k=${i.dataset.k}]`).textContent = `${v[i.dataset.k]} %`; });
  };
  const ouvre = (on) => { panel.classList.toggle("ouvert", on); if (on) { montre(); if (document.pointerLockElement) document.exitPointerLock(); } };
  panel.addEventListener("input", (e) => { const k = e.target.dataset.k; if (!k) return; v = { ...v, [k]: +e.target.value }; ecrire(v); appliquer(v, sons, musique); montre(); });
  panel.addEventListener("click", (e) => {
    if (e.target === panel || e.target.closest(".fermer")) ouvre(false);
    else if (e.target.closest(".defaut")) { v = Object.fromEntries(SECTIONS.map(([k]) => [k, 100])); ecrire(v); appliquer(v, sons, musique); montre(); }
    else if (e.target.closest(".tailles button")) { try { localStorage.setItem("tohu-texte", e.target.closest("button").dataset.f); } catch {} echelle(); montre(); }
    else if (e.target.closest(".essai")) sons.joue(e.target.closest(".essai").dataset.ev, null, { ecart: 0 });
  });
  addEventListener("keydown", (e) => { if (e.code === "Escape") ouvre(false); if (e.code === "KeyN" && !e.repeat && !(e.target instanceof HTMLInputElement && e.target.type !== "range")) ouvre(!panel.classList.contains("ouvert")); }); // N : dans la room aussi (user 04/12)
  const btn = Object.assign(document.createElement("button"), { id: "son-btn", className: "coin-btn", innerHTML: `${ICONES.son}<kbd>N</kbd>`, title: "Son et taille du texte (N)" });
  btn.addEventListener("click", (e) => { e.stopPropagation(); ouvre(true); });
  document.body.append(panel); coin().append(btn);
};
