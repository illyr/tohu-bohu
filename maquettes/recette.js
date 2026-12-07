// La recette (user 05/12 : « tester tout le jeu … une méthode … que faudrait-il améliorer dans le debug panel qui pourrait t'aider pour la prochaine fois ») : le plan est
// dans ../plan-de-test.md. Un scénario = une question et son oracle, écrits avant de tester ; il tourne dans la page même, joué par monde.html?recette=<id|campagne|tout>
// (la room ouverte) ou par ▶ dans le banc 8 Recette de ?debug. Le résultat de chaque scénario est gardé dans le navigateur (tohu-recette) : le banc 8 l'affiche, et les scripts le lisent
// dans window.recette.
import { consoleLue, gels } from "./rapports.js";

const BUDGET = 1000 / 60;
const image = () => new Promise((r) => requestAnimationFrame(() => r()));
const pause = (ms) => new Promise((r) => setTimeout(r, ms));
const $ = (s) => document.querySelector(s), $$ = (s) => [...document.querySelectorAll(s)];
const vu = (el) => !!el && el.getClientRects().length > 0 && getComputedStyle(el).visibility !== "hidden";
const med = (l) => { const s = [...l].sort((a, b) => a - b); return s.length ? s[Math.floor(s.length / 2)] : 0; };
const q = (l, f) => { const s = [...l].sort((a, b) => a - b); return s.length ? s[Math.min(s.length - 1, Math.floor(f * s.length))] : 0; };
const r1 = (x) => Math.round(x * 10) / 10;
const CLE = "tohu-recette";
const garde = (o) => { try { localStorage.setItem(CLE, JSON.stringify(o)); } catch {} };
export const derniers = () => { try { return JSON.parse(localStorage.getItem(CLE)) ?? {}; } catch { return {}; } };

// le temps des images, mesuré sur n images (rAF : plafonné à la fréquence de l'écran)
const images = async (n) => { const l = []; let t = performance.now(); for (let k = 0; k < n; k++) { await image(); const u = performance.now(); l.push(u - t); t = u; } return l; };
// la partie en accéléré : sec secondes de jeu, autant de pas de 1/60 s que possible en ~12 ms par image ; stop() vrai : on arrête
const vite = async (sec, stop = () => false) => { let n = Math.round(sec * 60); while (n > 0 && !stop()) { const t0 = performance.now(); while (n > 0 && performance.now() - t0 < 12) { for (const t of window.ticks) t(1 / 60); n--; } await image(); } };

// ---- l'outil d'un scénario : ok(condition, ce qu'on vérifie, détail), note(), attendre()
const outil = (r) => ({
  ok(c, m, d) { r.lignes.push([c ? "ok" : "ko", m, d === undefined ? "" : String(d)]); if (!c) r.ok = false; return !!c; },
  note(m, d) { r.lignes.push(["note", m, d === undefined ? "" : String(d)]); },
  async attendre(f, ms = 10000, quoi = "condition") { const t = performance.now(); while (!f()) { if (performance.now() - t > ms) throw new Error(`délai dépassé (${Math.round(ms / 1000)} s) : ${quoi}${$("#etat")?.textContent ? ` · la room dit « ${$("#etat").textContent} »` : ""}`); await image(); } return true; },
  clic(s) { const el = typeof s === "string" ? $(s) : s; if (!el) throw new Error(`introuvable : ${s}`); el.click(); return el; },
  touche(code, o = {}) { dispatchEvent(new KeyboardEvent("keydown", { code, key: code.replace(/^Key/, "").toLowerCase(), bubbles: true, ...o })); },
  $, $$, vu, image, pause, images, vite, med, q, r1,
});

// ---- les scénarios. page : "room" (monde.html, la room ouverte) ou "debug" (?debug) ; c : la campagne du plan
const S = [];
const sc = (id, c, page, nom, oracle, run) => S.push({ id, c, page, nom, oracle, run });

// 0 · État des lieux
sc("base.erreurs", 0, "toutes", "Aucune erreur depuis l'ouverture", "zéro erreur dans la console, zéro fichier introuvable (404)", async (t) => {
  const err = consoleLue().filter((l) => l.k === "error" || l.k === "erreur");
  t.ok(!err.length, "erreurs dans la console", err.map((l) => l.m).join(" | ").slice(0, 600));
  const manque = performance.getEntriesByType("resource").filter((r) => r.responseStatus >= 400).map((r) => `${r.responseStatus} ${r.name.replace(location.origin, "")}`);
  t.ok(!manque.length, "fichiers introuvables", manque.join(", "));
});

// 1 · Chargement
sc("charge.temps", 1, "toutes", "Le chargement : durée de chaque étape", "chaque étape dans ce qui est annoncé (×1,5) ; total noté", async (t) => {
  const c = window.chargement;
  if (!t.ok(c?.fini && c.finT, "le chargement est fini")) return;
  const d0 = Math.min(...Object.values(c.debuts));
  t.note("total", `${r1((c.finT - d0) / 1000)} s (${c.prevu.froid ? "à froid : 1er lancement de cette version" : "à chaud"})`);
  c.etapes.forEach((e, k) => { const pris = c.pris[k] ?? 0, prevu = c.prevu.ms[k], m = `${e.nom} : ${r1(pris / 1000)} s`, d = `annoncé ${r1(prevu / 1000)} s`; if (c.prevu.froid) t.note(m, d); else t.ok(pris <= Math.max(prevu * 1.5, 500), m, d); }); // à froid (1er lancement, ou machine inconnue) : les temps annoncés sont ceux par défaut, la barre se règle sur les étapes faites
});
sc("charge.gels", 1, "toutes", "L'écran de chargement reste vivant", "la barre et les têtes bougent sur le compositeur même page figée : un gel est noté, faute au-delà de 3 s hors de l'étape « shaders » (le texte et le % restent figés)", async (t) => {
  const c = window.chargement;
  if (!t.ok(c?.debuts, "le chargement a noté ses étapes")) return;
  const pas = c.etapes.map((e) => [e.nom, c.debuts[e.nom], !!e.fige]).filter(([, d]) => d !== undefined).sort((a, b) => a[1] - b[1]);
  const de = (t0) => { let n = "avant"; for (const [nom, d] of pas) if (t0 >= d) n = nom; return n; };
  const fige = new Set(pas.filter(([, , f]) => f).map(([n]) => n)), parEtape = {};
  for (const [s, d] of gels) if (s < c.finT) { const n = de(s); (parEtape[n] ??= []).push(d); }
  for (const [n, l] of Object.entries(parEtape)) { const m = Math.max(...l); if (fige.has(n)) t.note(`${n} (prévient qu'elle fige) : gel le plus long ${m} ms`, `${l.length} gels`); else t.ok(m <= 3000, `${n} : gel le plus long ${m} ms`, `${l.length} gels ≥ 50 ms, ${l.reduce((a, b) => a + b, 0)} ms en tout`); }
});
sc("charge.reglage", 1, "toutes", "Le réglage de l'image tient ses promesses", "résolution entre le plancher et l'écran ; pire cas mesuré ≤ 16,7 ms ×1,1 (sinon au plancher) ; en vrai, médiane des images ≤ 16,7 ms ×1,25", async (t) => {
  const m = window.calibration, dpr = Math.min(devicePixelRatio, 2), least = Math.min(dpr, 0.6);
  if (!t.ok(m, "la mesure existe (window.calibration)")) return;
  t.note("mesure", `écran ×${dpr} : ${m.ms.full} ms, moitié : ${m.ms.half} ms → ×${m.ratio}, ${m.ms.chosen} ms, part CPU ${m.ms.cpu} ms${m.leger ? ", mode léger" : ""}${m.cpuBound ? " (limité par le CPU)" : ""}`);
  t.ok(m.ratio >= least - 1e-6 && m.ratio <= dpr + 1e-6, "résolution dans les bornes", `×${m.ratio} dans [${least}, ${dpr}]`);
  t.ok(m.ms.chosen <= BUDGET * 1.1 || m.ratio <= least + 1e-6, "pire cas tenu, ou résolution au plancher", `${m.ms.chosen} ms`);
  const l = await images(180), md = med(l);
  t.ok(md <= BUDGET * 1.25, "images en vrai (médiane)", `${r1(md)} ms, 95 % : ${r1(q(l, 0.95))} ms, pire ${r1(Math.max(...l))} ms`);
});

// 2 · Room
const room = () => $("#accueil");
// la room prête à jouer : un prénom, un animal, des bots partout, « Jouer » actif
const pretAJouer = async (t) => {
  await t.attendre(() => $("#accueil .prenom input"), 15000, "le champ prénom");
  const champ = $("#accueil .prenom input"); if (!champ.value) { champ.value = "Recette"; champ.dispatchEvent(new Event("input", { bubbles: true })); champ.dispatchEvent(new Event("change", { bubbles: true })); }
  await t.attendre(() => $("#persos .p.mien") || $("#persos .p.choix"), 15000, "un animal à choisir");
  if (!$("#persos .p.mien")) t.clic("#persos .p.choix");
  await t.pause(150); if (bots() < 7) t.clic("#tous");
  await t.attendre(() => !$("#go").disabled, 15000, "« Jouer » actif");
};
const bots = () => $$("#persos [data-bot].on").length;
sc("room.ouverte", 2, "room", "La room s'ouvre seule après le chargement", "la room visible, « Jouer » grisé tant que personne n'a choisi", async (t) => {
  await t.attendre(() => vu(room()) && $("#go"), 15000, "la room et son bouton Jouer");
  t.ok(vu(room()), "la room est visible");
  t.ok($("#go").disabled, "« Jouer » grisé avant le choix d'un animal");
});
sc("room.choix", 2, "room", "Prénom, animal, bots, Jouer", "le prénom gardé ; un animal choisi = « Toi » ; « Bots partout » remplit les 7 autres ; « Aucun bot » regrise Jouer", async (t) => {
  await t.attendre(() => $("#accueil .prenom input"), 15000, "le champ prénom");
  const champ = $("#accueil .prenom input"); champ.value = "Recette"; champ.dispatchEvent(new Event("input", { bubbles: true })); champ.dispatchEvent(new Event("change", { bubbles: true }));
  await t.pause(200);
  t.ok(/Recette/.test($("#accueil .joueurs")?.textContent ?? ""), "le prénom s'affiche dans la liste des joueurs", $("#accueil .joueurs")?.textContent);
  const p = $("#persos .p.choix"); if (!t.ok(p, "un animal libre à choisir")) return;
  t.clic(p); await t.pause(200);
  t.ok($(`#persos .p.mien[data-n="${p.dataset.n}"]`), `l'animal choisi est à moi (${p.dataset.n})`);
  t.clic("#aucun"); await t.pause(150);
  t.ok($("#go").disabled, "sans bot (une seule équipe), « Jouer » grisé");
  t.clic("#tous"); await t.pause(150);
  t.ok(bots() === 7, "« Bots partout » : 7 bots", bots());
  t.ok(!$("#go").disabled, "« Jouer » actif");
});
sc("room.pages", 2, "room", "Les pages de la room s'ouvrent et se ferment", "carte, règles, mes stats, les 8 fiches, le panneau ♪ : chacune s'ouvre, Échap la ferme", async (t) => {
  await t.attendre(() => $("#accueil .voir"), 15000, "la room");
  const essai = async (nom, ouvre, sel, cls = "on") => { t.clic(ouvre); await t.pause(250); const o = $(sel)?.classList.contains(cls); t.touche("Escape"); await t.pause(250); const f = !$(sel).classList.contains(cls); t.ok(o && f, `${nom} : s'ouvre, Échap la ferme`, !o ? "ne s'ouvre pas" : f ? "" : "restée ouverte"); };
  await essai("la carte", "#accueil .voir", "#carte-vue");
  await essai("les règles", "#accueil .voir-regles", "#regles");
  await essai("mes stats", "#accueil .mes-stats", "#stats");
  await essai("le panneau ♪", "#son-btn", "#volumes", "ouvert");
  const fiches = $$("#persos [data-fiche]");
  t.ok(fiches.length === 8, "8 fiches", fiches.length);
  for (const f of fiches) await essai(`la fiche ${f.dataset.fiche}`, f, "#fiche");
});
sc("room.reglages", 2, "room", "Niveau des bots et fin de partie", "un seul niveau allumé, celui cliqué, gardé pour la partie ; « Au temps » montre un curseur de minutes, gardé ; retour à « Aux points »", async (t) => {
  await t.attendre(() => $("#accueil [data-niveau]"), 15000, "les boutons de niveau");
  for (const n of $$("#accueil [data-niveau]").map((b) => b.dataset.niveau)) {
    t.clic(`#accueil [data-niveau="${n}"]`); await t.pause(150);
    const on = $$("#accueil [data-niveau].on").map((b) => b.dataset.niveau);
    t.ok(on.length === 1 && on[0] === n, `niveau ${n} : seul allumé`, on.join(","));
  }
  t.clic('#accueil [data-niveau="normal"]'); await t.pause(100);
  t.clic('#accueil .fin [data-m="temps"]'); await t.pause(150);
  const r = $("#accueil .fin input[type=range]");
  if (t.ok(r, "« Au temps » : un curseur de minutes")) { r.value = 7; r.dispatchEvent(new Event("input")); r.dispatchEvent(new Event("change")); await t.pause(150); t.ok(JSON.parse(sessionStorage.getItem("disc-fin") ?? "{}").min === 7, "7 min gardées", sessionStorage.getItem("disc-fin")); }
  t.clic('#accueil .fin [data-m="score"]'); await t.pause(150);
  t.ok($('#accueil .fin [data-m="score"].on'), "retour à « Aux points »");
});
sc("room.partie", 3, "room", "Une partie entière, puis une deuxième sans recharger", "3 2 1 ; la partie va au bout (accéléré) ; le récap s'affiche ; retour en room ; la 2e partie repart à zéro", async (t) => {
  await pretAJouer(t);
  for (const tour of [1, 2]) {
    let fin = null; const surFin = (e) => (fin = e.detail); addEventListener("tohu-fin", surFin, { once: true });
    await t.attendre(() => !$("#go").disabled, 15000, "« Jouer » actif");
    t.clic("#go"); const t0 = performance.now();
    await t.attendre(() => !document.body.classList.contains("accueil"), 8000, "la room s'efface");
    await t.pause(3600); // 3 2 1 Go
    const l = await images(120), g0 = performance.now();
    t.ok(med(l) <= BUDGET * 1.25, `partie ${tour} : images au départ (médiane)`, `${r1(med(l))} ms, pire ${r1(Math.max(...l))} ms`);
    const pts0 = [...window.points.values()].reduce((a, b) => a + b, 0);
    t.ok(pts0 === 0, `partie ${tour} : les points partent de zéro`, pts0);
    await vite(25 * 60, () => !!fin || !!$("#cine.on")); await t.attendre(() => !!fin, 15000, "la fin de la cérémonie");
    const gel = gels.filter(([s]) => s > t0 && s < g0).map(([, d]) => d);
    t.note(`partie ${tour} : gels pendant les 5 premières secondes`, gel.length ? `${gel.length}, le plus long ${Math.max(...gel)} ms` : "aucun");
    if (!t.ok(fin, `partie ${tour} : elle se termine`)) return;
    const pts = [...window.points].map(([c, n]) => [c.name, c.home, n]);
    t.note(`partie ${tour} : points`, pts.map(([n, , p]) => `${n} ${p}`).join(", "));
    t.ok(pts.every(([, , n]) => Number.isFinite(n) && n >= 0), `partie ${tour} : des points tous ≥ 0`);
    await t.attendre(() => $("#recap.on"), 25000, "le récap");
    t.ok(true, `partie ${tour} : le récap s'affiche`);
    t.clic("#recap .vers-room"); await t.attendre(() => document.body.classList.contains("accueil") && vu(room()), 8000, "le retour en room");
    t.ok(!$("#go").disabled, `partie ${tour} : retour en room, « Jouer » actif`);
  }
});

// ---- campagne 4 : les actions, sur la page ?debug (le studio face aux mannequins, rien ne se joue tout seul)
const ESP = ["Morse", "Manchot", "Fennec", "Varan", "Bouquetin", "Chouette", "Grenouille", "Lapin"]; // l'ordre de SPECIES, celui des boutons du debug
const SORT_DE = { Morse: "danse", Manchot: "glacon", Varan: "piment", Bouquetin: "boule", Chouette: "hypnose", Grenouille: "gonfle" }; // Fennec : les leurres ; Lapin : l'échange de place
const DUREE = { danse: 3, gonfle: 6, glacon: 4, piment: 3, boule: 3, hypnose: 4 }; // ce que disent les fiches
const corps = () => window.corps();
const neuf = async (k = 1) => { for (const b of window.folk) if (b.post && !b.dead) { Object.assign(b, { x: b.post.x, z: b.post.z, rush: null, sort: null }); b.g.position.set(b.x, b.g.position.y, b.z); } window.embody(k); window.me.fly = false; window.view(0, 30, 180); await image(); await image(); }; // un corps neuf, à pied, au bout de la place ; les mannequins à leur poste (un mannequin resté devant prend l'action à ma place)
const presse = (code) => dispatchEvent(new KeyboardEvent("keydown", { code, bubbles: true }));
sc("actions.sorts", 4, "debug", "Les 8 actions E touchent et durent ce que dit la fiche", "chaque mannequin lance son E sur moi : le bon sort (ou 2 leurres, ou l'échange de place), la carte « subi » qui le nomme, puis le sort fini à sa durée (+0,5 s)", async (t) => {
  for (const [k, n] of ESP.entries()) {
    await neuf(k === 0 ? 2 : 1); // pas le même mannequin que soi, pour la lisibilité
    const x0 = window.me.x, z0 = window.me.z, l0 = window.leurres.length;
    t.clic(`#debug [data-act="${k}"]`);
    if (n === "Fennec") { await t.attendre(() => window.leurres.length >= l0 + 2, 3000, "les leurres"); t.ok(window.leurres.length - l0 === 2, `${n} : deux leurres`, window.leurres.length - l0); continue; }
    if (n === "Lapin") { await t.attendre(() => Math.hypot(window.me.x - x0, window.me.z - z0) > 4, 3000, "l'échange"); t.ok(Math.hypot(window.me.x - x0, window.me.z - z0) > 4, `${n} : on a changé de place`, `${r1(Math.hypot(window.me.x - x0, window.me.z - z0))} m`); continue; }
    const k0 = SORT_DE[n];
    if (!(await t.attendre(() => corps()?.sort?.k === k0, 3000, `le sort ${k0}`))) continue;
    t.ok(true, `${n} : ${k0}`);
    const carte = $("#exploits .subi")?.textContent ?? "";
    t.ok(carte.includes("!"), `${n} : la carte du sort subi`, carte.slice(0, 80) || "absente");
    await vite(DUREE[k0] - 0.5);
    const encore = !!corps()?.sort;
    await vite(1);
    t.ok(encore && !corps()?.sort, `${n} : dure ${DUREE[k0]} s`, encore ? (corps()?.sort ? `encore là à +0,5 s (${r1(corps().sort.t)} s)` : "fini à l'heure") : "fini trop tôt");
  }
});
sc("actions.bouclier", 4, "debug", "M : la carte et le bouclier", "M ouvre la carte et le bouclier ; un sort reçu dessous ne prend pas ; fermé seul au bout de 20 s ; puis 60 s de recharge (M refusé, l'annonce le dit) ; M à nouveau permis après", async (t) => {
  await neuf();
  presse("KeyM"); await image();
  t.ok(window.shield.on && $("#grande")?.classList.contains("on"), "M : bouclier et grande carte");
  t.clic(`#debug [data-act="1"]`); await vite(1);
  t.ok(!corps().sort, "un glaçon sous le bouclier ne prend pas", corps().sort?.k);
  await vite(19.5);
  t.ok(!window.shield.on, "le bouclier tombe seul à 20 s", window.shield.on ? `encore ${r1(window.shield.t)} s` : "");
  presse("KeyM"); await image();
  t.ok(!window.shield.on && /recharge/i.test($("#annonce")?.textContent ?? document.body.innerText), "M refusé pendant la recharge, et dit");
  await vite(60.5);
  presse("KeyM"); await image();
  t.ok(window.shield.on, "M permis après 60 s");
  presse("KeyM");
});
sc("actions.armes", 4, "debug", "Chaque arme blesse", "l'arme de chaque espèce, reçue de face : la vie baisse ou un membre tombe ; cochée « coup fatal », elle tue", async (t) => {
  for (const [k, n] of ESP.entries()) {
    await neuf();
    const v0 = corps().life, m0 = corps().limbs.filter((l) => l.parent).length;
    t.clic(`#debug [data-hit="${k}"]`); await image(); await image();
    const v = corps().life, m = corps().limbs.filter((l) => l.parent).length;
    t.ok(v < v0 || m < m0 || corps().dead, `${n} : blesse`, `vie ${r1(v0)} → ${r1(v)}, membres ${m0} → ${m}`);
  }
  await neuf(); const fin = $("#debug .fin"); fin.checked = true;
  t.clic(`#debug [data-hit="0"]`); await image(); await image();
  t.ok(!!corps().dead, "coup fatal : on meurt"); fin.checked = false;
});
sc("actions.monument", 4, "debug", "Prendre un monument", "seul dans l'anneau : pris en 10 s (pas avant 9,5 s), +1 au preneur (3 avant le 05/12) ; tenu, +1 toutes les HOLD s (60 depuis le 05/12)", async (t) => {
  await neuf();
  const m = window.RINGS[0], card = corps().card, p0 = window.points.get(card) ?? 0;
  m.owner = null; m.prog = 0; m.by = null;
  window.view(m.x, m.z, 0); window.me.fly = false; await image();
  await vite(9.4); t.ok(!m.owner, "pas pris avant 10 s", m.owner?.name ?? `${Math.round(m.prog * 100)} %`);
  await vite(1); t.ok(m.owner === card, `pris en 10 s : ${m.name}`, m.owner?.name ?? `${Math.round(m.prog * 100)} %`);
  const p1 = window.points.get(card) ?? 0; t.ok(p1 - p0 === 1, "+1 à la prise", p1 - p0);
  const { HOLD } = (await import("./vignette.js")).REGLES;
  await vite(HOLD - 1.5); const pm = window.points.get(card) ?? 0; t.ok(pm === p1, `rien avant ${HOLD - 1} s`, `+${pm - p1}, ${m.owner === card ? "toujours à moi" : "perdu"}, tenu ${r1(m.held)} s`);
  await vite(1.7); const p2 = window.points.get(card) ?? 0; t.ok(p2 - p1 === 1, `+1 au bout de ${HOLD} s tenu`, p2 - p1);
});

sc("actions.parades", 4, "debug", "Les parades des sorts", "glaçon : chaque Espace ôte 0,5 s ; gonflé : chaque saut ôte 1 s ; sous le bouclier rien ne prend (vu dans actions.bouclier)", async (t) => {
  await neuf();
  t.clic(`#debug [data-act="1"]`); await t.attendre(() => corps()?.sort?.k === "glacon", 3000, "le glaçon");
  const g0 = corps().sort.t; for (let i = 0; i < 4; i++) presse("Space");
  t.ok(Math.abs(g0 - corps().sort.t - 2) < 0.1, "glaçon : 4 × Espace = −2 s", `${r1(g0)} → ${r1(corps().sort.t)} s`);
  await neuf();
  t.clic(`#debug [data-act="6"]`); await t.attendre(() => corps()?.sort?.k === "gonfle", 3000, "la gonfle");
  const f0 = corps().sort.t; presse("Space"); await image();
  t.ok(f0 - corps().sort.t > 0.9, "gonflé : un saut = −1 s", `${r1(f0)} → ${r1(corps().sort.t)} s`);
});
sc("actions.arme2", 4, "debug", "Les armes secondaires (R, essai)", "poupée de Pinpin : 6 épingles en 3 s, une par pièce (tête, 4 membres, torse : 6 chacune, la tête ×2, un cri chacune, rien caché derrière un mur), la vie baisse, la carte « Poupée vaudou » ; sous le bouclier rien ; écureuil de Croacroa : accroché, il mord 5 s de pièce en pièce (bras, tête, jambes, torse : un bout de chair en moins chacune), chaque saut ôte 1,5 s ; dentier, bébés manchots, cactus, broche, fromages, plume : chacun blesse 3 pièces ou plus de sa marque ; R sans cible : la poupée refuse sans rien dépenser, l'écureuil part quand même (20 s de recharge)", async (t) => {
  await neuf();
  let v0 = corps().life; t.clic(`#debug [data-r="7"]`);
  await t.attendre(() => window.armes2.length, 2000, "la poupée");
  const carte = $("#exploits .subi")?.textContent ?? "";
  await vite(3.6);
  const pins = (corps().hits ?? []).filter((h) => h.kind === 10);
  t.ok(pins.length === 6 && new Set(pins.map((h) => h.pc)).size === 6, "poupée : 6 épingles, une par pièce", pins.map((h) => h.pc).join(",") || "aucune");
  t.ok(v0 - corps().life > 30, "poupée : la vie baisse", `${r1(v0)} → ${r1(corps().life)}`);
  t.ok(carte.includes("Poupée vaudou"), "poupée : la carte du coup subi", carte.slice(0, 80) || "absente");
  await vite(1); t.ok(!window.armes2.length, "poupée : partie après la 6e épingle", window.armes2.length);
  await neuf(); presse("KeyM"); await image();
  v0 = corps().life; t.clic(`#debug [data-r="7"]`); await vite(3.5);
  t.ok(corps().life === v0, "poupée sous le bouclier : rien", `${r1(v0)} → ${r1(corps().life)}`); presse("KeyM"); await vite(1.5);
  await neuf();
  v0 = corps().life; t.clic(`#debug [data-r="6"]`);
  await t.attendre(() => window.armes2.some((a) => a.on > 0), 3000, "l'écureuil accroché");
  const a = window.armes2.find((x) => x.on > 0), o0 = a.on;
  t.ok(($("#exploits .subi")?.textContent ?? "").includes("Écureuil enragé"), "écureuil : la carte du coup subi");
  presse("Space"); await vite(0.1);
  t.ok(o0 - a.on > 1.5, "écureuil : un saut ôte 1,5 s", `${r1(o0)} → ${r1(a.on)} s`);
  await vite(4);
  const bites = (corps().hits ?? []).filter((h) => h.kind === 11);
  t.ok(v0 - corps().life > 8, "écureuil : ses morsures blessent", `${r1(v0)} → ${r1(corps().life)}, ${bites.length} morsures`);
  t.ok(new Set(bites.map((h) => h.pc)).size >= 3, "écureuil : il va de pièce en pièce, une morsure de chair chacune", bites.map((h) => h.pc).join(",") || "aucune");
  t.ok(!a.on, "écureuil : lâche prise à la fin", r1(a.on));
  await vite(1.5);
  for (const [nom, kind] of [["Dentier", 12], ["Bébés", 6], ["Cactus", 1], ["Broche", 3], ["fromages", 4], ["Art", 13]]) { // the 6 other powers: each wounds 3 pieces or more, its own mark
    await neuf(7); v0 = corps().life;
    const btn = [...document.querySelectorAll("#debug [data-r]")].find((x) => x.textContent.includes(nom));
    if (!t.ok(!!btn, `${nom} : le bouton debug`)) continue;
    btn.click(); await vite(9);
    const m = (corps().hits ?? []).filter((h) => h.kind === kind);
    t.ok(new Set(m.map((h) => h.pc)).size >= 3 && v0 > corps().life, `${nom} : blesse 3 pièces ou plus, sa marque`, `${r1(v0)} → ${r1(corps().life)}, pièces ${m.map((h) => h.pc).join(",") || "aucune"}`);
    await vite(1);
  }
  await neuf(8); window.view(0, 30, 0); await image(); presse("KeyR"); await image();
  t.ok(!$(".act.a2 .sec")?.textContent, "Pinpin sans cible : R ne dépense rien", $(".act.a2 .sec")?.textContent);
  await neuf(7); window.view(0, 30, 0); await image(); presse("KeyR"); await image();
  t.ok($(".act.a2 .sec")?.textContent === "20" && window.armes2.length === 1, "Croacroa sans cible : l'écureuil part, 20 s de recharge", $(".act.a2 .sec")?.textContent);
  await vite(2);
});
sc("actions.orbe", 4, "debug", "L'orbe et le monstre", "l'orbe apparaît libre ; on la prend en marchant dessus ; dans un anneau qui n'est pas à soi rien ; dans un anneau à soi le monstre se réveille, l'orbe repart pour 2 min ; le monstre frappe puis se rendort ; l'orbe revient", async (t) => {
  await neuf();
  const o = window.orb, m = window.RINGS[1], card = corps().card;
  window.spawnOrb(); t.ok(o.state === "free", "l'orbe apparaît", o.state);
  window.view(o.x, o.z, 0); window.me.fly = false; await vite(0.2);
  if (!t.ok(o.state === "held" && o.by === corps(), "prise en marchant dessus", o.state)) return;
  m.owner = null; window.view(m.x, m.z, 0); window.me.fly = false; await vite(0.2);
  t.ok(!window.fury(), "anneau neutre : rien ne se réveille");
  m.owner = card; await vite(0.2);
  const f = window.fury();
  t.ok(!!f && o.state === "wait", "anneau à soi : le monstre se réveille", f ? `${f.mon.name} → ${f.zone}` : o.state);
  t.ok(Math.abs(o.t - 120) < 1, "l'orbe repart pour 2 min", r1(o.t));
  await vite(5 + 3 + 0.5); t.ok(!window.fury(), "le monstre se rendort après 5 s d'alerte et 3 s de coups");
  await vite(120); t.ok(o.state === "free", "l'orbe revient", o.state);
});
sc("actions.bonus", 4, "debug", "Les bonus de la carte", "marcher sur un bonus le prend (2 min, ou tout de suite pour la greffe) ; il revient 60 s plus tard", async (t) => {
  await neuf();
  const o = window.boons.find((b) => b.gone <= 0) ?? window.boons[0], kind = o.kind;
  window.view(o.x, o.z, 0); window.me.fly = false; await vite(0.2);
  t.ok(o.gone > 0, `${kind} pris`, `revient dans ${r1(o.gone)} s`);
  const b = corps().boon; t.ok(kind === "greffe" || (b?.kind === kind && Math.abs(b.t - 120) < 1), `${kind} : actif 2 min`, b ? `${b.kind} ${r1(b.t)} s` : "rien");
  window.view(0, 30, 180); await vite(60.5); t.ok(o.gone <= 0, "il revient au bout de 60 s", r1(o.gone));
  const k1 = o.kind, m1 = o.m; await vite(1);
  t.ok(o.m.scale.x > 0.95 && o.m.visible, "revenu à sa taille, visible", `×${r1(o.m.scale.x)}`); // B-012: stuck just under 0, it stayed 1 % tall
  t.ok(o.kind === k1 && o.m === m1, "revenu une seule fois", o.m === m1 ? "" : o.kind === k1 ? "nouveau jeton à chaque tick" : `${k1} → ${o.kind}`);
});
sc("actions.risques", 4, "debug", "Les 5 zones à risque", "chacune s'annonce, frappe puis se termine seule, sans erreur", async (t) => {
  const R = window.risques;
  for (const [i, z] of R.ZR.entries()) {
    await neuf();
    t.clic(`#debug [data-risk="${i}"]`); await image();
    t.ok(R.risks.some((r) => r.i === i), `${z.name} : lancée`, /⚠/.test($("#annonce")?.textContent ?? "") ? "annoncée" : "pas d'annonce");
    let s = 0; while (R.risks.some((r) => r.i === i) && s < 180) { await vite(5); s += 5; }
    t.ok(!R.risks.some((r) => r.i === i), `${z.name} : finie seule`, `${s} s`);
  }
});

sc("actions.tremplins", 4, "debug", "Chaque tremplin", "posé sur un tremplin, on atterrit à moins de 2 m de sa cible, vivant, en moins de 2,6 s", async (t) => {
  const mauvais = [];
  for (const [i, p] of window.pads.entries()) {
    await neuf(); window.view(p.x, p.z, 0); window.me.fly = false;
    await pause(2600); // en vrai temps : vite() n'avance que le monde (kit.ticks), le joueur bouge dans frame()
    const d = Math.hypot(window.me.x - p.tx, window.me.z - p.tz);
    if (d > 2 || corps().dead) mauvais.push(`n° ${i} (${r1(p.x)}, ${r1(p.z)}) : ${corps().dead ? "mort" : `${r1(d)} m de la cible`}`);
  }
  t.ok(!mauvais.length, `${window.pads.length} tremplins`, mauvais.join(" ; ") || "tous justes");
});

// ---- campagne 5 : les morts
const MORTS_N = 13, MORT = 6.5; // morts.js (1–13), poc/corps.js
sc("morts.cycle", 5, "debug", "Les 13 morts d'un mannequin, et son retour", "chaque mort tient 6,5 s (encore à terre à 6,2 s), puis le mannequin revient entier à son poste, la vie pleine", async (t) => {
  const mauvais = [];
  for (let m = 1; m <= MORTS_N; m++) {
    await neuf();
    const b = window.folk[m % window.folk.length];
    window.die(b, "shot", { mort: m, vx: 0, vz: 1 });
    await vite(MORT - 0.3); const encore = !!b.dead;
    await vite(0.6);
    if (!encore || b.dead || !(b.life > 0) || b.limp?.length || Math.hypot(b.x - b.post.x, b.z - b.post.z) > 0.5) mauvais.push(`${m} ${b.card.name} : ${!encore ? "relevé trop tôt" : b.dead ? "encore à terre" : !(b.life > 0) || b.limp?.length ? `vie ${b.life}, ${b.limp?.length ?? 0} boiterie` : "pas à son poste"}`);
  }
  t.ok(!mauvais.length, `${MORTS_N} morts`, mauvais.join(" ; ") || "toutes à 6,5 s");
});
sc("morts.joueur", 5, "debug", "Ma mort et mon retour", "coup fatal : « Retour dans N » à l'écran, le décompte descend, je reviens en ≤ 7 s, la vie pleine, l'écran de mort parti", async (t) => {
  await neuf(); const vie = corps().life, fin = $("#debug .fin"); fin.checked = true;
  t.clic(`#debug [data-hit="3"]`); fin.checked = false; const t0 = performance.now();
  await t.attendre(() => $("#hud")?.classList.contains("mortcam"), 2000, "l'écran de mort");
  await pause(500); const a = $("#retour b")?.textContent;
  await pause(2000); const b = $("#retour b")?.textContent;
  t.ok(/Retour dans \d/.test(a) && a !== b, "le décompte s'affiche et descend", `${a} → ${b}`);
  await t.attendre(() => !corps().dead, 9000, "le retour");
  const s = (performance.now() - t0) / 1000; await image(); await image();
  t.ok(s <= 7.2, "revenu en ≤ 7 s", `${r1(s)} s`);
  t.ok(corps().life === vie && !$("#hud").classList.contains("mortcam"), "vie pleine, écran de mort parti", `${corps().life}/${vie}`);
});

// ---- campagne 7 : l'équilibre en parties (les duels 1 contre 1 sont au banc 6 Équilibre)
sc("equilibre.parties", 7, "room", "Parties à 8 : qui marque, qui gagne ?", "N parties accélérées (?n=, 24 par défaut : à 8 la part d'une espèce n'est que du bruit), mon animal change à chaque fois et je reste immobile : la part des points de combat de chaque espèce (bots seuls ; les monuments payent celui qui l'a pris, c'est un rôle, pas une force) entre 8 et 18 % ; aucune équipe ne gagne plus de la moitié des parties", async (t) => {
  await pretAJouer(t);
  const N = +(new URLSearchParams(location.search).get("n") ?? 24), pts = {}, mon = {}, nb = {}, gagne = {}, dur = [], morts = [], payes = [], COMBAT = ["kill", "push", "limb", "total", "feat", "essence"]; // a kill pays on its essence, taken up (« essence »)
  for (let k = 0; k < N; k++) {
    const p = $$("#persos .p")[k % 8]; if (p && !p.classList.contains("mien")) { p.click(); await t.pause(200); if (bots() < 7) t.clic("#tous"); }
    let fin = null; addEventListener("tohu-fin", (e) => (fin = e.detail), { once: true });
    await t.attendre(() => !$("#go").disabled, 15000, "« Jouer » actif");
    t.clic("#go"); await t.attendre(() => !document.body.classList.contains("accueil"), 8000, "la room s'efface");
    await t.pause(3600);
    await vite(25 * 60, () => !!fin || !!$("#cine.on")); await t.attendre(() => !!fin, 15000, "la fin de la cérémonie");
    if (!t.ok(fin, `partie ${k + 1} : finie`)) return;
    for (const r of fin.rows) if (r.bot) { const par = r.par ?? {}; pts[r.name] = (pts[r.name] ?? 0) + COMBAT.reduce((a, k) => a + (par[k] ?? 0), 0); mon[r.name] = (mon[r.name] ?? 0) + (par.take ?? 0) + (par.hold ?? 0); nb[r.name] = (nb[r.name] ?? 0) + 1; }
    gagne[fin.team] = (gagne[fin.team] ?? 0) + 1; dur.push(fin.minutes);
    morts.push(fin.rows.reduce((a, r) => a + (r.deaths ?? 0), 0)); payes.push(fin.rows.reduce((a, r) => a + (r.par?.essence ?? 0), 0));
    await t.attendre(() => $("#recap.on"), 25000, "le récap"); t.clic("#recap .vers-room");
    await t.attendre(() => document.body.classList.contains("accueil") && vu(room()), 8000, "le retour en room");
  }
  const moy = Object.fromEntries(Object.entries(pts).map(([n, p]) => [n, p / nb[n]])), tot = Object.values(moy).reduce((a, b) => a + b, 0);
  for (const [n, m] of Object.entries(moy).sort((a, b) => b[1] - a[1])) { const part = (100 * m) / tot; t.ok(part >= 8 && part <= 18, `${n} : ${Math.round(part)} % des points de combat`, `${r1(m)} pts de combat et ${r1(mon[n] / nb[n])} de monuments par partie, sur ${nb[n]} parties`); }
  for (const [e, g] of Object.entries(gagne)) t.ok(g <= N / 2, `équipe ${e} : ${g} victoire${g > 1 ? "s" : ""} sur ${N}`);
  t.note("durée des parties (min de jeu)", dur.map(r1).join(", "));
  t.note("morts par partie / points d'essences ramassées", morts.map((m, k) => `${m}/${r1(payes[k])}`).join(", "));
});

// ---- campagne 8 : la perf
sc("perf.scenes", 8, "debug", "Les scènes du banc Perf, à la résolution choisie", "chaque scène (fontaine, rue, porte, campagne, combat à 8 dont 4 mourants) sous 16,7 ms par image, le GPU attendu ; appels de dessin notés", async (t) => {
  await neuf();
  const ratio = window.renderer.getPixelRatio();
  t.note("résolution", `×${r1(ratio)} (${innerWidth}×${innerHeight})`);
  for (let i = 0; i < 5; i++) {
    await window.perfStage(i); for (let k = 0; k < 20; k++) await image();
    const ms = med([0, 1, 2].map(() => window.bench(40, 1 / 60))); window.renderer.info.reset(); window.bench(1, 0); const d = window.drawn(); // one image's count: perf.js stops the auto reset
    t.ok(ms <= BUDGET, `scène ${i + 1} : ${r1(ms)} ms`, `${d.calls} appels, ${r1(d.triangles / 1e6)} M triangles`);
  }
  window.view(0, 30, 180);
});
sc("perf.partie", 8, "room", "Une partie en vrai temps : pas d'à-coup", "30 s de vraie partie à 8 bots : médiane ≤ 16,7 ms, 99 % des images ≤ 33 ms, aucune > 50 ms hors les 2 premières secondes", async (t) => {
  await pretAJouer(t);
  t.clic("#go"); await t.attendre(() => !document.body.classList.contains("accueil"), 8000, "la room s'efface");
  await t.pause(5600); // 3 2 1, puis 2 s
  const l = await images(1800), gros = l.filter((x) => x > 50);
  t.ok(med(l) <= BUDGET * 1.05, "médiane", `${r1(med(l))} ms`);
  t.ok(q(l, 0.99) <= 33.4, "99 % des images", `${r1(q(l, 0.99))} ms`);
  t.ok(!gros.length, "aucune image > 50 ms", gros.length ? `${gros.length} : ${gros.slice(0, 8).map(Math.round).join(", ")} ms` : "");
  // la partie continue : perf.memoire, lancé à la suite, la finit
});
sc("perf.memoire", 8, "room", "Pas de fuite d'une partie à l'autre", "4 parties de suite (accélérées, ?parties=N) : géométries, textures et tas JS (après gc) au retour en room ne montent pas d'une partie à l'autre (+10 % au plus entre la 2e et la dernière)", async (t) => {
  if (document.body.classList.contains("accueil")) await pretAJouer(t);
  const relevés = [];
  const N = +(new URLSearchParams(location.search).get("parties") ?? 4);
  for (let k = 0; k < N; k++) {
    let fin = null; addEventListener("tohu-fin", (e) => (fin = e.detail), { once: true });
    if (document.body.classList.contains("accueil")) { await t.attendre(() => !$("#go").disabled, 15000, "« Jouer » actif"); t.clic("#go"); await t.attendre(() => !document.body.classList.contains("accueil"), 8000, "la room s'efface"); await t.pause(3600); }
    await vite(25 * 60, () => !!fin || !!$("#cine.on")); await t.attendre(() => !!fin, 15000, "la fin de la cérémonie");
    if (!t.ok(fin, `partie ${k + 1} : finie`)) return;
    await t.attendre(() => $("#recap.on"), 25000, "le récap"); t.clic("#recap .vers-room");
    await t.attendre(() => document.body.classList.contains("accueil") && vu(room()), 8000, "le retour en room");
    await t.pause(1500); window.gc?.(); await t.pause(300); // gc: Chrome launched with --js-flags=--expose-gc (recette.mjs), else the heap read is whatever is not yet collected
    const m = window.renderer.info.memory;
    relevés.push({ geo: m.geometries, tex: m.textures, tas: Math.round((performance.memory?.usedJSHeapSize ?? 0) / 1e6) });
  }
  t.note("au retour de chaque partie", relevés.map((r) => `${r.geo} géo, ${r.tex} tex, ${r.tas} Mo`).join(" · "));
  if (!window.gc) t.note("tas JS sans gc() forcé", "lancer Chrome avec --js-flags=--expose-gc pour un relevé juste");
  const b = relevés[1], d = relevés.at(-1);
  for (const k of ["geo", "tex", "tas"]) t.ok(d[k] <= b[k] * 1.1 + 2, `${{ geo: "géométries", tex: "textures", tas: "tas JS" }[k]} stables`, `${b[k]} → ${d[k]}`);
});
sc("perf.fige", 8, "room", "Le décor figé ne bouge jamais", "le décor immobile a ses matrices figées (B-011, ?fige=0 pour comparer) : 9 min de partie accélérée (3 zones à risque) puis 20 s en vrai temps, aucun objet figé n'a bougé ni reçu d'enfant ; s'il bouge, il lui faut userData.moves là où il est construit", async (t) => {
  const F = window.figes ?? [];
  if (!t.ok(F.length > 0, "du décor est figé", `${F.length} objets du monde`)) return;
  const sig = (o) => { const l = []; o.traverse((x) => l.push(x.position.toArray().concat(x.quaternion.toArray(), x.scale.toArray()).map((v) => v.toFixed(3)).join())); return l.join("|"); };
  const nom = (o) => `${o.name || o.userData.cat || o.type} (${o.type}, ${o.children.length} enfants, en ${o.position.toArray().map(Math.round)})`;
  const avant = F.map(sig);
  await pretAJouer(t);
  let fin = null; addEventListener("tohu-fin", (e) => (fin = e.detail), { once: true });
  t.clic("#go"); await t.attendre(() => !document.body.classList.contains("accueil"), 8000, "la room s'efface"); await t.pause(3600);
  let joue = 0; const compte = (dt) => (joue += dt); window.ticks.push(compte);
  await vite(9 * 60, () => !!fin);
  window.ticks.splice(window.ticks.indexOf(compte), 1);
  if (!fin) await t.pause(20000); // and 20 s in real time: what frame() moves (the eye, the sun, the walker)
  t.note("joué", `${Math.round(joue / 60)} min de partie${fin ? " (finie)" : ""}`);
  const bouges = F.filter((o, k) => sig(o) !== avant[k]);
  t.ok(!bouges.length, "aucun objet figé n'a bougé", bouges.length ? bouges.slice(0, 8).map(nom).join(", ") : `${F.length} vérifiés`);
  await vite(25 * 60, () => !!fin || !!$("#cine.on")); await t.attendre(() => !!fin, 15000, "la fin de la cérémonie"); // back in the room for the next scenario (son.evenements found the game still running)
  await t.attendre(() => $("#recap.on"), 25000, "le récap"); t.clic("#recap .vers-room");
  await t.attendre(() => document.body.classList.contains("accueil") && vu(room()), 8000, "le retour en room");
});

// ---- campagne 10 : le son (mesuré, pas écouté : les tests tournent son coupé)
sc("son.evenements", 10, "room", "Chaque bruitage appelé existe, et presque tous sonnent en partie", "2 parties accélérées : tout nom joué par le jeu est dans la table des sons (sinon : silence) ; la liste de ceux jamais entendus, à relire", async (t) => {
  const S = window.sons, j = S.joue, vus = new Map();
  S.joue = (ev, ...a) => { vus.set(ev, (vus.get(ev) ?? 0) + 1); return j(ev, ...a); };
  try {
    await pretAJouer(t);
    for (let k = 0; k < 2; k++) {
      let fin = null; addEventListener("tohu-fin", (e) => (fin = e.detail), { once: true });
      await t.attendre(() => !$("#go").disabled, 15000, "« Jouer » actif"); t.clic("#go");
      await t.attendre(() => !document.body.classList.contains("accueil"), 8000, "la room s'efface"); await t.pause(3600);
      await vite(25 * 60, () => !!fin || !!$("#cine.on")); await t.attendre(() => !!fin, 15000, "la fin de la cérémonie");
      await t.attendre(() => $("#recap.on"), 25000, "le récap"); t.clic("#recap .vers-room");
      await t.attendre(() => document.body.classList.contains("accueil") && vu(room()), 8000, "le retour en room");
    }
  } finally { S.joue = j; }
  const table = new Set(S.liste()), inconnus = [...vus.keys()].filter((e) => !table.has(e)), jamais = [...table].filter((e) => !vus.has(e));
  t.ok(!inconnus.length, "aucun nom inconnu", inconnus.join(", "));
  t.note(`entendus : ${table.size - jamais.length} sur ${table.size}`, `jamais : ${jamais.join(", ")}`);
  t.note("les plus fréquents", [...vus].sort((a, b) => b[1] - a[1]).slice(0, 8).map(([e, n]) => `${e} ${n}`).join(", "));
});

// ---- le déroulé
export const recette = (() => {
  const page = new URLSearchParams(location.search).has("debug") ? "debug" : "room";
  const etat = { scenarios: S, resultats: [], fini: false, page };
  const panneau = Object.assign(document.createElement("div"), { id: "recette" });
  const css = `#recette { position: fixed; left: 12px; top: 64px; z-index: 2000; width: 420px; max-height: calc(100vh - 80px); overflow: auto; padding: 10px 12px; border-radius: 14px; background: #1c1626ee; color: #fff; font: 500 12px/1.4 Fredoka, system-ui, sans-serif; }
#recette b { color: #ffd84a; } #recette .ok { color: #8fe08f; } #recette .ko { color: #ff9a8a; } #recette .note { color: #c9bfdc; } #recette div { margin: 2px 0; } #recette small { color: #c9bfdc; }`;
  const montre = () => { panneau.innerHTML = `<b>Recette</b> ${etat.fini ? "finie" : "en cours…"}${etat.resultats.map((r) => `<div><span class="${r.ok ? "ok" : "ko"}">${r.ok ? "✓" : "✗"}</span> <b>${r.id}</b> ${r.nom} <small>${r1(r.ms / 1000)} s</small>${r.lignes.filter((l) => l[0] !== "ok").map(([k, m, d]) => `<div class="${k}">· ${m}${d ? ` : ${d}` : ""}</div>`).join("")}</div>`).join("")}`; };
  const jouer = async (quoi) => {
    const l = quoi === "tout" ? S : S.filter((s) => quoi.split(",").some((q) => s.id === q || s.id.startsWith(`${q}.`) || String(s.c) === q)); // a,b: several in a row (perf.fige then son.evenements)
    if (!document.getElementById("recette")) { document.head.append(Object.assign(document.createElement("style"), { textContent: css })); document.body.append(panneau); }
    for (const s of l) {
      if (s.page !== "toutes" && s.page !== page) continue;
      const r = { id: s.id, nom: s.nom, oracle: s.oracle, c: s.c, ok: true, lignes: [], quand: Date.now() }, t0 = performance.now(), k0 = consoleLue().at(-1)?.t ?? -1;
      try { await s.run(outil(r)); } catch (e) { r.ok = false; r.lignes.push(["ko", "le scénario a planté", String(e?.message ?? e)]); }
      const err = consoleLue().filter((x) => x.t > k0 && (x.k === "error" || x.k === "erreur"));
      if (s.id !== "base.erreurs" && err.length) { r.ok = false; r.lignes.push(["ko", "erreurs console pendant le scénario", err.map((x) => x.m).join(" | ").slice(0, 400)]); }
      r.ms = performance.now() - t0;
      etat.resultats.push(r); garde({ ...derniers(), [s.id]: r }); montre();
    }
    etat.fini = true; montre();
    return etat.resultats;
  };
  return Object.assign(etat, { jouer });
})();
window.recette = recette;
