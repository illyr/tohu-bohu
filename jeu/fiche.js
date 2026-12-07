// A character's sheet, opened over the room (accueil.js) or alone (fiche.html?n=Morse): ouvrir(root, name, retour) fills root, gives back its closer. the body turning in 3D, its numbers, its two weapons each played in a little animation seen from above,
// its strengths and weaknesses (from its build, its matter and its weapon) and its territory on the map.
import * as THREE from "three";
import { SPECIES, build, pose } from "./especes.js";
import { portraits, portrait } from "./portraits.js";
import { CARDS, drawWorld } from "./plan-monde.js";
import { HOME, nom } from "./carte.js";
import { heros } from "./heros.js";

const pics = portraits(), all = SPECIES.map((s) => ({ s, b: build(s) })); // built once: every sheet after the first opens at once (user 02/12)
const KIND = { pierce: ["perçant", "#e8e0d0"], cut: ["tranchant", "#ffd890"], melt: ["brûlant", "#ffa040"], freeze: ["glaçant", "#9adcf0"], blunt: ["contondant", "#c8b8a0"] };
const MATTER = { freeze: "le froid", melt: "le feu et l'acide", pierce: "les piquants et les éclats", cut: "les lames", blunt: "les coups (pierres, charges)" };
const by = (f) => Object.fromEntries(Object.entries(HOME).map(([h, z]) => [h, nom(z, f)])), THE = by("le"), IN = Object.fromEntries(Object.entries(by("au")).map(([h, t]) => [h, t[0].toUpperCase() + t.slice(1)]));
const TEAM = by("du"), AWAY = { Froid: "Désert", Désert: "Froid", Montagne: "Campagne", Campagne: "Montagne" };
const LAND = {
  Froid: { monument: "Le Géant de neige", sol: "La banquise glisse (on file plus vite, on tourne mal), la poudreuse du plateau ralentit", dangers: "Les trous dans la glace et l'eau glacée, les glaçons qui tombent, l'avalanche" },
  Désert: { monument: "La Tour", sol: "Les dunes molles ralentissent ; les mesas ne se gagnent que par leur tremplin", dangers: "La lave, et sa crue qui monte d'un coup" },
  Montagne: { monument: "Le Pic", sol: "Des corniches en étages, reliées par des tremplins", dangers: "Le vide au bord des corniches, l'éboulement" },
  Campagne: { monument: "Le Grand Arbre", sol: "Prés et chemins ; on patauge (plus lent) dans les canaux et le gué", dangers: "Le torrent, la crue du fleuve, les ponts de corde qu'un tir peut couper" },
};
const fr = (n, d = 1) => n.toLocaleString("fr-FR", { maximumFractionDigits: d });
// the plinth (user 02/12: the 8-sided cylinder « grossier … polygonal »): a smooth turned cushion, top lip rounded, flank flaring out, its outline a little uneven (hand-made, not ruled)
const socle = () => {
  const P = [new THREE.Vector2(0, -0.2), new THREE.Vector2(0.99, -0.2), new THREE.Vector2(1.03, -0.185), new THREE.Vector2(1.04, -0.16)];
  for (let k = 0; k <= 8; k++) { const a = (k / 8) * (Math.PI / 2); P.push(new THREE.Vector2(0.86 + 0.1 * Math.cos(a) + 0.06 * (1 - k / 8) ** 2, -0.1 + 0.1 * Math.sin(a))); } // flank up into the rounded lip
  P.push(new THREE.Vector2(0.6, 0.004), new THREE.Vector2(0, 0.006));
  const g = new THREE.LatheGeometry(P, 128), v = g.attributes.position;
  for (let i = 0; i < v.count; i++) { const x = v.getX(i), z = v.getZ(i), a = Math.atan2(z, x), w = 1 + 0.022 * Math.sin(3 * a + 0.7) + 0.013 * Math.sin(5 * a + 2.1) + 0.008 * Math.sin(8 * a + 4); v.setXYZ(i, x * w, v.getY(i), z * w); }
  return g; // the lathe's own normals kept: the 2 % wobble barely tilts them, and no seam line
};
// the turning body's stage: one renderer for every sheet, its hero shader built once
let STAGE = null;
const stage = () => STAGE ??= (() => {
  const cv = document.createElement("canvas"), r = new THREE.WebGLRenderer({ canvas: cv, antialias: true, alpha: true }), scene = new THREE.Scene(), cam = new THREE.PerspectiveCamera(26, 420 / 520, 0.1, 50);
  r.setSize(840, 1040, false);
  const tint = new THREE.DirectionalLight(0xffffff, 3);
  scene.add(new THREE.HemisphereLight(0xffffff, 0x6a5a80, 2), new THREE.DirectionalLight(0xffffff, 2.4).translateX(2).translateY(4).translateZ(4), tint.translateX(-3).translateY(2).translateZ(-3));
  const ped = new THREE.Mesh(socle(), new THREE.MeshStandardMaterial({ roughness: 0.6 }));
  const glow = new THREE.Mesh(new THREE.RingGeometry(1.08, 1.3, 48).rotateX(-Math.PI / 2).translate(0, -0.19, 0), new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.6 }));
  scene.add(ped, glow);
  scene.fog = new THREE.Fog(0, 1e4, 2e4);
  return { cv, r, scene, cam, ped, glow, tint, hz: heros(r, window.heroes?.load), SUN: new THREE.Vector3(2, 4, 4).normalize() }; // the body in the smooth look (heros.js), the old one shown till its shader is built
})();
export const CSS = `
#fiche > * { zoom: var(--t, 1); } /* the player's text size (volumes.js) */
#fiche { background: radial-gradient(ellipse at 25% 10%, color-mix(in srgb, var(--hue) 45%, #3a2f58) 0%, #3a2f58 50%, #1d1730 100%); color: var(--ink); font: 600 16px/1.4 Fredoka, system-ui, sans-serif; -webkit-font-smoothing: antialiased; padding: 22px 16px 40px; position: fixed; inset: 0; z-index: 60; overflow: auto; box-sizing: border-box; --glass: #1c1626a8; --edge: #ffffff2e; --ink: #f6f2ff; --dim: #c9bfdc; --gold: #ffd84a; }
#fiche main { max-width: 1180px; margin: 0 auto; display: grid; grid-template-columns: 420px 1fr; gap: 18px; align-items: start; }
@media (max-width: 920px) { #fiche main { grid-template-columns: 1fr; } }
#fiche .box { background: var(--glass); backdrop-filter: blur(6px); border: 1px solid var(--edge); border-radius: 18px; box-shadow: 0 8px 28px #0004; }
#fiche header { grid-column: 1 / -1; display: flex; flex-wrap: wrap; align-items: end; justify-content: space-between; gap: 10px; }
#fiche h1 { margin: 0; font: 600 66px/0.95 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; color: #fff; text-shadow: 0 2px 14px #0008, 0 0 30px color-mix(in srgb, var(--hue) 60%, transparent); }
#fiche h1 small { display: block; margin-top: 16px; font: 600 17px Fredoka, sans-serif; color: var(--dim); -webkit-text-stroke: 0; text-shadow: none; letter-spacing: 0.5px; }
#fiche header button { font: 600 15px Fredoka, sans-serif; color: #fff; border: 1px solid var(--edge); border-radius: 12px; background: #ffffff1f; padding: 7px 16px; cursor: pointer; }
#fiche #scene { position: sticky; top: 12px; overflow: hidden; }
#fiche #scene canvas { display: block; width: 100%; aspect-ratio: 420 / 520; cursor: grab; }
#fiche #scene .corps { padding: 0 16px 14px; color: var(--dim); font-weight: 500; font-size: 15px; }
#fiche #scene .corps b { color: #fff; }
#fiche .col { display: grid; gap: 16px; }
#fiche section { padding: 14px 16px 16px; opacity: 0; transform: translateY(14px); animation: fiche-in 0.5s forwards; }
#fiche section:nth-child(2) { animation-delay: 0.1s; }
#fiche section:nth-child(3) { animation-delay: 0.2s; }
#fiche section:nth-child(4) { animation-delay: 0.3s; }
#fiche section:nth-child(5) { animation-delay: 0.4s; }
@keyframes fiche-in { to { opacity: 1; transform: none; } }
#fiche h2 { margin: 0 0 8px; display: flex; align-items: center; gap: 10px; font: 700 26px/1.1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 50, "INFM" 100; color: #fff; }
#fiche h2 .t { font: 600 12px Fredoka, sans-serif; letter-spacing: 1.5px; text-transform: uppercase; color: var(--dim); padding: 2px 10px; border: 1px solid var(--edge); border-radius: 10px; }
#fiche h2 .k { font: 600 13px Fredoka, sans-serif; padding: 2px 10px; border-radius: 10px; background: var(--kind); color: #1d1730; }
#fiche p { margin: 0 0 10px; font-weight: 500; color: var(--dim); }
#fiche .demo { display: block; width: 100%; aspect-ratio: 560 / 220; border-radius: 14px; background: radial-gradient(ellipse at 50% 60%, #ffffff12, #0000 70%), #00000030; border: 1px solid #ffffff1a; }
#fiche .traits { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 10px; }
#fiche .traits span { padding: 3px 10px; border-radius: 10px; background: #ffffff14; border: 1px solid #ffffff22; font-size: 13px; font-weight: 500; }
#fiche .stats { display: grid; grid-template-columns: auto 1fr auto; gap: 8px 12px; align-items: center; }
#fiche .stats span { color: var(--dim); font-size: 14px; }
#fiche .stats .bar { height: 12px; border-radius: 6px; background: #ffffff14; overflow: hidden; }
#fiche .stats .bar i { display: block; height: 100%; width: 0; border-radius: 6px; background: linear-gradient(90deg, color-mix(in srgb, var(--hue) 70%, #fff), var(--hue)); transition: width 1.1s cubic-bezier(0.2, 0.8, 0.2, 1); }
#fiche .stats b { font-size: 15px; min-width: 70px; text-align: right; }
#fiche .fw { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
@media (max-width: 600px) { #fiche .fw { grid-template-columns: 1fr; } }
#fiche .fw ul { margin: 0; padding: 0; list-style: none; display: grid; gap: 6px; }
#fiche .fw li { padding: 6px 10px; border-radius: 10px; font-size: 14px; font-weight: 500; opacity: 0; animation: fiche-in 0.4s forwards; }
#fiche .fw .plus li { background: #5ce05c1f; border: 1px solid #5ce05c55; }
#fiche .fw .moins li { background: #ff5a4a1f; border: 1px solid #ff5a4a55; }
#fiche .fw h3 { margin: 0 0 6px; font-size: 14px; letter-spacing: 1px; text-transform: uppercase; }
#fiche .fw .plus h3 { color: #8ff08f; }
#fiche .fw .moins h3 { color: #ff9a8a; }
#fiche .terre { display: grid; grid-template-columns: 220px 1fr; gap: 14px; align-items: start; }
@media (max-width: 600px) { #fiche .terre { grid-template-columns: 1fr; } }
#fiche .terre canvas { width: 100%; aspect-ratio: 1; border-radius: 12px; border: 1px solid #ffffff4d; }
#fiche .terre dl { margin: 0; display: grid; grid-template-columns: auto 1fr; gap: 6px 12px; font-size: 14px; }
#fiche .terre dt { color: var(--dim); }
#fiche .terre dd { margin: 0; font-weight: 500; }
#fiche *, #fiche *::before { box-sizing: border-box; }
#fiche .retour { position: fixed; top: 18px; right: 24px; z-index: 2; font: 600 15px/1 Fredoka, sans-serif; letter-spacing: 0.4px; padding: 11px 20px 11px 16px; border: 1px solid #ffffff3a; border-radius: 999px; background: #140f22c0; backdrop-filter: blur(10px); color: #fff; box-shadow: 0 8px 24px #0005; cursor: pointer; transition: background 0.2s, border-color 0.2s; } /* quiet glass: the gold is kept for « Jouer » (user 02/12: « plus classe / plus épuré ») */
#fiche .retour:hover { background: #2a2042e0; border-color: #ffd84a99; }
#fiche #scene canvas { display: block; width: 100%; aspect-ratio: 420 / 520; cursor: grab; }
`;
export const prepare = () => stage(); // at the game's loading: the sheet's shader built before the room shows

export const ouvrir = (root, name, retour) => {
  const f = SPECIES.find((s) => s.card.name === name) ?? SPECIES[0], c = f.card, me = all.find((o) => o.s === f).b, B = me.build, shot = me.shot, $ = (q) => root.querySelector(q);
  let off = false;
  root.innerHTML = `<main><header><h1 id="nom"></h1><button class="retour">${retour.label}</button></header><div id="scene" class="box"><div class="corps"></div></div><div class="col"><section class="box" id="stats"></section><section class="box" id="arme"></section><section class="box" id="action"></section><section class="box" id="pouvoir"></section><section class="box" id="fw"></section><section class="box" id="terre"></section></div></main>`;
  $(".retour").onclick = retour.go;
  root.scrollTop = 0;
  const mate = SPECIES.find((s) => s.card.home === c.home && s !== f).card, foe = SPECIES.find((s) => s.card.home === AWAY[c.home]).card;
  root.style.setProperty("--hue", c.hue);

  // ---- the words
  const [wName, wText] = c.weapon.split(" : "), [aName, aText] = c.action.split(" : "), [mName, mText] = c.body.split(" : ");
  $("#nom").innerHTML = `${c.nick}<small>${c.name} · Équipe ${TEAM[c.home]} avec ${mate.nick} · gabarit ${B.name.toLowerCase()}</small>`;
  $("#scene .corps").innerHTML = `<b>${mName}</b> : ${mText}.`;
  const rate = B.rate / shot.every, dps = (shot.damage ?? 20) * B.power * (shot.count ?? 1) * rate;
  const nums = all.map(({ b }) => ({ life: b.build.life, dps: (b.shot.damage ?? 20) * b.build.power * (b.shot.count ?? 1) * (b.build.rate / b.shot.every), rate: b.build.rate / b.shot.every, speed: b.shot.speed }));
  const top = (k) => Math.max(...nums.map((n) => n[k]));
  const STATS = [["Vie", B.life, "life", `${B.life}`], ["Dégâts par seconde", dps, "dps", fr(dps, 0)], ["Cadence", rate, "rate", `${fr(rate)} tir${rate >= 2 ? "s" : ""}/s`], ["Vitesse du tir", shot.speed, "speed", `${shot.speed} m/s`]];
  $("#stats").innerHTML = `<h2>En chiffres<span class="t">sur les 8 animaux</span></h2><div class="stats">${STATS.map(([l, , , v]) => `<span>${l}</span><div class="bar"><i></i></div><b>${v}</b>`).join("")}</div>`;
  requestAnimationFrame(() => requestAnimationFrame(() => root.querySelectorAll(".stats .bar i").forEach((el, k) => (el.style.width = `${Math.max(6, (STATS[k][1] / top(STATS[k][2])) * 100)}%`))));

  const traits = [
    shot.sever && "un membre touché se brise net", shot.back && "revient dans la main", shot.area && `éclate sur ${fr(shot.area)} m : pas besoin de viser juste`, shot.lob && "en cloche : passe par-dessus les murets",
    shot.kind === "pierce" && "troue le corps : on voit au travers", shot.kind === "pierce" && "double dégâts à la tête", shot.kind === "cut" && "coupe membres et tête", shot.kind === "melt" && "brûle encore 3 s, fait fondre une jambe",
    shot.kind === "freeze" && "gèle le membre : le coup suivant le brise", shot.kind === "blunt" && "écrase", (shot.count ?? 1) > 1 && `${shot.count} à la fois, en éventail`, shot.mouth && "craché : même sans bras", shot.cuts && "coupe les ponts de corde",
  ].filter(Boolean);
  const kindChip = (k) => `<span class="k" style="--kind:${KIND[k][1]}">${KIND[k][0]}</span>`;
  $("#arme").innerHTML = `<h2>${wName.replace(/ \(.*\)/, "")}<span class="t">arme principale · clic gauche</span>${kindChip(shot.kind)}</h2><p>${wText}.</p><canvas class="demo" id="demoArme" width="1120" height="440"></canvas><div class="traits">${traits.map((t) => `<span>${t}</span>`).join("")}</div>`;
  $("#action").innerHTML = `<h2>${aName}<span class="t">action · E ou clic droit</span></h2><p>${aText}.</p><canvas class="demo" id="demoAction" width="1120" height="440"></canvas>`;
  const [pName, pText] = c.pouvoir.split(" : ");
  $("#pouvoir").innerHTML = `<h2>${pName}<span class="t">pouvoir · R, toutes les 20 s</span></h2><p>${pText}.</p><p>Il ne rate jamais l'ennemi visé, mais blesse moins les petits gabarits.</p>`; // shortcut: 20 s copied from vignette.js ARME2.every, change both

  // strengths and weaknesses: the build, the matter (resist), the weapon
  const plus = [], minus = [];
  for (const [k, v] of Object.entries(f.resist ?? {})) (v < 1 ? plus : minus).push(`${v < 1 ? "Encaisse" : "Craint"} ${MATTER[k]} : dégâts ×${fr(v, 2)}`);
  if (B.name === "Grand") { plus.push(`Beaucoup de vie (${B.life}) et frappe fort (×${fr(B.power)})`); minus.push("Grosse cible, recharge lente"); }
  if (B.name === "Petit") { plus.push("Petite cible, tire vite, passe sous ce qui arrête les grands"); minus.push(`Peu de vie (${B.life}), frappe moins fort (×${fr(B.power)})`); }
  if (B.name === "Moyen") plus.push("Équilibré : ni gros ni frêle");
  if (shot.every / B.rate > 1) minus.push(`Un tir toutes les ${fr(shot.every / B.rate)} s : ne pas rater`);
  if (shot.lob) minus.push("Tir en cloche : lent à arriver, se voit venir");
  if (shot.speed >= 40) plus.push(`Tir rapide (${shot.speed} m/s) : touche de loin`);
  plus.push(`Chez lui (${THE[c.home]}) : dégâts ×1,25, reçus ×0,8, insensible aux dangers du territoire`);
  minus.push(`${IN[AWAY[c.home]]}, le territoire d'en face : dégâts ×0,85, reçus ×1,15`);
  const li = (l) => l.map((t, k) => `<li style="animation-delay:${0.5 + k * 0.08}s">${t}</li>`).join("");
  $("#fw").innerHTML = `<h2>Forces et faiblesses</h2><div class="fw"><div class="plus"><h3>Forces</h3><ul>${li(plus)}</ul></div><div class="moins"><h3>Faiblesses</h3><ul>${li(minus)}</ul></div></div>`;
  const L = LAND[c.home];
  $("#terre").innerHTML = `<h2>Son territoire : ${THE[c.home]}</h2><div class="terre"><canvas width="660" height="660"></canvas><dl><dt>Monument</dt><dd>${L.monument} : le tenir rapporte des points et fait renaître l'équipe tout près</dd><dt>Le sol</dt><dd>${L.sol}</dd><dt>Dangers</dt><dd>${L.dangers} (sans effet sur ceux du territoire)</dd><dt>Équipe</dt><dd>${c.nick} et ${mate.nick} : jamais de dégâts entre eux</dd><dt>Départ</dt><dd>Le rond de sa couleur sur la carte</dd></dl></div>`;
  drawWorld($("#terre canvas"), { picks: [{ card: c, mine: true }, { card: mate }], pics, focus: c.home });

  // ---- the body, turning on a pedestal of its colour; drag to turn it
  {
    const { cv, r, scene, cam, ped, glow, tint, hz, SUN } = stage(), hue = new THREE.Color(c.hue);
    $("#scene").prepend(cv);
    ped.material.color.copy(hue).multiplyScalar(0.45); glow.material.color.copy(hue); tint.color.copy(hue);
    for (const o of all) o.b.g.removeFromParent();
    scene.add(me.g); me.g.rotation.set(0, 0, 0);
    const box = new THREE.Box3().setFromObject(me.g), size = box.getSize(new THREE.Vector3()), mid = box.getCenter(new THREE.Vector3()), h = Math.max(size.y, 1.1);
    const d = (h * 0.85) / Math.tan((cam.fov * Math.PI) / 360); // a little room round it: the held harpoon reaches out
    cam.position.set(0, mid.y + h * 0.25, d); cam.lookAt(0, mid.y - h * 0.05, 0);
    ped.scale.setScalar(h / 2.49); glow.scale.setScalar(h / 2.49); // the plinth sized to the framing, the same in every sheet (user 02/12: it overflowed the small ones; the walrus and the ibex, h ≈ 2.49, were right)
    let turn = 0.4, drag = null, last = performance.now(), u = 0;
    cv.onpointerdown = (e) => { drag = e.clientX; cv.setPointerCapture(e.pointerId); };
    cv.onpointermove = (e) => { if (drag !== null) { turn += (e.clientX - drag) * 0.012; drag = e.clientX; } };
    cv.onpointerup = () => (drag = null);
    const loop = (now) => {
      if (off) return;
      const dt = Math.min(0.05, (now - last) / 1000); last = now; u += dt;
      const gait = Math.max(0, Math.min(1, Math.sin(u * 0.45) * 3 - 1)); // stands, walks a moment, stands
      pose(me, u, gait);
      if (drag === null) turn += dt * 0.5;
      me.g.rotation.y = turn; ped.rotation.y = turn;
      glow.material.opacity = 0.45 + 0.2 * Math.sin(u * 2.5);
      if (hz.ready) hz.hide([me], false);
      r.render(scene, cam);
      if (hz.ready) { hz.show(); hz.draw([me], cam, scene, SUN, u); }
      requestAnimationFrame(loop);
    };
    requestAnimationFrame(loop);
  }

  // ---- the two little scenes seen from above: the hero on the left, a foe of the far territory on the right
  const imgs = {}; for (const k of [c, foe]) { const i = new Image(); i.src = portrait(k.name, "tete"); imgs[k.name] = i; } // the round faces, as the board's
  const W = 560, Y = 110, R = 26, css = (n) => `#${(n ?? 0xffffff).toString(16).padStart(6, "0")}`;
  const face = (g, card, x, y, r = R, o = {}) => {
    const img = imgs[card.name];
    g.save(); g.translate(x, y); g.rotate(o.spin ?? 0); g.scale(o.k ?? 1, o.k ?? 1);
    g.beginPath(); g.arc(0, 0, r, 0, 7); g.fillStyle = card.hue; g.fill();
    if (img.complete) { g.save(); g.clip(); g.drawImage(img, -r, -r, r * 2, r * 2); g.restore(); }
    if (o.tint) { g.beginPath(); g.arc(0, 0, r, 0, 7); g.fillStyle = o.tint; g.fill(); }
    g.beginPath(); g.arc(0, 0, r, 0, 7); g.lineWidth = 2.5; g.strokeStyle = o.ring ?? "#fff"; g.stroke();
    g.restore();
  };
  const stars = (g, x, y, t) => { for (let k = 0; k < 3; k++) { const a = t * 5 + (k * Math.PI * 2) / 3, sx = x + Math.cos(a) * 22, sy = y - R - 6 + Math.sin(a) * 7; g.fillStyle = "#ffe04a"; g.beginPath(); for (let i = 0; i < 10; i++) { const rr = i % 2 ? 2.5 : 6, b = (i * Math.PI) / 5 - Math.PI / 2; g.lineTo(sx + Math.cos(b) * rr, sy + Math.sin(b) * rr); } g.fill(); } };
  const say = (g, text, x, y, color = "#fff", size = 16) => { g.font = `600 ${size}px Fredoka, sans-serif`; g.textAlign = "center"; g.lineJoin = "round"; g.lineWidth = 4; g.strokeStyle = "#1d1730c0"; g.strokeText(text, x, y); g.fillStyle = color; g.fillText(text, x, y); };
  const ground = (g) => { g.clearRect(0, 0, W, 220); g.strokeStyle = "#ffffff10"; g.lineWidth = 1; for (let x = 20; x < W; x += 40) { g.beginPath(); g.moveTo(x, 0); g.lineTo(x, 220); g.stroke(); } for (let y = 30; y < 220; y += 40) { g.beginPath(); g.moveTo(0, y); g.lineTo(W, y); g.stroke(); } };
  const scene2d = (id, draw) => { const g = $(id).getContext("2d"); g.scale(2, 2); let last = performance.now(); const loop = (now) => { if (off) return; const dt = Math.min(0.05, (now - last) / 1000); last = now; ground(g); draw(g, dt); requestAnimationFrame(loop); }; requestAnimationFrame(loop); };

  // the weapon: shots as the species' own (shape, speed, fan, lob, boomerang), what they do on the foe (holes, cuts, burns, ice then a limb off, a shove), the damage popping up
  {
    const HX = 80, TX = 470, every = Math.max(0.14, shot.every / B.rate), v = Math.min(700, Math.max(170, shot.speed * 9)), dmg = Math.round((shot.damage ?? 20) * B.power);
    const tone = css(shot.trail ?? shot.burst), hot = css(shot.splash ?? shot.burst ?? shot.trail);
    let wait = 0.4, shots = [], pops = [], marks = [], parts = [], rings = [], push = 0, ice = 0, burn = 0, t = 0;
    const SHAPE = {
      Morse: (g) => { g.strokeStyle = "#a07850"; g.lineWidth = 3; g.beginPath(); g.moveTo(-34, 0); g.lineTo(0, 0); g.stroke(); g.fillStyle = "#9adcf0"; g.beginPath(); g.moveTo(12, 0); g.lineTo(-2, -6); g.lineTo(-2, 6); g.fill(); },
      Manchot: (g) => { g.fillStyle = "#d8f6ff"; g.beginPath(); g.moveTo(10, 0); g.lineTo(0, -3.5); g.lineTo(-8, 0); g.lineTo(0, 3.5); g.fill(); },
      Fennec: (g) => { g.strokeStyle = "#c89050"; g.lineWidth = 5; g.lineCap = "round"; g.beginPath(); g.moveTo(-10, -9); g.lineTo(0, 0); g.lineTo(-10, 9); g.stroke(); },
      Varan: (g) => { const r = g.createRadialGradient(0, 0, 1, 0, 0, 11); r.addColorStop(0, "#fff2a0"); r.addColorStop(0.5, "#ff8a30"); r.addColorStop(1, "#ff4a1000"); g.fillStyle = r; g.beginPath(); g.arc(0, 0, 11, 0, 7); g.fill(); },
      Bouquetin: (g) => { g.fillStyle = "#9a9080"; g.strokeStyle = "#5a5048"; g.lineWidth = 1.5; g.beginPath(); for (let i = 0; i < 7; i++) { const a = (i * Math.PI * 2) / 7, rr = 7 + (i % 3); g.lineTo(Math.cos(a) * rr, Math.sin(a) * rr); } g.closePath(); g.fill(); g.stroke(); },
      Chouette: (g) => { g.fillStyle = "#eef2f8"; g.beginPath(); g.ellipse(0, 0, 11, 2.6, 0, 0, 7); g.fill(); },
      Grenouille: (g) => { g.fillStyle = "#9af060"; g.beginPath(); g.arc(0, 0, 6, 0, 7); g.fill(); g.fillStyle = "#e0ffc0"; g.beginPath(); g.arc(-2, -2, 2, 0, 7); g.fill(); },
      Lapin: (g) => { g.strokeStyle = "#8a6a4a"; g.lineWidth = 2; g.beginPath(); g.moveTo(-8, 0); g.lineTo(5, 0); g.stroke(); g.fillStyle = "#fff"; g.beginPath(); g.moveTo(9, 0); g.lineTo(4, -2); g.lineTo(4, 2); g.fill(); },
    };
    const hit = (x, y) => {
      pops.push({ x: TX + (Math.random() - 0.5) * 20, y: Y - R - 8, t: 0, n: `-${dmg}` });
      if (shot.area) rings.push({ x, y, t: 0, r: shot.area * 14, c: hot });
      if (shot.kind === "pierce") { marks.push({ x: (Math.random() - 0.5) * R, y: (Math.random() - 0.5) * R, hole: true }); marks = marks.slice(-9); }
      if (shot.kind === "cut") { marks.push({ x: (Math.random() - 0.5) * R, y: (Math.random() - 0.5) * R, a: Math.random() * 3 }); marks = marks.slice(-6); if (Math.random() < 0.25) parts.push({ x: TX, y: Y, vx: 90 + Math.random() * 60, vy: -80 - Math.random() * 60, a: 0, t: 0, c: foe.hue }); }
      if (shot.kind === "melt") burn = 1.2;
      if (shot.kind === "freeze") { ice = 1; parts.push({ x: TX + 10, y: Y, vx: 120, vy: -140, a: 0, t: 0, c: "#bfefff", big: true }); pops.push({ x: TX, y: Y + R + 22, t: 0, n: "Membre brisé !", c: "#bfefff" }); }
      if (shot.kind === "blunt") push = 1;
    };
    scene2d("#demoArme", (g, dt) => {
      t += dt;
      if ((wait -= dt) <= 0) {
        wait = every;
        const n = shot.count ?? 1;
        for (let k = 0; k < n; k++) shots.push({ x: HX + R, y: Y, d: n > 1 ? (k - (n - 1) / 2) * 0.08 * 6 : 0, t: 0, dur: (TX - HX) / v, spin: 0 });
      }
      // the foe: pushed by stones, iced by the harpoon, burning under acid or fire
      push = Math.max(0, push - dt * 2.5); ice = Math.max(0, ice - dt * 0.8); burn = Math.max(0, burn - dt);
      for (const m of rings) { m.t += dt; g.beginPath(); g.arc(m.x, m.y, m.r * Math.min(1, m.t * 4), 0, 7); g.strokeStyle = m.c; g.globalAlpha = Math.max(0, 1 - m.t * 1.5); g.lineWidth = 3; g.stroke(); g.globalAlpha = 1; }
      rings = rings.filter((m) => m.t < 0.7);
      const fx = TX + Math.sin(push * Math.PI) * 14;
      face(g, foe, fx, Y, R, { tint: ice > 0 ? `rgba(160,230,255,${0.55 * ice})` : burn > 0 ? `rgba(${shot.trail === 0x9af060 ? "120,230,60" : "255,120,30"},${0.4 * burn})` : null, ring: "#ff9a8a" });
      if (burn > 0) for (let k = 0; k < 4; k++) { const a = t * 3 + k * 1.6; g.fillStyle = hot; g.globalAlpha = burn * 0.8; g.beginPath(); g.arc(fx + Math.cos(a) * 14, Y + 12 + ((t * 30 + k * 7) % 18), 2.5, 0, 7); g.fill(); g.globalAlpha = 1; }
      for (const m of marks) { if (m.hole) { g.fillStyle = "#1d1730"; g.beginPath(); g.arc(fx + m.x, Y + m.y, 2.6, 0, 7); g.fill(); g.fillStyle = "#ffffff50"; g.beginPath(); g.arc(fx + m.x + 0.6, Y + m.y + 0.6, 1, 0, 7); g.fill(); } else { g.save(); g.translate(fx + m.x, Y + m.y); g.rotate(m.a); g.strokeStyle = "#a01830"; g.lineWidth = 2.5; g.beginPath(); g.moveTo(-6, 0); g.lineTo(6, 0); g.stroke(); g.restore(); } }
      face(g, c, HX, Y, R, { ring: "#ffd84a" });
      for (const s of shots) {
        s.t += dt; const p = Math.min(1, s.t / (shot.back ? s.dur * 2.2 : s.dur));
        let x, y, lift = 0, ang = s.d;
        if (shot.back) { x = HX + (TX - HX) * Math.sin(Math.PI * p); y = Y - 46 * Math.sin(2 * Math.PI * p); s.spin += dt * 22; ang = s.spin; if (p >= 0.5 && !s.hit) { s.hit = true; hit(TX, Y); } }
        else { x = HX + R + (TX - HX - R) * p; y = Y + s.d * (x - HX); if (shot.lob) lift = Math.sin(Math.PI * p) * 50; if (shot.spin) { s.spin += dt * 12; ang = s.spin; } if (p >= 1 && !s.hit) { s.hit = true; hit(x, y); } }
        if (shot.lob) { g.fillStyle = "#0004"; g.beginPath(); g.ellipse(x, y + 4, 7, 3, 0, 0, 7); g.fill(); }
        if (shot.trail) { g.strokeStyle = tone; g.globalAlpha = 0.35; g.lineWidth = 3; g.beginPath(); g.moveTo(x - 26, y - lift + (shot.lob ? 6 : 0)); g.lineTo(x, y - lift); g.stroke(); g.globalAlpha = 1; }
        g.save(); g.translate(x, y - lift); g.rotate(ang); SHAPE[c.name](g); g.restore();
      }
      shots = shots.filter((s) => !s.hit);
      for (const q of parts) { q.t += dt; q.x += q.vx * dt; q.y += q.vy * dt; q.vy += 300 * dt; q.a += dt * 9; g.save(); g.translate(q.x, q.y); g.rotate(q.a); g.fillStyle = q.c; g.beginPath(); g.ellipse(0, 0, q.big ? 12 : 8, q.big ? 5 : 3.5, 0, 0, 7); g.fill(); g.restore(); }
      parts = parts.filter((q) => q.t < 1.2);
      for (const o of pops) { o.t += dt; g.globalAlpha = Math.max(0, 1 - o.t); say(g, o.n, o.x, o.y - o.t * 30, o.c ?? KIND[shot.kind][1], o.c ? 15 : 18); g.globalAlpha = 1; }
      pops = pops.filter((o) => o.t < 1);
      if (t > 6) { t = 0; marks = []; } // the holes and cuts heal now and then, for the loop
    });
  }

  // the action, one little play per species, 3.4 s round
  {
    const P = 3.4, ease = (a, b, p) => Math.max(0, Math.min(1, (p - a) / (b - a))), lerp = (a, b, k) => a + (b - a) * k;
    let t = 0, flames = [];
    const PLAY = {
      Morse: (g, p) => { const hx = 230, tx = 300; for (let k = 0; k < 3; k++) { const q = ease(0.15 + k * 0.08, 0.55 + k * 0.08, p); if (q > 0 && q < 1) { g.beginPath(); g.arc(hx, Y, 20 + q * 110, 0, 7); g.strokeStyle = `rgba(191,232,255,${1 - q})`; g.lineWidth = 4; g.stroke(); } } const s = ease(0.25, 0.3, p) && p < 0.9; face(g, foe, tx + (s ? 10 : 0), Y); face(g, c, hx, Y, R, { k: 1 + 0.12 * Math.sin(Math.min(1, ease(0.12, 0.3, p)) * Math.PI), ring: "#ffd84a" }); if (s) { stars(g, tx + 10, Y, t); say(g, "Étourdi 2 s", tx + 10, Y + R + 22); } },
      Manchot: (g, p) => { const q = ease(0.12, 0.5, p), hx = lerp(70, 470, q); if (q > 0 && q < 1) for (let k = 1; k < 6; k++) { g.strokeStyle = `rgba(216,246,255,${0.5 - k * 0.08})`; g.lineWidth = 3; g.beginPath(); g.moveTo(hx - k * 16 - 20, Y - 12 + k * 4); g.lineTo(hx - k * 16, Y - 12 + k * 4); g.stroke(); } const hitp = ease(0.32, 0.6, p), fx = 290 + hitp * 180, fy = Y - Math.sin(hitp * Math.PI) * 50; face(g, foe, fx, fy, R, { spin: hitp * 6 }); if (p > 0.6 && p < 0.95) stars(g, fx, fy, t); face(g, c, hx, Y, R, { spin: Math.PI / 2 * Math.min(1, q * 8), ring: "#ffd84a" }); if (p > 0.6 && p < 0.95) say(g, "Renversé !", fx, fy + R + 22); },
      Fennec: (g, p) => { const tx = 400 + Math.sin(t) * 6, open = ease(0.3, 0.4, p) * (1 - ease(0.88, 0.95, p)); if (p > 0.15 && p < 0.32) { g.strokeStyle = "#ff5a4a"; g.lineWidth = 2; g.beginPath(); g.arc(tx, Y, R + 8, 0, 7); g.moveTo(tx - R - 14, Y); g.lineTo(tx + R + 14, Y); g.moveTo(tx, Y - R - 14); g.lineTo(tx, Y + R + 14); g.stroke(); } if (open) { g.fillStyle = "#2a1d12"; g.beginPath(); g.ellipse(tx, Y + 6, 40 * open, 22 * open, 0, 0, 7); g.fill(); g.strokeStyle = "#9a7a4a"; g.lineWidth = 3; g.stroke(); } face(g, foe, tx, Y + 8 * open, R, { k: 1 - 0.3 * open }); face(g, c, 110, Y, R, { ring: "#ffd84a" }); if (open > 0.9) say(g, "Coincé 2,5 s", tx, Y + R + 30); },
      Varan: (g, p) => { const q = ease(0.05, 0.45, p), hx = lerp(60, 330, q); if (p < 0.06) flames = []; if (q > 0 && q < 1 && (!flames.length || hx - flames.at(-1).x > 12)) flames.push({ x: hx - 18, t: t }); for (const f of flames) { const life = 1 - (t - f.t) / 2.4; if (life <= 0) continue; for (let k = 0; k < 3; k++) { const fl = 8 + Math.sin(t * 14 + f.x + k) * 3; g.fillStyle = ["#ff4a10", "#ff8a30", "#ffe07a"][k]; g.globalAlpha = life; g.beginPath(); g.moveTo(f.x - 7 + k * 2, Y + 8); g.quadraticCurveTo(f.x, Y + 8 - fl * (2 - k * 0.5), f.x + 7 - k * 2, Y + 8); g.fill(); g.globalAlpha = 1; } } const fy = lerp(10, 210, ease(0.35, 0.95, p)), on = Math.abs(fy - Y) < 26 && flames.some((f) => Math.abs(f.x - 200) < 14 && t - f.t < 2.4); face(g, foe, 200, fy, R, { tint: on ? "rgba(255,90,30,0.5)" : null }); if (on) say(g, "Brûlé !", 200 + 60, fy); face(g, c, hx, Y, R, { ring: "#ffd84a" }); },
      Bouquetin: (g, p) => { const q = ease(0.15, 0.32, p), hx = lerp(60, 270, q); if (q > 0 && q < 1) for (let k = 0; k < 5; k++) { g.strokeStyle = "#ffffff60"; g.lineWidth = 2; g.beginPath(); g.moveTo(hx - 40 - k * 6, Y - 18 + k * 9); g.lineTo(hx - 30, Y - 18 + k * 9); g.stroke(); } const fly = ease(0.3, 0.6, p), fx = lerp(300, 520, fly), fy = Y - Math.sin(fly * Math.PI) * 70; face(g, foe, fx, fy, R, { spin: fly * 9 }); if (p > 0.6 && p < 0.95) { stars(g, fx, fy, t); say(g, "Projeté !", fx - 30, fy + R + 22); } face(g, c, hx, Y, R, { ring: "#ffd84a" }); },
      Chouette: (g, p) => { const hx = 120, q = ease(0.15, 0.6, p); if (q > 0 && q < 1) for (let k = 0; k < 7; k++) { const x = hx + 30 + q * 300 - k * 14, s = (k - 3) * (8 + q * 22); g.strokeStyle = `rgba(255,255,255,${0.7 * (1 - q)})`; g.lineWidth = 2.5; g.beginPath(); g.arc(x - 30, Y + s * 0.2, 30 + Math.abs(s) * 0.3, -0.5, 0.5); g.stroke(); } const fx = lerp(300, 460, ease(0.3, 0.65, p)); face(g, foe, fx, Y, R); face(g, c, hx, Y, R, { k: 1 + 0.1 * Math.sin(ease(0.1, 0.3, p) * Math.PI), ring: "#ffd84a" }); if (p > 0.45 && p < 0.9) say(g, "Repoussé !", fx, Y + R + 22); },
      Grenouille: (g, p) => { const hx = 100, out = ease(0.15, 0.3, p), pull = ease(0.32, 0.6, p), fx = lerp(440, 150, pull), tip = pull > 0 ? fx : lerp(hx, 440, out); if (out > 0 && p < 0.62) { g.strokeStyle = "#ff7aa8"; g.lineWidth = 7; g.lineCap = "round"; g.beginPath(); g.moveTo(hx + 16, Y); g.lineTo(tip - 10, Y); g.stroke(); g.fillStyle = "#ff7aa8"; g.beginPath(); g.arc(tip - 10, Y, 7, 0, 7); g.fill(); } face(g, foe, fx, Y, R, { spin: pull * 0.6 }); face(g, c, hx, Y, R, { ring: "#ffd84a" }); if (p > 0.6 && p < 0.95) say(g, "Attrapé !", fx + 10, Y + R + 22); },
      Lapin: (g, p) => { const down = ease(0.1, 0.2, p), go = ease(0.2, 0.6, p), up = ease(0.6, 0.66, p), hx = lerp(80, 340, go); if (down > 0 && up < 1) { for (let k = 0; k < 6; k++) { const x = lerp(80, hx, k / 5); g.fillStyle = "#8a6a40"; g.globalAlpha = 0.25 + 0.12 * k; g.beginPath(); g.ellipse(x, Y + 6 + Math.sin(t * 20 + k) * 1.5, 13, 8, 0, 0, 7); g.fill(); } g.globalAlpha = 1; } const fly = ease(0.6, 0.85, p), fx = lerp(360, 470, fly), fy = Y - Math.sin(fly * Math.PI) * 45; face(g, foe, fx, fy, R, { spin: fly * 5 }); if (p > 0.85 && p < 0.97) { stars(g, fx, fy, t); say(g, "Renversé !", fx, fy + R + 22); } if (up > 0 && up < 1) for (let k = 0; k < 10; k++) { const a = (k / 10) * Math.PI * 2; g.fillStyle = "#a08050"; g.beginPath(); g.arc(hx + Math.cos(a) * up * 40, Y + Math.sin(a) * up * 30, 4, 0, 7); g.fill(); } if (down < 1 || up > 0) face(g, c, hx, Y, R, { k: up > 0 ? up : 1 - down, ring: "#ffd84a" }); },
    };
    scene2d("#demoAction", (g, dt) => { t += dt; PLAY[c.name](g, (t % P) / P); });
  }
  return () => { off = true; };
};
