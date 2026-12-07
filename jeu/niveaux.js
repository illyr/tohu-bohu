// The bots' levels (user 02/12: « les bots sont trop durs -> faudrait des niveaux de difficulté »): Difficile is the bots as they were.
// sight: how far it picks a fight (m); slow: its reload, times the player's; off: its throw's spread (rad, ±half); act: its E action's wait, times the species'; react: how long it takes to throw at a foe it just saw (s)
export const NIVEAUX = {
  facile: { nom: "Facile", sight: 20, slow: 3.5, off: 0.5, act: 3, react: 1.2 },
  normal: { nom: "Normal", sight: 28, slow: 2.4, off: 0.3, act: 1.8, react: 0.7 },
  difficile: { nom: "Difficile", sight: 35, slow: 1.6, off: 0.15, act: 1, react: 0 },
};
const KEY = "disc-arena-niveau";
// the room's choice (?niveau=), else this browser's last, else Normal
export const niveauLu = (asked) => { let k = asked?.get("niveau"); try { k ??= localStorage.getItem(KEY); } catch {} return NIVEAUX[k] ? k : "normal"; };
export const niveauGarde = (k) => { try { localStorage.setItem(KEY, k); } catch {} };
// three buttons, the chosen one lit; pick(k) on a click
export const niveauBoutons = (k, pick) => {
  const el = Object.assign(document.createElement("div"), { className: "niveaux" });
  el.innerHTML = `<span>Bots</span>${Object.entries(NIVEAUX).map(([n, v]) => `<button data-niveau="${n}" class="${n === k ? "on" : ""}">${v.nom}</button>`).join("")}`;
  el.addEventListener("click", (e) => { const b = e.target.closest("[data-niveau]"); if (!b) return; el.querySelectorAll("button").forEach((o) => o.classList.toggle("on", o === b)); pick(b.dataset.niveau); });
  return el;
};
export const NIVEAUX_CSS = `.niveaux { pointer-events: auto; display: flex; gap: 6px; align-items: center; justify-content: center; margin-top: 10px; font: 600 14px Fredoka, system-ui, sans-serif; color: #fff; }
.niveaux span { opacity: 0.75; margin-right: 4px; }
.niveaux button { padding: 5px 12px; border: 1px solid #ffffff2e; border-radius: 10px; background: #ffffff14; color: #fff; font: inherit; cursor: pointer; }
.niveaux button:hover { background: #ffffff2e; }
.niveaux button.on { background: #ffd84a; border-color: #ffd84a; color: #2a1e3a; }`;
