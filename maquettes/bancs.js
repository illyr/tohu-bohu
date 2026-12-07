// The debug's benches (?debug, user 03/12: « découper le mode debug en différentes catégories … des icônes boutons en haut de l'écran qui sont des nombres … mettre de l'ordre
// dans ce mode debug pour faciliter l'évolution du jeu »; the plan in ../mode-debug.md). A test answers a question, one bench per question: 1 Jeu (does it work), 2 Visuel (is it
// beautiful), 3 Perf (is it fast), 4 Réseau (does it hold with several), 5 Textes (does it read well), 6 Équilibre (is it fair: bot duels, user 03/12), 7 Son (how does it sound: the music, user 04/12), 8 Recette (the test campaigns' scenarios, user 05/12); plus the charte (../charte.md),
// the reference they check against. Keys 1 to 8 while the mouse is free (under the pointer lock the digits still pick a species); each bench shows its own panel only. The game hands in what is its own:
// the Jeu and Perf panels, the studio's lineups, the regions' viewpoints, the network's tables.
import * as THREE from "three";
import { textes, REGLES_NOMS } from "../src/style.js";
import { defile } from "./defile.js";
import { musique } from "./musique.js";
import { sons, FAMILLES } from "./sons.js";
import { nom } from "./carte.js";
import { consoleLue } from "./rapports.js";
import { VOIX, SOURCES, voix, parler } from "./cine.js";

export const STUDIO = { x: 400, z: 0 }; // the empty studio: outside the map (±165), the fog (60–160 m) hides the world from it
const NOMS = ["Jeu", "Visuel", "Perf", "Réseau", "Textes", "Équilibre", "Son", "Recette"];
const CSS = `
#bancs { position: fixed; top: 12px; left: 50%; transform: translateX(-50%); z-index: 60; display: flex; gap: 5px; padding: 5px; border: 1px solid #ffffff2e; border-radius: 22px; background: #1c1626e0; backdrop-filter: blur(6px); font: 500 13px Fredoka, sans-serif; }
#bancs button { display: flex; align-items: center; gap: 6px; padding: 4px 12px 4px 5px; border: 1px solid #ffffff26; border-radius: 16px; background: #ffffff10; color: #fff; font: inherit; cursor: pointer; }
#bancs button b { display: grid; place-items: center; width: 22px; height: 22px; border-radius: 50%; background: #ffffff22; font: 15px/1 "Lilita One", sans-serif; }
#bancs button i.err { min-width: 18px; padding: 0 5px; border-radius: 9px; background: #ff5a5a; color: #fff; font: 600 11px/18px Fredoka, sans-serif; font-style: normal; text-align: center; } #bancs button i.err:empty { display: none; }
.banc .scn { display: grid; grid-template-columns: 16px 1fr auto; gap: 2px 6px; align-items: center; margin-top: 2px; } .banc .scn .ok { color: #8fe08f; } .banc .scn .ko { color: #ff9a8a; } .banc .scn small { color: #c9bfdc; }
#bancs button:hover { background: #ffffff24; } #bancs button.on { background: #ffd84a; color: #241a2c; } #bancs button.on b { background: #241a2c22; }
.banc { position: fixed; right: 16px; bottom: 16px; z-index: 50; width: 330px; max-height: calc(100vh - 80px); overflow: auto; padding: 12px 14px; border: 1px solid #ffffff2e; border-radius: 18px; background: #1c1626e0; backdrop-filter: blur(6px); color: #fff; font: 500 13px Fredoka, sans-serif; }
.banc > b { font: 22px/1 "Lilita One", sans-serif; color: #ffd84a; } .banc h4 { margin: 10px 0 5px; font: 600 12px Fredoka, sans-serif; color: #c9bfdc; text-transform: uppercase; letter-spacing: 0.05em; }
.banc .row { display: flex; flex-wrap: wrap; gap: 4px; } .banc button, .banc-grand button { padding: 3px 9px; border: 1px solid #ffffff40; border-radius: 12px; background: #ffffff12; color: #fff; font: inherit; cursor: pointer; }
.banc button:hover, .banc-grand button:hover { background: #ffffff26; } .banc button.on { background: #ffd84a; color: #241a2c; } .banc button:disabled { opacity: 0.4; cursor: default; } .banc label { display: flex; align-items: center; gap: 6px; margin-top: 4px; cursor: pointer; }
.banc .dim, .banc-grand .dim { color: #c9bfdc; font-size: 12px; } .banc input[type=range] { flex: 1; } .banc a { color: #ffd84a; }
.banc .barre { display: flex; height: 22px; margin-top: 6px; border-radius: 6px; overflow: hidden; } .banc .barre i { display: block; height: 100%; }
.banc .rep { display: grid; grid-template-columns: 14px 1fr auto; gap: 3px 6px; align-items: center; margin-top: 6px; font-size: 12px; } .banc .rep i { width: 12px; height: 12px; border-radius: 4px; }
.banc-grand { position: fixed; top: 64px; left: 16px; right: 362px; z-index: 55; max-height: calc(100vh - 90px); overflow: auto; padding: 14px 18px; border: 1px solid #ffffff2e; border-radius: 18px; background: #1c1626f2; color: #fff; font: 500 13px/1.45 Fredoka, sans-serif; }
.banc-grand:empty { display: none; } .banc-grand table { border-collapse: collapse; margin: 6px 0; } .banc-grand td, .banc-grand th { padding: 3px 8px; border-bottom: 1px solid #ffffff1c; text-align: left; vertical-align: top; }
.banc-grand h1, .banc-grand h2 { font: 24px "Shantell Sans", sans-serif; color: #ffd84a; margin: 12px 0 4px; } .banc-grand h2 { font-size: 19px; } .banc-grand h3 { margin: 10px 0 2px; color: #c9bfdc; }
.banc-grand code { padding: 0 4px; border-radius: 4px; background: #ffffff18; } .banc-grand .x { float: right; } .banc-grand .faute { color: #ff9a8a; } .banc-grand .src { color: #c9bfdc; font-size: 11px; white-space: nowrap; }
.banc-cache, body.banc-joue #bancs, body.banc-joue .banc, body.banc-joue .banc-grand { display: none !important; }
body.banc-visuel:not(.banc-joue) #hud { display: none; }
body:not(.banc-joue) #score, body:not(.banc-joue) #droite, body:not(.banc-joue) #haut { top: 60px !important; } /* the HUD's top under the bar while the mouse is free */
#banc-photo { position: fixed; inset: 0; z-index: 4; width: 100%; height: 100%; object-fit: fill; pointer-events: none; } #banc-trait { position: fixed; top: 0; bottom: 0; z-index: 5; width: 2px; background: #ffd84a; pointer-events: none; }`;

const esc = (v) => String(v ?? "").replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const garde = (k, v) => { try { v === undefined ? localStorage.removeItem(k) : localStorage.setItem(k, v); } catch {} }, lu = (k) => { try { return localStorage.getItem(k); } catch { return null; } };

// a small Markdown for charte.md: titles, lists, tables, paragraphs, `code`, **bold**
export const markdown = (md) => {
  const inl = (s) => esc(s).replace(/`([^`]+)`/g, "<code>$1</code>").replace(/\*\*([^*]+)\*\*/g, "<b>$1</b>");
  const out = [];
  for (const bloc of md.split(/\n\s*\n/)) {
    const l = bloc.split("\n");
    if (/^#{1,3} /.test(l[0])) { const n = l[0].match(/^#+/)[0].length; out.push(`<h${n}>${inl(l[0].slice(n + 1))}</h${n}>`); if (l.length > 1) out.push(markdown(l.slice(1).join("\n"))); }
    else if (l[0].startsWith("|")) { const rows = l.filter((r) => !/^\|[-| :]+\|$/.test(r)).map((r) => r.slice(1, -1).split("|").map((c) => c.trim())); out.push(`<table><tr>${rows[0].map((c) => `<th>${inl(c)}</th>`).join("")}</tr>${rows.slice(1).map((r) => `<tr>${r.map((c) => `<td>${inl(c)}</td>`).join("")}</tr>`).join("")}</table>`); }
    else if (/^\s*- /.test(l[0])) out.push(`<ul>${bloc.split(/\n(?=- )/).map((li) => `<li>${inl(li.replace(/^- /, "").replace(/\n\s+/g, " "))}</li>`).join("")}</ul>`);
    else out.push(`<p>${inl(bloc.replace(/\n/g, " "))}</p>`);
  }
  return out.join("\n");
};

export const bancs = ({ renderer, scene, camera, rendre, view, me, isBody, jeu, perf, studio, tick, regions, reseau, gris, equilibre, quitteEquilibre }) => {
  document.head.append(Object.assign(document.createElement("style"), { textContent: CSS }));
  const canvas = renderer.domElement, grand = Object.assign(document.createElement("div"), { className: "banc-grand" });
  const bar = Object.assign(document.createElement("div"), { id: "bancs" });
  bar.innerHTML = NOMS.map((n, k) => `<button data-b="${k + 1}" title="Touche ${k + 1}"><b>${k + 1}</b>${n}${n === "Recette" ? `<i class="err" title="erreurs dans la console depuis l'ouverture"></i>` : ""}</button>`).join("") + `<button data-b="charte" title="La référence : visuel, jeu, écriture"><b>✎</b>Charte</button>`;
  const panneau = (html) => Object.assign(document.createElement("div"), { className: "banc", innerHTML: html });
  const P = { 1: () => [jeu], 3: () => [...document.querySelectorAll("#perf")] }; // the game's own panels, perf's built again on demand
  const visuel = panneau(`<b>Visuel</b><div class="dim">un sujet, puis une loupe</div>
<h4>Studio (côte à côte)</h4><div class="row"><button data-s="Héros">Les 8 héros</button><button data-s="Morts1">Morts 1 à 8</button><button data-s="Morts2">Morts 9 à 13</button></div><div class="dim legende"></div>
<label><input type="checkbox" class="tourne"> Plateau tournant</label><label><input type="checkbox" class="rejoue" checked> Rejouer les morts en boucle (sinon : figées à terre)</label>
<h4>Le monde</h4><div class="row">${regions.map(([n], k) => `<button data-r="${k}">${esc(n)}</button>`).join("")}</div>
<h4>Loupes</h4>
<label><input type="checkbox" class="gris"> Valeurs en gris</label>
<label>Monde gris, héros et tirs en couleur <input type="range" class="mgris" min="0" max="100" step="5" value="${Math.round(gris.lu() * 100)}"></label>
<label><input type="checkbox" class="rep"> Répétitions (même pièce = même couleur)</label><div class="reps"></div>
<div class="row" style="margin-top:6px"><button class="pal">Palette de l'écran</button></div><div class="palette"></div>
<h4>Avant / après</h4>
<label>Saturation <input type="range" class="sat" min="0" max="200" value="100"></label><label>Contraste <input type="range" class="con" min="50" max="150" value="100"></label>
<div class="row" style="margin-top:6px"><button class="photo">Photo A</button><button class="ab">Comparer A / maintenant</button><button class="pov">Point de vue de A</button></div><div class="dim abinfo"></div>`);
  const net = panneau(`<b>Réseau</b>
<h4>Ce qu'ont mesuré les parties</h4><div class="row"><button class="parties">Parties</button><button class="rapports">Rapports</button><button class="plantages">Plantages</button></div>
<h4>Ouvrir une room avec du lag simulé</h4><div class="row">${[["Sans lag", ""], ["Bon", "lag=40&gigue=5"], ["Moyen", "lag=100&gigue=20&perte=2"], ["Mauvais", "lag=200&gigue=60&perte=5"]].map(([n, q]) => `<a href="monde.html${q ? `?${q}` : ""}" target="_blank"><button>${n}</button></a>`).join("")}</div>
<div class="dim" style="margin-top:6px">Une room par onglet : l'hôte dans le premier, puis son lien dans un deuxième onglet pour jouer à deux sur cette machine. Options d'adresse : <code>?lag=</code> <code>?gigue=</code> <code>?perte=</code> <code>?interp=</code> <code>?sonde</code>.</div>`);
  const txt = panneau(`<b>Textes</b><div class="dim">toutes les phrases du jeu, contrôlées selon la charte (${REGLES_NOMS.join(", ")}) ; <code>npm test</code> lance le même contrôle</div>
<div class="row" style="margin-top:8px"><button class="lire">Relire les textes</button></div><label><input type="checkbox" class="seules"> Seulement les fautes</label><input class="filtre" placeholder="Chercher…" style="box-sizing:border-box;width:100%;margin-top:6px;padding:4px 8px;border-radius:10px;border:1px solid #ffffff40;background:#ffffff12;color:#fff;font:inherit"><div class="dim bilan" style="margin-top:6px"></div>`);
  const son = panneau(`<b>Son</b><div class="dim">la musique, jouée sur place, un thème par région ; les bruitages</div>
<label><input type="checkbox" class="m-on"> Musique (jusqu’au rechargement)</label><label>Volume <input type="range" class="m-vol" min="0" max="100" step="5"></label>
<h4>Thème</h4><div class="row"><button data-z="">Selon la région</button>${["froid", "desert", "montagne", "campagne", "centre"].map((z) => `<button data-z="${z}"${musique.themes.includes(z) ? "" : ` disabled title="pas encore de thème"`}>${esc(nom(z, "le"))}</button>`).join("")}</div>
<h4>Couche</h4><div class="row"><button data-c="auto">Selon le danger</button><button data-c="calme">Calme</button><button data-c="combat">Combat</button></div>
<h4>Voix</h4><div class="row"><button class="m-toutes">Toutes</button><button class="m-aucune">Aucune</button><button class="m-debut">Reprendre au début</button></div>
<div class="m-voix" style="display:grid;grid-template-columns:1fr 1fr;gap:0 10px"></div>
<h4>En ce moment</h4><div class="dim m-etat"></div>
<h4>Bruitages</h4><label><input type="checkbox" class="b-on"> Bruitages (jusqu’au rechargement)</label><label>Volume <input type="range" class="b-vol" min="0" max="100" step="5"></label><button class="b-volumes" title="Le panneau ♪ des joueurs (caché sous le banc)">Volumes du jeu ♪</button>
<div class="row"><button class="b-tableau">Tous les bruitages (tableau)</button></div>
<h4>Voix des persos</h4><div class="dim">la voix de chaque animal dans l'intro et la fin : choisis à l'oreille, c'est gardé dans ce navigateur ; « Copier » pour me l'envoyer</div>
<div class="v-liste">${Object.keys(VOIX).map((n) => `<div class="row" data-sp="${n}"><span style="width:6.5em">${n}</span><select class="v-src" style="flex:1;min-width:0">${SOURCES.map((t, i) => `<option value="${i}">${i} ${t}</option>`).join("")}</select><input type="range" class="v-h" min="50" max="170" step="5" style="width:5em" title="hauteur"><button class="v-dit" title="une phrase">▶</button><button class="v-crie" title="en colère">▶!</button></div>`).join("")}</div>
<div class="row"><button class="v-copier">Copier</button><button class="v-defaut">Par défaut</button></div><div class="dim v-etat"></div>
<h4>Ambiance</h4><div class="row"><button data-a="">Selon la caméra</button>${["froid", "desert", "montagne", "campagne", "centre"].map((z) => `<button data-a="${z}">${esc(nom(z, "le"))}</button>`).join("")}<button data-a="-">Aucune</button></div>
<div class="dim b-etat"></div>`);
  const charte = panneau(`<b>Charte</b><div class="dim">la référence que les bancs vérifient : <code>disc-arena/charte.md</code></div><div class="row" style="margin-top:8px"><button class="relire">Relire la charte</button></div>`);
  const rec = panneau(`<b>Recette</b><div class="dim">les scénarios de la recette (<code>plan-de-test.md</code>) : une question, son oracle écrit avant. ▶ joue ici ceux du debug ; ceux de la room s'ouvrent dans un nouvel onglet</div>
<div class="row" style="margin-top:8px"><button class="r-ici">Tout le debug ici</button><button class="r-room">Toute la room ↗</button><button class="r-json">Copier le JSON</button></div>
<div class="r-liste"></div>
<h4>Ce que garde le navigateur</h4><div class="dim">ce qui peut changer le jeu sans le dire (ex. la musique coupée)</div><div class="r-stock"></div>`);
  Object.assign(P, { 2: () => [visuel], 4: () => [net], 5: () => [txt], 6: () => [equilibre], 7: () => [son], 8: () => [rec], charte: () => [charte] });
  document.body.append(bar, visuel, net, txt, equilibre, son, rec, charte, grand);
  for (const el of [jeu, visuel, net, txt, equilibre, son, rec, charte, grand]) defile(el); // our own scrollbar, as everywhere (charte)
  grand.addEventListener("click", (e) => { if (e.target.closest(".x")) grand.textContent = ""; });

  // ---- switching benches
  let banc = null, enStudio = false;
  const filtre = { gris: false, sat: 100, con: 100 }, appliquer = () => (canvas.style.filter = [filtre.gris && "grayscale(1)", filtre.sat !== 100 && `saturate(${filtre.sat}%)`, filtre.con !== 100 && `contrast(${filtre.con}%)`].filter(Boolean).join(" "));
  const quitterStudio = () => { if (enStudio) { studio(null); enStudio = false; visuel.querySelector(".legende").textContent = ""; } };
  const ouvrir = (k) => {
    if (k === banc) return;
    const avant = banc;
    banc = k;
    garde("tohu-banc", String(k));
    document.body.classList.toggle("banc-visuel", k === 2); // the HUD out of the picture being judged
    bar.querySelectorAll("button").forEach((b) => b.classList.toggle("on", b.dataset.b === String(k)));
    for (const [j, f] of Object.entries(P)) for (const el of f()) el?.classList.toggle("banc-cache", j !== String(k));
    grand.textContent = "";
    if (avant === 6) quitteEquilibre(); // the duels stop: the bots back to their posts
    if (avant === 2) { repetitions(false); visuel.querySelector(".rep").checked = false; quitterStudio(); } // a lens or the studio left on would skew the other benches
    if (k === 5) lire();
    if (k === 8) recLire();
    if (k === "charte") lireCharte();
  };
  bar.addEventListener("click", (e) => { const b = e.target.closest("button"); if (b) ouvrir(/^\d$/.test(b.dataset.b) ? Number(b.dataset.b) : b.dataset.b); });
  addEventListener("keydown", (e) => { // capture: before the digits that pick a species
    if (document.pointerLockElement || e.target instanceof HTMLInputElement || !/^Digit[1-8]$/.test(e.code)) return;
    e.stopImmediatePropagation();
    ouvrir(Number(e.code[5]));
  }, true);
  document.addEventListener("pointerlockchange", () => document.body.classList.toggle("banc-joue", !!document.pointerLockElement));

  // ---- 2 Visuel: the studio, the world's viewpoints, the lenses
  const sol = (() => { // the studio's floor: a flat disc, hand-made: its rim wavers (« rien à la règle »)
    const N = 96, pts = [];
    for (let k = 0; k < N; k++) { const a = (k / N) * Math.PI * 2, r = 15 + Math.sin(a * 3 + 1) * 0.9 + Math.sin(a * 7 + 2) * 0.4 + Math.sin(a * 13) * 0.2; pts.push(new THREE.Vector2(Math.cos(a) * r, Math.sin(a) * r)); }
    const m = new THREE.Mesh(new THREE.ShapeGeometry(new THREE.Shape(pts)), new THREE.MeshStandardMaterial({ color: 0xb4ada2, roughness: 0.95 }));
    m.rotation.x = -Math.PI / 2; m.position.set(STUDIO.x, 0, STUDIO.z); m.receiveShadow = true; m.userData.cat = "decor"; m.name = "studio";
    return m;
  })();
  scene.add(sol);
  visuel.addEventListener("click", (e) => {
    const b = e.target.closest("button"), q = b?.dataset;
    if (!b) return;
    if (q.s) { const noms = studio(q.s); enStudio = true; visuel.querySelector(".legende").textContent = noms.length ? `de gauche à droite : ${noms.join(", ")}` : ""; }
    if (q.r !== undefined) { quitterStudio(); view(...regions[+q.r].slice(1)); }
    if (q.s || q.r !== undefined) { visuel.querySelectorAll("[data-s],[data-r]").forEach((x) => x.classList.toggle("on", x === b)); if (rep) setTimeout(compter, 300); }
    if (b.classList.contains("pal")) paletteLue();
    if (b.classList.contains("photo")) photo();
    if (b.classList.contains("ab")) comparer();
    if (b.classList.contains("pov")) { const p = JSON.parse(lu("tohu-photoA-pov") ?? "null"); if (p) { quitterStudio(); view(p.x, p.z, p.yaw, p.pitch, p.fly ? p.eye : undefined); } }
  });
  visuel.addEventListener("input", (e) => {
    const c = e.target.classList;
    if (c.contains("gris")) filtre.gris = e.target.checked;
    if (c.contains("sat")) filtre.sat = +e.target.value;
    if (c.contains("con")) filtre.con = +e.target.value;
    if (c.contains("mgris")) gris.pose(e.target.value / 100);
    if (c.contains("rep")) repetitions(e.target.checked);
    if (c.contains("tourne")) tick.tourne = e.target.checked;
    if (c.contains("rejoue")) tick.rejoue = e.target.checked;
    appliquer();
  });
  tick.rejoue = true;

  // Répétitions (« un humain détecte des patterns visuels de répétition … il faut de la variabilité »): every piece of the scene painted by its geometry, the same piece the same
  // colour; a piece seen once on screen stays grey, so only what repeats lights up; the count is what the eye sees, instances inside the view
  // shortcut: kit.batch merges small props into block meshes, their variant is lost: grey here; ?batch=0 shows them apart
  let rep = false, minuteur = 0;
  const peints = new Map(), mats = new Map(), frustum = new THREE.Frustum(), M = new THREE.Matrix4(), S = new THREE.Sphere();
  const teinte = (g) => { let h = 0; for (const c of g.uuid) h = (h * 31 + c.charCodeAt(0)) >>> 0; return new THREE.Color().setHSL((h % 360) / 360, 0.75, 0.55); };
  const pieces = () => { // [mesh, its count on screen]
    camera.updateMatrixWorld(); frustum.setFromProjectionMatrix(M.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse));
    const out = [];
    const walk = (o) => {
      if (!o.visible || isBody(o) || o === sol) return;
      const m = o.material;
      if (o.isMesh && m && !Array.isArray(m) && !m.isShaderMaterial && m.colorWrite !== false && o.layers.test(camera.layers)) {
        const g = o.geometry; if (!g.boundingSphere) g.computeBoundingSphere();
        let n = 0;
        if (o.isInstancedMesh) for (let k = 0; k < o.count; k++) { o.getMatrixAt(k, M); S.copy(g.boundingSphere).applyMatrix4(M.premultiply(o.matrixWorld)); if (frustum.intersectsSphere(S)) n++; }
        else if (frustum.intersectsSphere(S.copy(g.boundingSphere).applyMatrix4(o.matrixWorld))) n = 1;
        out.push([o, n]);
      }
      for (const c of o.children) walk(c);
    };
    walk(scene);
    return out;
  };
  const compter = () => {
    if (!rep) return;
    const l = pieces(), parGeo = new Map(), nom = new Map();
    for (const [o, n] of l) { parGeo.set(o.geometry, (parGeo.get(o.geometry) ?? 0) + n); if (!nom.has(o.geometry)) nom.set(o.geometry, o.name || o.parent?.name || o.userData.cat || o.geometry.type.replace("Geometry", "")); }
    for (const [o] of l) {
      const n = parGeo.get(o.geometry), cle = n > 1 ? o.geometry.uuid : "seul";
      if (!mats.has(cle)) mats.set(cle, new THREE.MeshLambertMaterial({ color: n > 1 ? teinte(o.geometry) : 0x9a968f }));
      if (!peints.has(o)) peints.set(o, [o.material, o.instanceColor ?? null]);
      o.material = mats.get(cle); if (o.isInstancedMesh) o.instanceColor = null;
    }
    const top = [...parGeo].filter(([, n]) => n > 1).sort((a, b) => b[1] - a[1]), vus = [...parGeo.values()].filter((n) => n > 0);
    visuel.querySelector(".reps").innerHTML = `<div class="dim">${vus.length} pièces à l'écran : ${vus.filter((n) => n === 1).length} uniques (gris), ${top.length} répétées</div><div class="rep">${top.slice(0, 8).map(([g, n]) => `<i style="background:#${teinte(g).getHexString()}"></i><span>${esc(g.name || nom.get(g))} · ${g.attributes.position?.count ?? 0} sommets</span><b>×${n}</b>`).join("")}</div>`;
  };
  const repetitions = (on) => {
    rep = on; clearInterval(minuteur);
    if (on) { compter(); minuteur = setInterval(compter, 1000); return; } // the view moves: counted again each second
    for (const [o, [m, ic]] of peints) { o.material = m; if (o.isInstancedMesh) o.instanceColor = ic; }
    peints.clear(); visuel.querySelector(".reps").textContent = "";
  };

  // Palette: the screen's dominant colours, right after a render (the drawing buffer is still there), 4 bits a channel, each bucket shown with its mean colour
  const paletteLue = () => {
    rendre();
    const gl = renderer.getContext(), w = gl.drawingBufferWidth, h = gl.drawingBufferHeight, px = new Uint8Array(w * h * 4);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, px);
    const seaux = new Map();
    for (let i = 0; i < px.length; i += 4 * 7) { const k = ((px[i] >> 4) << 8) | ((px[i + 1] >> 4) << 4) | (px[i + 2] >> 4), s = seaux.get(k) ?? [0, 0, 0, 0]; s[0]++; s[1] += px[i]; s[2] += px[i + 1]; s[3] += px[i + 2]; seaux.set(k, s); }
    const tot = [...seaux.values()].reduce((a, s) => a + s[0], 0), top = [...seaux.values()].sort((a, b) => b[0] - a[0]).slice(0, 12), hex = (s) => `rgb(${(s[1] / s[0]) | 0},${(s[2] / s[0]) | 0},${(s[3] / s[0]) | 0})`;
    visuel.querySelector(".palette").innerHTML = `<div class="barre">${top.map((s) => `<i style="width:${(s[0] / tot) * 100}%;background:${hex(s)}" title="${hex(s)} · ${Math.round((s[0] / tot) * 100)} %"></i>`).join("")}</div><div class="dim">les 12 couleurs dominantes, ${Math.round((top.reduce((a, s) => a + s[0], 0) / tot) * 100)} % de l'écran</div>`;
  };

  // Avant / après: a photo A kept in the browser with its viewpoint (it outlives a reload, so a code change can be compared from the same spot), then A over the screen split by the mouse
  const photo = () => {
    rendre();
    const c = Object.assign(document.createElement("canvas"), { width: 1280, height: Math.round((1280 * canvas.height) / canvas.width) });
    c.getContext("2d").drawImage(canvas, 0, 0, c.width, c.height);
    garde("tohu-photoA", c.toDataURL("image/jpeg", 0.85));
    garde("tohu-photoA-pov", JSON.stringify({ x: me.x, z: me.z, yaw: (me.yaw * 180) / Math.PI, pitch: (me.pitch * 180) / Math.PI, eye: me.eye, fly: me.fly, date: new Date().toLocaleString("fr-FR") }));
    infoA();
  };
  const infoA = () => { const p = JSON.parse(lu("tohu-photoA-pov") ?? "null"); visuel.querySelector(".abinfo").textContent = p ? `A prise le ${p.date}` : "pas encore de photo A"; };
  infoA();
  let ab = null;
  const comparer = () => {
    if (ab) { ab.forEach((e) => e.remove()); ab = null; removeEventListener("mousemove", couper); return; }
    const src = lu("tohu-photoA");
    if (!src) return void (visuel.querySelector(".abinfo").textContent = "prends d'abord une photo A");
    ab = [Object.assign(document.createElement("img"), { id: "banc-photo", src }), Object.assign(document.createElement("div"), { id: "banc-trait" })];
    document.body.append(...ab);
    addEventListener("mousemove", couper);
    couper({ clientX: innerWidth / 2 });
  };
  const couper = (e) => { if (!ab) return; ab[0].style.clipPath = `inset(0 ${innerWidth - e.clientX}px 0 0)`; ab[1].style.left = `${e.clientX}px`; }; // A on the left of the mouse, now on its right

  // ---- 4 Réseau: the game's tables (diagnostic auto, reports) in the big box
  net.addEventListener("click", (e) => { if (e.target.closest(".parties")) reseau.parties(grand); if (e.target.closest(".rapports")) reseau.rapports(grand); if (e.target.closest(".plantages")) reseau.plantages(grand); });
  net.querySelector(".rapports").textContent = `Rapports (${reseau.nRapports()})`;
  reseau.nPlantages().then((n) => (net.querySelector(".plantages").textContent = `Plantages (${n})`));

  // ---- 5 Textes: the sources the page loaded (the game's own modules), every phrase, its faults first
  let lus = [];
  const sources = () => [...new Set(performance.getEntriesByType("resource").map((r) => r.name.split("?")[0]).filter((u) => /\/(maquettes|src)\/[^/]+\.js$/.test(u)))];
  const lire = async (force) => {
    if (lus.length && !force) return montrer();
    lus = (await Promise.all(sources().map(async (u) => textes(await (await fetch(u, { cache: "no-store" })).text(), u.replace(/^.*\/(maquettes|src)\//, "$1/"))))).flat();
    montrer();
  };
  const montrer = () => {
    if (banc !== 5) return;
    const q = txt.querySelector(".filtre").value.trim().toLowerCase(), seules = txt.querySelector(".seules").checked;
    const l = lus.filter((p) => (!seules || p.fautes.length) && (!q || p.texte.toLowerCase().includes(q))).sort((a, b) => b.fautes.length - a.fautes.length);
    const n = lus.filter((p) => p.fautes.length).length;
    txt.querySelector(".bilan").innerHTML = `${lus.length} phrases dans ${new Set(lus.map((p) => p.fichier)).size} fichiers : ${n ? `<span style="color:#ff9a8a">${n} fautes</span>` : "aucune faute ✓"}`;
    grand.innerHTML = `<button class="x">Fermer</button><b>Textes du jeu (${l.length})</b><table>${l.slice(0, 400).map((p) => `<tr><td class="src">${esc(p.fichier)}:${p.ligne}</td><td>${esc(p.texte)}${p.fautes.map((f) => `<div class="faute">✗ ${esc(f.aide)} : « ${esc(f.extrait)} »</div>`).join("")}</td></tr>`).join("")}</table>${l.length > 400 ? `<div class="dim">… et ${l.length - 400} autres : cherche pour les voir</div>` : ""}`;
  };
  txt.addEventListener("click", (e) => { if (e.target.closest(".lire")) lire(true); });
  txt.addEventListener("input", montrer);

  // ---- 7 Son: the music's controls (musique.js), what plays now read 4 times a second while the bench is open
  let vuZ = null; // the theme whose voices are listed (the one forced, else the region's, else la Grelotte)
  const sonVu = () => {
    const e = musique.etat(), z = musique.themes.includes(e.zone) ? e.zone : "froid";
    if (z !== vuZ) { vuZ = z; const l = musique.voix(z); son.querySelector(".m-voix").innerHTML = [["Calme", l.filter((v) => !v[2])], ["Combat", l.filter((v) => v[2])]].map(([t, l]) => `<div><div class="dim" style="margin-top:6px">${t}</div>${l.map(([k, n]) => `<label><input type="checkbox" data-v="${k}" checked> ${esc(n)}</label>`).join("")}</div>`).join(""); }
    son.querySelector(".m-on").checked = e.on; son.querySelector(".m-vol").value = Math.round(e.volume * 100);
    son.querySelectorAll("[data-z]").forEach((b) => b.classList.toggle("on", b.dataset.z === (e.force ?? "")));
    son.querySelectorAll("[data-c]").forEach((b) => b.classList.toggle("on", b.dataset.c === e.couche));
    son.querySelectorAll("[data-v]").forEach((x) => (x.checked = !musique.coupees.has(x.dataset.v)));
    const b = sons.etat(); son.querySelector(".b-on").checked = b.on; son.querySelector(".b-vol").value = Math.round(b.volume * 100);
    son.querySelectorAll("[data-a]").forEach((x) => x.classList.toggle("on", x.dataset.a === (sons.forceZ === undefined ? "" : sons.forceZ ?? "-")));
    son.querySelector(".b-etat").textContent = `${b.charges} fichiers chargés sur ${b.total}, ${b.voix} en train de sonner${b.zone ? `, ambiance ${nom(b.zone, "le")}` : ""}`;
    son.querySelector(".m-etat").textContent = !e.on ? "musique coupée" : !e.joue ? `rien ne joue : ${e.zone && !musique.themes.includes(e.zone) ? `pas encore de thème pour ${nom(e.zone, "le")}` : e.charge ? `chargement des instruments de ${nom(e.zone, "le")}…` : e.zone ? `son ${e.son}` : "hors des régions (le studio) : choisis un thème"}` : `${nom(e.zone, "le")}, tour ${e.tour}, mesure ${e.mesure} sur 8, temps ${e.temps} ; couche ${e.combat ? "combat" : "calme"}`;
  };
  setInterval(() => banc === 7 && sonVu(), 250);
  son.addEventListener("click", (e) => {
    const b = e.target.closest("button");
    if (!b) return;
    if (b.classList.contains("b-volumes")) document.getElementById("son-btn")?.click();
    if (b.dataset.z !== undefined) musique.regle({ force: b.dataset.z || null });
    if (b.dataset.c) musique.regle({ couche: b.dataset.c });
    if (b.classList.contains("m-toutes")) musique.coupees.clear();
    if (b.classList.contains("m-aucune")) musique.voix(vuZ).forEach(([k]) => musique.coupees.add(k));
    if (b.classList.contains("m-debut")) musique.debut();
    if (b.dataset.a !== undefined) sons.ecouteAmbiance(b.dataset.a === "" ? undefined : b.dataset.a === "-" ? null : b.dataset.a);
    if (b.classList.contains("b-tableau")) tableauBruits();
    const sp = b.closest("[data-sp]")?.dataset.sp;
    if (sp && (b.classList.contains("v-dit") || b.classList.contains("v-crie"))) son.querySelector(".v-etat").textContent = parler(sp, b.classList.contains("v-crie") ? 2.6 : 1.4, b.classList.contains("v-crie")) ? "" : "voix pas encore chargée : la voix de secours a parlé";
    if (b.classList.contains("v-defaut")) { garde("tohu-voix"); voixVues(); }
    if (b.classList.contains("v-copier")) { const j = JSON.stringify(Object.fromEntries(Object.keys(VOIX).map((n) => [n, voix(n).slice(0, 2)]))); navigator.clipboard.writeText(j).then(() => (son.querySelector(".v-etat").textContent = "copié ✓ : colle-le-moi"), () => (son.querySelector(".v-etat").textContent = j)); }
    sonVu();
  });
  son.addEventListener("input", (e) => {
    const x = e.target;
    if (x.classList.contains("m-on")) musique.allumer(x.checked);
    if (x.classList.contains("m-vol")) musique.regle({ volume: x.value / 100 });
    if (x.dataset.v) x.checked ? musique.coupees.delete(x.dataset.v) : musique.coupees.add(x.dataset.v);
    if (x.classList.contains("b-on")) sons.allumer(x.checked);
    if (x.classList.contains("b-vol")) sons.regle({ volume: x.value / 100 });
    const sp = x.closest("[data-sp]")?.dataset.sp;
    if (sp) { let o = {}; try { o = JSON.parse(localStorage.getItem("tohu-voix") || "{}"); } catch {} const r = x.closest("[data-sp]"); o[sp] = [+r.querySelector(".v-src").value, r.querySelector(".v-h").value / 100]; garde("tohu-voix", JSON.stringify(o)); if (x.classList.contains("v-src")) parler(sp, 1.4); }
  });
  const voixVues = () => son.querySelectorAll("[data-sp]").forEach((r) => { const [v, h] = voix(r.dataset.sp); r.querySelector(".v-src").value = v; r.querySelector(".v-h").value = Math.round(h * 100); });
  voixVues();
  // every sound of the game in one table (user 04/12: « ça fera beaucoup… un tableau ? »): by family, ▶ the event as in the game, 1 2 3 each file's variants, a filter
  const tableauBruits = () => {
    const n = FAMILLES.reduce((a, [, l]) => a + l.length, 0), manque = [...sons.manque(), ...sons.sansBus().map((ev) => `${ev} (sans bus)`)];
    const variantes = (k) => { const v = sons.variantes(k); return `<span class="src">${esc(k)}</span> ${v ? Array.from({ length: v }, (_, i) => `<button data-k="${k}" data-i="${i}">${i + 1}</button>`).join("") : `<span class="faute">✗ manquant</span>`}`; };
    grand.innerHTML = `<button class="x">Fermer</button><b>Bruitages : ${n} événements, ${sons.etat().total} fichiers</b>${manque.length ? `<div class="faute">✗ sans fichier : ${manque.map(esc).join(", ")}</div>` : ""}
<input class="b-filtre" placeholder="Chercher (morse, mort, pas…)" style="box-sizing:border-box;width:100%;margin-top:6px;padding:4px 8px;border-radius:10px;border:1px solid #ffffff40;background:#ffffff12;color:#fff;font:inherit">
<div class="dim">▶ : l'événement comme en jeu (ses couches mêlées, une variante au hasard, la hauteur un peu changée, par son bus). 1 2 3 : une variante précise de chaque fichier, telle quelle. Survole une ligne : quand elle sonne en jeu.</div>
<table>${FAMILLES.map(([f, l], i) => `<tr><th colspan="3">${esc(f)} <button data-fam="${i}">▶ toute la famille</button></th></tr>${l.map(([ev, lib, quand]) => `<tr title="Quand : ${esc(quand)}" data-q="${esc(`${f} ${ev} ${lib} ${quand} ${sons.couches(ev).map(([k]) => k).join(" ")}`.toLowerCase())}"><td><button data-ev="${ev}" title="Quand : ${esc(quand)}">▶</button></td><td>${esc(lib)}<div class="src">${esc(ev)} · bus ${sons.bus(ev)}</div></td><td>${sons.couches(ev).map(([k]) => variantes(k)).join("<br>")}</td></tr>`).join("")}`).join("")}</table>`;
  };
  let suite = []; // a family played one after the other
  grand.addEventListener("click", (e) => {
    const b = e.target.closest("button"); if (!b) return;
    if (b.dataset.ev) sons.joue(b.dataset.ev, null, { ecart: 0 });
    if (b.dataset.k) sons.variante(b.dataset.k, +b.dataset.i);
    if (b.dataset.fam) { suite.forEach(clearTimeout); suite = FAMILLES[b.dataset.fam][1].map(([ev], i) => setTimeout(() => sons.joue(ev, null, { ecart: 0 }), i * 1100)); }
  });
  grand.addEventListener("input", (e) => { if (!e.target.classList.contains("b-filtre")) return; const q = e.target.value.trim().toLowerCase(); grand.querySelectorAll("tr[data-q]").forEach((r) => (r.style.display = r.dataset.q.includes(q) ? "" : "none")); });

  // ---- the charte: charte.md read again each time (edited by hand)
  const lireCharte = async () => { try { grand.innerHTML = `<button class="x">Fermer</button>${markdown(await (await fetch("../charte.md", { cache: "no-store" })).text())}`; } catch { grand.textContent = "charte.md introuvable"; } };
  charte.addEventListener("click", (e) => { if (e.target.closest(".relire")) lireCharte(); });

  // ---- 8 Recette (user 05/12): the scenarios of recette.js with their last result, the console's errors counted on the bar, the browser's storage shown
  const CAMP = ["État des lieux", "Chargement", "Room", "Une partie", "Actions", "Morts", "Règles et textes", "Équilibre", "Perf", "Réseau", "Son"];
  const err = bar.querySelector("i.err"), erreurs = () => (err.textContent = consoleLue().filter((x) => x.k === "error" || x.k === "erreur").length || "");
  setInterval(erreurs, 2000);
  const onglet = (q) => open(`monde.html?recette=${encodeURIComponent(q)}`, "_blank");
  const recLire = async () => {
    const { recette: R, derniers } = await import("./recette.js"), d = derniers(), quand = (t) => new Date(t).toLocaleString("fr-FR", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" });
    rec.querySelector(".r-liste").innerHTML = CAMP.map((n, c) => { const l = R.scenarios.filter((x) => x.c === c); return l.length ? `<h4>${c} ${esc(n)} <button data-rc="${c}" title="toute la campagne">▶</button></h4>${l.map((x) => { const r = d[x.id]; return `<div class="scn" title="${esc(x.oracle)}"><span class="${r ? (r.ok ? "ok" : "ko") : ""}">${r ? (r.ok ? "✓" : "✗") : "·"}</span><span>${esc(x.nom)}${x.page === "room" ? " ↗" : ""}<br><small>${r ? `${quand(r.quand)} · ${esc(r.lignes.find((y) => y[0] === "ko")?.[1] ?? `${r.lignes.length} vérifications`)}` : "jamais joué"}</small></span><button data-rs="${x.id}">▶</button></div>`; }).join("")}` : ""; }).join("");
    let st = []; try { st = Object.keys(localStorage).sort().map((k) => [k, localStorage.getItem(k) ?? ""]); } catch {}
    rec.querySelector(".r-stock").innerHTML = st.map(([k, v]) => `<div class="scn"><span></span><span><code>${esc(k)}</code> <small>${esc(v.length > 40 ? `${v.slice(0, 40)}… (${v.length})` : v)}</small></span><button data-del="${esc(k)}" title="effacer">✕</button></div>`).join("") || `<div class="dim">rien</div>`;
    erreurs();
  };
  rec.addEventListener("click", async (e) => {
    const b = e.target.closest("button"); if (!b) return;
    const { recette: R, derniers } = await import("./recette.js");
    const joue = async (q, l) => { if (l.some((x) => x.page === "room")) onglet(q); if (l.some((x) => x.page !== "room")) { b.disabled = true; await R.jouer(q); b.disabled = false; } recLire(); };
    if (b.dataset.rs) joue(b.dataset.rs, R.scenarios.filter((x) => x.id === b.dataset.rs));
    if (b.dataset.rc) joue(b.dataset.rc, R.scenarios.filter((x) => String(x.c) === b.dataset.rc));
    if (b.classList.contains("r-ici")) joue("tout", R.scenarios.filter((x) => x.page !== "room"));
    if (b.classList.contains("r-room")) onglet("tout");
    if (b.dataset.del && confirm(`Effacer « ${b.dataset.del} » de ce navigateur ?`)) { garde(b.dataset.del); recLire(); }
    if (b.classList.contains("r-json")) { const j = JSON.stringify(derniers(), null, 1); try { await navigator.clipboard.writeText(j); b.textContent = "Copié ✓"; } catch { grand.innerHTML = `<button class="x">Fermer</button><textarea style="width:100%;height:60vh">${esc(j)}</textarea>`; } setTimeout(() => (b.textContent = "Copier le JSON"), 2000); }
  });

  const k0 = lu("tohu-banc");
  ouvrir(k0 === "charte" ? "charte" : [7, 8].includes(Number(k0)) ? Number(k0) : Math.min(5, Math.max(1, Number(k0) || 1))); // never back into the duels (6)
  return { ouvrir, compter };
};
