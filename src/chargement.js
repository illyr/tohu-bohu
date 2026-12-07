// A loading screen with a real progress: named steps, each weighing what it took last time on this machine.
// A GPU builds a shader the first time it meets its text (seconds, once per kind of target), then keeps it on disk:
// give `cle` the shader text and a changed text counts as a cold start, with the cold times.
// The page stays alive meanwhile only if each step lets go of the main thread (programme() and gpuFini() below do).
// Except while the GPU builds a pipeline (Chrome on Metal, measured 9 s): nothing reaches the screen, not even CSS. Such a step says `fige: true`,
// and the screen warns before it starts.

// ---- the pure part (tested): times to expect, and the share done
const hash = (s) => { let h = 2166136261; for (let k = 0; k < s.length; k++) h = Math.imul(h ^ s.charCodeAt(k), 16777619); return (h >>> 0).toString(36); };
// memo: what was stored last time, or null. Each step: { nom, ms: [cold, warm] }, the times to expect on a first run
export const prevoir = (memo, cle, etapes) => {
  const froid = !memo || memo.cle !== cle, vu = (froid ? memo?.froid : memo?.chaud) ?? {};
  return { froid, ms: etapes.map((e) => vu[e.nom] ?? e.ms[froid ? 0 : 1]) };
};
// the share done (0..1): the steps over, and the current one by its time spent against the time expected, never past 97 % of it
export const part = (ms, k, ecoule) => {
  const tout = ms.reduce((a, b) => a + b, 0) || 1, avant = ms.slice(0, k).reduce((a, b) => a + b, 0);
  return k >= ms.length ? 1 : (avant + Math.min(ecoule / (ms[k] || 1), 0.97) * ms[k]) / tout;
};
// what to store: the times just taken, under cold or warm
export const retenir = (memo, cle, froid, etapes, pris) => {
  const m = { cle, froid: { ...memo?.froid }, chaud: { ...memo?.chaud } };
  etapes.forEach((e, k) => { m[froid ? "froid" : "chaud"][e.nom] = Math.round(pris[k]); });
  return m;
};

// ---- the screen
const CSS = `
@font-face { font-family: "Lilita One"; src: url(${new URL("../maquettes/fonts/lilita-one.woff2", import.meta.url)}) format("woff2"); }
@font-face { font-family: "Fredoka"; src: url(${new URL("../maquettes/fonts/fredoka.woff2", import.meta.url)}) format("woff2"); font-weight: 300 700; }
@font-face { font-family: "Shantell Sans"; src: url(${new URL("../maquettes/fonts/shantell-sans.woff2", import.meta.url)}) format("woff2"); font-weight: 300 800; }
.chg { position: fixed; inset: 0; z-index: 1000; display: grid; place-items: center; background: radial-gradient(circle at 50% 40%, #2e2440, #16111f 70%); color: #f6f2ff; font: 500 15px/1.4 Fredoka, system-ui, sans-serif; transition: opacity 0.4s; }
.chg.fin { opacity: 0; pointer-events: none; }
.chg-boite { width: min(440px, calc(100vw - 32px)); padding: 22px 22px 18px; border-radius: 18px; background: #ffffff0f; border: 1px solid #ffffff2e; backdrop-filter: blur(6px); }
.chg h2 { margin: 0 0 28px; font: 500 44px/0.9 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; letter-spacing: -0.5px; color: #fff1cc; } /* the game title, as in the room (02/12) */
.chg-ligne { display: flex; justify-content: space-between; gap: 12px; margin-bottom: 8px; }
.chg-etape { color: #f6f2ff; }
.chg-pc { color: #ffd84a; font-variant-numeric: tabular-nums; }
.chg-barre { height: 12px; border-radius: 6px; background: #ffffff14; border: 1px solid #ffffff2e; overflow: hidden; }
.chg-plein { height: 100%; width: 100%; border-radius: 6px; background: linear-gradient(90deg, #ffb13b, #ffd84a); transform: scaleX(0); transform-origin: left; }
.chg-deco { display: flex; justify-content: center; gap: 6px; margin: -4px 0 14px; }
.chg-deco img { width: 44px; height: 44px; object-fit: contain; animation: chg-saut 1.6s ease-in-out infinite; filter: drop-shadow(0 3px 2px #0006); }
@keyframes chg-saut { 0%, 60%, 100% { transform: translateY(0) rotate(0); } 25% { transform: translateY(-14px) rotate(-6deg); } 40% { transform: translateY(0) rotate(4deg) scaleY(0.9); } }
.chg-note { margin: 12px 0 0; min-height: 1.4em; color: #c9bfdc; font-size: 13px; }
.chg-erreur { color: #ff8a8a; white-space: pre-wrap; font: 12px/1.4 ui-monospace, monospace; max-height: 40vh; overflow: auto; }
`;
const tps = (ms) => (ms < 1500 ? "un instant" : `≈ ${Math.round(ms / 1000)} s`);

export class Chargement {
  // etapes: [{ nom, texte, ms: [cold, warm], fige? }] in their order; the times only serve the very first run; fige: the screen may freeze during it
  // deco: some HTML over the bar; its CSS animations (transforms) and the bar run on the compositor, so they keep moving while a step holds the page (except a GPU pipeline build)
  constructor({ titre, etapes, deco = "" }) {
    this.etapes = etapes; this.k = 0; this.pris = []; this.vu = 0; this.cle = "";
    try { this.memo = JSON.parse(localStorage.getItem(`chargement:${titre}`)); } catch { this.memo = null; } // no storage: the given times
    this.titre = titre;
    if (!document.getElementById("chg-css")) document.head.insertAdjacentHTML("beforeend", `<style id="chg-css">${CSS}</style>`);
    this.el = document.createElement("div"); this.el.className = "chg";
    this.el.innerHTML = `<div class="chg-boite"><h2></h2>${deco ? `<div class="chg-deco">${deco}</div>` : ""}<div class="chg-ligne"><span class="chg-etape">Préparation…</span><span class="chg-pc">0 %</span></div><div class="chg-barre" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-label="Chargement"><div class="chg-plein"></div></div><p class="chg-note"></p></div>`;
    this.el.querySelector("h2").textContent = titre;
    document.body.append(this.el);
    const casse = (e) => { if (!this.fini) this.erreur(e.reason ?? e.error ?? e.message); }; // a step that throws, or the page's own code: shown, not a bar stuck
    addEventListener("error", casse); addEventListener("unhandledrejection", casse);
    this.prevu = prevoir(this.memo, "", etapes);
    const tick = () => { if (this.el.isConnected && !this.fini) { this.dessiner(); requestAnimationFrame(tick); } };
    requestAnimationFrame(tick);
  }
  // the text whose change means a cold start (the shader's): set it before the first step
  pour(texte) { this.cle = hash(texte); this.prevu = prevoir(this.memo, this.cle, this.etapes); }
  dessiner() {
    const { ms, froid } = this.prevu, ecoule = performance.now() - (this.t0 ?? performance.now());
    this.vu = Math.max(this.vu, part(ms, this.k, ecoule)); // never back
    const reste = ms.slice(this.k).reduce((a, b) => a + b, 0) - Math.min(ecoule, ms[this.k] ?? 0), pc = Math.floor(this.vu * 100);
    this.el.querySelector(".chg-pc").textContent = `${pc} %`;
    this.el.querySelector(".chg-barre").setAttribute("aria-valuenow", pc);
    const e = this.etapes[this.k];
    if (e) this.el.querySelector(".chg-etape").textContent = `${e.texte}…`;
    const fige = froid && e?.fige && reste >= 1500 ? " L'écran peut rester figé pendant ce temps, c'est normal." : "";
    this.el.querySelector(".chg-note").textContent = froid ? `Premier lancement de cette version : la carte graphique prépare tout une fois, ${tps(reste)}. Ensuite, c'est immédiat.${fige}` : `${tps(reste)}`;
  }
  // the bar glides to where this step should end, at the pace it should take: a CSS transition, so it moves on while the step holds the page
  glisser(to, ms) {
    const b = this.el.querySelector(".chg-plein");
    b.style.transition = "none"; b.style.transform = `scaleX(${this.vu})`; b.getBoundingClientRect();
    b.style.transition = `transform ${Math.max(150, ms)}ms ${ms > 150 ? "linear" : "ease-out"}`; b.style.transform = `scaleX(${to})`;
  }
  // the next step begins, the one before ends (its time kept); awaited: its text on screen before it starts (a step may freeze it)
  async vers(nom) {
    const k = this.etapes.findIndex((e) => e.nom === nom);
    if (k < 0) throw new Error(`étape inconnue : ${nom}`);
    if (this.t0 !== undefined) this.pris[this.k] = performance.now() - this.t0;
    this.k = k; this.t0 = performance.now(); (this.debuts ??= {})[nom] = this.t0; this.dessiner(); // debuts: when each step began (the recette lays the freezes on them)
    // a slower machine than the times expected (a first run, user 05/12): the steps done say by how much, the bar glides that much slower instead of waiting at the step's end
    const { ms } = this.prevu, fait = this.pris.slice(0, k).reduce((a, b) => a + (b ?? 0), 0), prevu = ms.slice(0, k).reduce((a, b) => a + b, 0), lent = Math.max(1, Math.min(5, prevu > 500 ? fait / prevu : 1));
    this.glisser(part(ms, k, ms[k] * 0.97), ms[k] * 0.97 * lent);
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  }
  // runs one step (its function may be async), timing it
  async etape(nom, fn) {
    await this.vers(nom);
    const r = await fn();
    this.pris[this.k] = performance.now() - this.t0; this.t0 = undefined;
    return r;
  }
  // all done: the times are kept for next time, the screen fades
  fin() {
    if (this.t0 !== undefined) this.pris[this.k] = performance.now() - this.t0;
    this.k = this.etapes.length; this.fini = true; this.vu = 1; this.finT = performance.now(); this.dessiner(); this.glisser(1, 0);
    try { localStorage.setItem(`chargement:${this.titre}`, JSON.stringify(retenir(this.memo, this.cle, this.prevu.froid, this.etapes, this.pris))); } catch {}
    this.el.classList.add("fin"); setTimeout(() => this.el.remove(), 450);
  }
  // a step failed: the screen says so and stays
  erreur(e) {
    this.fini = true;
    this.el.querySelector(".chg-etape").textContent = "Le chargement a échoué";
    const p = this.el.querySelector(".chg-note"); p.className = "chg-note chg-erreur"; p.textContent = String(e?.message ?? e);
  }
}

// ---- WebGL2 helpers that let go of the main thread
const attendre = (ok) => new Promise((res) => { const f = () => (ok() ? res() : setTimeout(f, 16)); f(); });
// compiles and links without freezing the page when the browser can build in the background (KHR_parallel_shader_compile)
export const programme = async (gl, vs, fs, attribs = {}) => {
  const p = gl.createProgram(), ext = gl.getExtension("KHR_parallel_shader_compile");
  const shs = [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]].map(([t, src]) => { const s = gl.createShader(t); gl.shaderSource(s, src); gl.compileShader(s); gl.attachShader(p, s); return s; });
  Object.entries(attribs).forEach(([n, i]) => gl.bindAttribLocation(p, i, n));
  gl.linkProgram(p);
  if (ext) await attendre(() => gl.getProgramParameter(p, ext.COMPLETION_STATUS_KHR));
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(shs.map((s) => gl.getShaderInfoLog(s)).join("\n") || gl.getProgramInfoLog(p));
  return p;
};
// waits, without freezing the page, until the GPU is done with everything asked so far (a first draw into a new kind of target builds the shader again)
export const gpuFini = (gl) => {
  const f = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0); gl.flush();
  return attendre(() => gl.getSyncParameter(f, gl.SYNC_STATUS) === gl.SIGNALED).then(() => gl.deleteSync(f));
};
