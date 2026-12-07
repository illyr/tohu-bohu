// The keys, in a panel opened by H or a small H button at the bottom right, in the room and in the game (user 02/12: the « Clic pour jouer » box gone; 2026-11-30: no key written on the HUD).
export const KEYS = [
  ["ZQSD ou WASD", "marcher"],
  ["Espace", "sauter"],
  ["Souris", "regarder"],
  ["Clic gauche ou F, maintenu", "tir continu"],
  ["Clic droit ou E", "l'action de ton animal"],
  ["Morse : clic droit", "la lunette (zoom) ; son action est sur E"],
  ["R", "le pouvoir de ton animal, toutes les 20 s : il ne rate jamais l'ennemi visé"],
  ["V", "vue de dos ou à la première personne"],
  ["M", "toute la carte : intouchable mais immobile, 20 s au plus, puis 1 min de recharge"],
  ["Échap", "pause"],
  ["K", "suicide : une mort au hasard"],
  ["L", "abandonner la partie (avec confirmation)"],
  ["N", "volumes du son, section par section (aussi dans la room)"],
  ["P", "images par seconde et coût d'une image, sans quitter la partie"],
  ["I", "les règles du jeu, en jeu (dans la room : le bouton « Règles du jeu »)"],
  ["H", "cette aide"],
];
const DEV = [["1 à 8", "incarner un personnage"], ["0", "sans corps"], ["G", "herses et éboulis"]]; // the mock-up's own keys, off in a game from the room
const CSS = `
#coin { position: fixed; right: 14px; bottom: 14px; z-index: 45; zoom: var(--k, 1); display: flex; flex-direction: row-reverse; align-items: center; gap: 6px; }
#coin > * { order: 9; } #aide-h { order: 0; } #son-btn { order: 1; } #mode-debug { order: 2; }
.coin-btn, #jeu-btns button { height: 30px; display: flex; align-items: center; gap: 5px; padding: 0 8px; border: 1px solid #ffffff38; border-radius: 9px; background: #1c162680; backdrop-filter: blur(6px); color: #ffffffb0; font: 600 13px Fredoka, system-ui, sans-serif; text-decoration: none; cursor: pointer; opacity: 0.7; transition: opacity 0.15s; }
.coin-btn:hover, #jeu-btns button:hover, #mode-debug.on { opacity: 1; color: #fff; } #mode-debug.on { background: #ffd84acc; color: #241a2c; }
.coin-btn svg, #jeu-btns svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
.coin-btn kbd, #jeu-btns kbd { padding: 0 4px; border: 1px solid currentColor; border-radius: 4px; font: 600 11px/15px Fredoka, system-ui, sans-serif; opacity: 0.8; }
body.accueil #coin > :not(#aide-h, #son-btn) { display: none; } /* the room: only the help and the volumes */
.raccourcis-btn { pointer-events: auto; margin-top: 10px; padding: 7px 16px; border: 1px solid #ffffff2e; border-radius: 12px; background: #ffffff1f; color: #fff; font: 600 15px Fredoka, system-ui, sans-serif; cursor: pointer; }
.raccourcis-btn:hover { background: #ffffff33; }
#raccourcis > * { zoom: var(--t, 1); }
#raccourcis { position: fixed; inset: 0; z-index: 50; display: none; place-items: center; padding: 16px; background: #0007; }
#raccourcis.ouvert { display: grid; }
#raccourcis .boite { width: min(560px, 100%); padding: 18px 22px 20px; border: 1px solid #ffffff2e; border-radius: 18px; background: #1c1626e6; backdrop-filter: blur(6px); box-shadow: 0 10px 30px #0006; color: #f6f2ff; font: 600 15px/1.4 Fredoka, system-ui, sans-serif; }
#raccourcis h2 { margin: 0 0 10px; font: 30px/1 "Lilita One", sans-serif; color: #ffd84a; }
#raccourcis dl { display: grid; grid-template-columns: auto 1fr; gap: 8px 16px; margin: 0; }
#raccourcis dt { text-align: right; }
#raccourcis dt span { display: inline-block; padding: 1px 8px; border: 1px solid #ffffff40; border-radius: 6px; background: #ffffff14; }
#raccourcis dd { margin: 0; color: #c9bfdc; font-weight: 500; }
#raccourcis h3 { margin: 14px 0 8px; font-size: 13px; color: #c9bfdc; text-transform: uppercase; letter-spacing: 1px; }
#raccourcis .fermer { float: right; }
`;
// the corner buttons' icons, drawn round, in currentColor (user 04/12: « une icône Aide pour H … et la touche à côté »)
const svg = (d) => `<svg viewBox="0 0 24 24" aria-hidden="true">${d}</svg>`;
export const ICONES = {
  aide: svg(`<circle cx="12" cy="12" r="9.5"/><path d="M9.3 9.2c.3-1.6 1.5-2.5 2.9-2.4 1.6.1 2.7 1.2 2.6 2.6-.1 1.5-1.4 2-2.3 2.6-.6.4-.6 1-.6 1.6"/><circle cx="12" cy="16.9" r=".6" fill="currentColor"/>`),
  son: svg(`<path d="M4 9.5h3.2L12 5.4v13.2l-4.8-4.1H4z"/><path d="M15.6 9.2c1.4 1.5 1.4 4.1 0 5.6"/><path d="M18.2 6.6c2.9 3 2.9 7.8 0 10.8"/>`),
  drapeau: svg(`<path d="M5.5 21V4"/><path d="M5.5 4.6c3-1.6 5.5 1.3 8.6-.1 1.6-.7 3-.6 4.4.1v8.6c-1.4-.7-2.8-.8-4.4-.1-3.1 1.4-5.6-1.5-8.6.1"/>`),
  crane: svg(`<path d="M12 3.2c-4.4 0-7.6 3-7.6 7 0 2.2 1 3.9 2.6 5v2.6c0 .9.6 1.4 1.4 1.4h7.2c.8 0 1.4-.5 1.4-1.4v-2.6c1.6-1.1 2.6-2.8 2.6-5 0-4-3.2-7-7.6-7z"/><circle cx="9" cy="11" r="1.6" fill="currentColor"/><circle cx="15" cy="11" r="1.6" fill="currentColor"/><path d="M10.6 19.2v-2.4M13.4 19.2v-2.4"/>`),
  livre: svg(`<path d="M12 6.6c-2-1.5-4.6-2-7.6-1.6v13.2c3-.4 5.6.1 7.6 1.6 2-1.5 4.7-2 7.7-1.5V5.1c-3-.5-5.7 0-7.7 1.5z"/><path d="M12 6.6v13.1"/><path d="M7 9.2c1-.1 2 .1 2.8.6M14.4 9.9c.9-.5 1.8-.6 2.8-.6"/>`),
  debug: svg(`<path d="M3.5 13.5h3.4l2.2-5.8 3.6 10.4 2.6-7.2 1.5 2.6h3.7"/>`),
};
// the row at the bottom right that every corner button joins (help, volumes, debug, give up, suicide)
export const coin = () => document.getElementById("coin") ?? document.body.appendChild(Object.assign(document.createElement("div"), { id: "coin" }));
const list = (rows) => `<dl>${rows.map(([k, v]) => `<dt><span>${k}</span></dt><dd>${v}</dd>`).join("")}</dl>`;

export const helpKey = (dev = false) => { // the panel, H to open or close it (the mouse let go so « Fermer » can be clicked), the small button
  document.head.append(Object.assign(document.createElement("style"), { textContent: CSS }));
  const panel = Object.assign(document.createElement("div"), { id: "raccourcis", innerHTML: `<div class="boite"><button class="raccourcis-btn fermer">Fermer</button><h2>Raccourcis</h2>${list(KEYS)}${dev ? `<h3>Maquette</h3>${list(DEV)}` : ""}</div>` });
  const button = Object.assign(document.createElement("button"), { id: "aide-h", className: "coin-btn", innerHTML: `${ICONES.aide}<kbd>H</kbd>`, title: "Aide : les raccourcis (H)" });
  const open = (on) => { panel.classList.toggle("ouvert", on); if (on && document.pointerLockElement) document.exitPointerLock(); };
  panel.addEventListener("click", (e) => { if (e.target === panel || e.target.closest(".fermer")) open(false); }); // outside the box, or the button
  button.addEventListener("click", (e) => { e.stopPropagation(); open(true); });
  addEventListener("keydown", (e) => { if (e.code === "Escape") open(false); if (e.code === "KeyH" && !e.repeat) open(!panel.classList.contains("ouvert")); if (e.code === "KeyP" && !e.repeat && !dev && !document.body.classList.contains("accueil")) swap.click(); }); // P in game only, not in the room (user 02/12)
  const swap = dev ? Object.assign(document.createElement("a"), { id: "mode-debug", className: "coin-btn", href: "monde.html", textContent: "Room", title: "Quitter le mode debug, retour à la room" })
    : Object.assign(document.createElement("button"), { id: "mode-debug", className: "coin-btn", innerHTML: `${ICONES.debug}Debug<kbd>P</kbd>`, title: "Les images par seconde par-dessus la partie, sans la quitter (P) ; encore une fois : fermé", onclick: (e) => { e.currentTarget.classList.toggle("on"); e.currentTarget.blur(); dispatchEvent(new Event("tohu-debug")); } }); // user 02/12: a way to the debug next to H, without leaving the game
  document.body.append(panel); coin().append(button, swap);
};
