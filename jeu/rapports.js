// Debug reports (user 02/12: « un bouton "send to host" … des infos utiles sur la machine pour débuguer les pb (perf et bugs du jeu donc la console) … le host reçoit ça en json
// et peut le copier … il ouvre le mode debug et a une table avec les rapports reçus »). Imported first by monde.html: the console and the errors are kept from the start.
const MAX_LOG = 100, MAX_LEN = 300, MAX_KEPT = 20, KEY = "disc-rapports";
const log = [], t0 = performance.now();
const keep = (k, args) => {
  const m = args.map((a) => (a instanceof Error ? `${a.message}\n${a.stack ?? ""}` : typeof a === "string" ? a : (() => { try { return JSON.stringify(a); } catch { return String(a); } })())).join(" ");
  log.push({ t: Math.round(performance.now() - t0), k, m: m.length > MAX_LEN ? `${m.slice(0, MAX_LEN)}…` : m });
  if (log.length > MAX_LOG) log.shift();
};
for (const k of ["log", "info", "warn", "error"]) { const was = console[k]; console[k] = (...a) => { keep(k, a); was.apply(console, a); }; }
addEventListener("error", (e) => { keep("erreur", [`${e.message} @ ${e.filename}:${e.lineno}:${e.colno}`, e.error?.stack ?? ""]); plante(e.error ?? e.message, `${e.filename}:${e.lineno}`); });
addEventListener("unhandledrejection", (e) => { keep("erreur", ["promesse rejetée :", e.reason]); plante(e.reason, "promesse"); });
// the main thread's freezes (≥ 50 ms, the browser's « long tasks »), [start, length] in ms: the recette (recette.js) checks the loading and the play with them
export const gels = [];
try { new PerformanceObserver((l) => { for (const e of l.getEntries()) gels.push([Math.round(e.startTime), Math.round(e.duration)]); if (gels.length > 3000) gels.splice(0, 1000); }).observe({ type: "longtask", buffered: true }); } catch {}

// the machine, as far as a browser tells it
export const machine = (renderer) => {
  const gl = renderer?.getContext(), dbg = gl?.getExtension("WEBGL_debug_renderer_info");
  return {
    navigateur: navigator.userAgent, plateforme: navigator.userAgentData?.platform ?? navigator.platform, langue: navigator.language,
    coeurs: navigator.hardwareConcurrency, memoireGo: navigator.deviceMemory, ecran: [screen.width, screen.height], fenetre: [innerWidth, innerHeight], dpr: devicePixelRatio,
    gpu: dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : gl?.getParameter(gl.RENDERER), webgl: gl?.getParameter(gl.VERSION), texMax: gl?.getParameter(gl.MAX_TEXTURE_SIZE),
  };
};
export const consoleLue = () => log.slice();

// the host's store (localStorage: the ?debug page, opened after, reads it); the newest first, a few only (a report is ~30 KB)
export const lus = () => { try { return JSON.parse(localStorage.getItem(KEY)) ?? []; } catch { return []; } };
export const garder = (r) => { const l = [r, ...lus()].slice(0, MAX_KEPT); try { localStorage.setItem(KEY, JSON.stringify(l)); } catch { try { localStorage.setItem(KEY, JSON.stringify(l.slice(0, 5))); } catch {} } };
export const vider = () => { try { localStorage.removeItem(KEY); } catch {} };

// copy to the clipboard; refused (an http address on the network is not a secure context): the text shown selected, to copy by hand
export const copier = async (text, where) => {
  const ok = await (navigator.clipboard?.writeText(text).then(() => true, () => false) ?? false);
  if (!ok && where) { const ta = Object.assign(document.createElement("textarea"), { value: text, readOnly: true, style: "width:100%;height:120px;font:11px monospace" }); where.append(ta); ta.select(); }
  return ok;
};

// The machine's own store, one IndexedDB per version of the game (user 02/12: « faudrait versionner ça → ça doit pas être rétrocompatible → quand on change la version du jeu
// → c'est normal de partir de 0 »): VERSION goes up BY HAND when the rules or the points change; the next load starts an empty base and deletes the older ones.
// Two stores: « historique », every game played on this machine (its recap, whose first name played it), and « diagnostic », the host's « Diagnostic auto » games
export const VERSION = 1;
const NOM = `tohu-v${VERSION}`;
let ouverte = null;
const base = () => (ouverte ??= new Promise((ok, ko) => {
  const r = indexedDB.open(NOM, 2); // 2: the « plantages » store added (06/12), the others kept
  r.onupgradeneeded = () => { for (const s of ["historique", "diagnostic", "plantages"]) if (!r.result.objectStoreNames.contains(s)) r.result.createObjectStore(s, { keyPath: "id" }); };
  r.onsuccess = () => ok(r.result); r.onerror = () => { ouverte = null; ko(r.error); };
  indexedDB.databases?.().then((l) => { for (const d of l) if (/^tohu-/.test(d.name) && d.name !== NOM) indexedDB.deleteDatabase(d.name); }).catch(() => {}); // the other versions: gone
  navigator.storage?.persist?.().catch(() => {}); // asks the browser not to clear it when the disk runs short
}));
const fait = (t) => new Promise((ok, ko) => { t.oncomplete = ok; t.onerror = t.onabort = () => ko(t.error); });
const tout = async (store) => { const r = (await base()).transaction(store).objectStore(store).getAll(); return new Promise((ok, ko) => { r.onsuccess = () => ok(r.result.sort((a, b) => b.id - a.id)); r.onerror = () => ko(r.error); }); };

// « Diagnostic auto » (user 02/12): the host keeps each networked game's readings, every player's (a game ≈ 0.5 MB, too big for localStorage); the last 10 games
const MAX_PARTIES = 10;
export const partieGarder = async (p) => {
  const t = (await base()).transaction("diagnostic", "readwrite"), s = t.objectStore("diagnostic");
  s.put(p);
  s.getAllKeys().onsuccess = (e) => { for (const k of e.target.result.sort((a, b) => b - a).slice(MAX_PARTIES)) s.delete(k); };
  await fait(t);
};
export const partiesLues = () => tout("diagnostic");
export const partiesVider = async () => { const t = (await base()).transaction("diagnostic", "readwrite"); t.objectStore("diagnostic").clear(); await fait(t); };

// the games played on this machine (user 02/12: « garder un historique des parties jouées … que chaque joueur ait ses statistiques globales … les stats par perso »): ≈ 3 KB each, all kept
export const joueeGarder = async (h) => { const t = (await base()).transaction("historique", "readwrite"); t.objectStore("historique").put(h); await fait(t); };
export const historiqueLu = () => tout("historique");

// the crashes (user 06/12: « quand on plante pouvoir catch l'exception pour la mettre dans la db (et pouvoir afficher ces logs d'erreur en mode debug) »): every uncaught error and every
// exception the game's loop caught (vignette.js: one tick failing no longer stops the frames), kept on this machine with what was going on; the same one again only counts (fois)
const MAX_PLANTAGES = 50;
let quoiDe = () => null; // the game tells what was going on (vignette.js)
export const contexte = (f) => (quoiDe = f);
const vus = new Map();
export const plante = (err, ou = "") => {
  const m = String(err?.message ?? err ?? "?").slice(0, 400), pile = String(err?.stack ?? "").slice(0, 2000), cle = `${m}|${pile.split("\n")[1] ?? ou}`, now = Date.now();
  let p = vus.get(cle);
  if (p) { p.fois++; p.dernier = new Date(now).toISOString(); if (now - p.ecrit < 5000) return; } // a crash every frame: counted, written every 5 s
  else {
    let jeu = null; try { jeu = quoiDe(); } catch {}
    vus.set(cle, (p = { id: now + Math.random(), date: new Date(now).toISOString(), dernier: new Date(now).toISOString(), fois: 1, version: VERSION, page: location.pathname + location.search, ou, m, pile, jeu, console: log.slice(-15) }));
  }
  p.ecrit = now;
  base().then((b) => { const t = b.transaction("plantages", "readwrite"), s = t.objectStore("plantages"); s.put(p); s.getAllKeys().onsuccess = (e) => { for (const k of e.target.result.sort((a, b) => b - a).slice(MAX_PLANTAGES)) s.delete(k); }; }).catch(() => {});
};
export const plantagesLus = () => tout("plantages");
export const plantagesVider = async () => { const t = (await base()).transaction("plantages", "readwrite"); t.objectStore("plantages").clear(); await fait(t); vus.clear(); };
