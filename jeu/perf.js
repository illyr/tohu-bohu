// The debug's perf panel (?debug, user 02/12: « afficher les frame per seconds, ne pas bloquer au dessus de 100 … isoler les parties du jeu pour savoir ce que coûte chaque partie »).
// Top left: the frames computed a second, a frame's cost in ms (mean, the 1 % worst), split into the logic's CPU, the render's CPU (three + the heroes) and the wait for the GPU,
// the draw calls, triangles and programs, a 5 s curve. Each part of the game turned off on its own (F1–F10, O, F12 or a click): the décor, the vegetation, the water, the sky, the life,
// the monsters, the living heroes, the dying ones with their essence, the first-person paws, the effects, the shadow map, the HUD. The audit runs fixed scenes, turns each part
// off in turn and gives what it costs (ms), as a table and a JSON file.
// Every frame ends with a 1-pixel readPixels: the GPU waited for, so a frame's ms is its real cost on this machine, CPU then GPU one after the other (no overlap: a little pessimistic).
export const CATS = [
  ["decor", "Décor statique"], ["veg", "Végétation"], ["eau", "Eau, lave"], ["ciel", "Ciel, nuages, neige"], ["vie", "Vie du monde"], ["monstres", "Monstres"],
  ["heros", "Héros vivants"], ["morts", "Héros mourants + essence"], ["pattes", "Pattes 1re personne"], ["fx", "Effets (tirs, éclats…)"], ["ombres", "Ombres (carte)"], ["hud", "Interface"],
];
const KEYS = CATS.map((_, j) => (j === 10 ? "KeyO" : `F${j + 1}`)); // F11 shows the desktop on macOS (user 02/12): the shadows on O
const KEEP = 5; // seconds of history

export const perfPanel = ({ renderer, scene, isBody, scenes, lite = false }) => { // lite: in a real game, only the readings (user 02/12: no cheating with parts off, a frozen world or the audit's staging)
  const off = new Set(), gl = renderer.getContext(), px = new Uint8Array(4), statics = new Set(scene.children);
  const hist = []; // [time, total ms, logic ms, render ms, gpu ms]
  let running = false, uncapped = true, frozen = false, half = false, full = 1, t0 = 0, t1 = 0, t2 = 0, waiters = [], last = performance.now(), info = { calls: 0, triangles: 0 };
  renderer.info.autoReset = false; // the frame's sum: the mirror, the shadow map, the world (the heroes' own pass is one more call, not counted)
  // which part an object of the scene is: tagged where it was built (kit.js, vignette.js), else built with the world (the décor) or added in play (an effect)
  const catOf = (o) => (o.isLight || o.isCamera || isBody(o) ? null : (o.userData.cat ??= statics.has(o) ? "decor" : "fx"));
  const hidden = [];
  const api = {
    on: (k) => !off.has(k),
    mark: () => (t1 = performance.now()), // the logic done, the render's submission starts
    heroes: (seen) => seen.filter((b) => !off.has(b.dead?.mort ? "morts" : "heros")),
    hide: () => {
      if (!off.size) return;
      if (off.has("ombres")) renderer.shadowMap.needsUpdate = false;
      for (const o of scene.children) { const c = catOf(o); if (c && off.has(c) && o.visible) { o.visible = false; hidden.push(o); } }
    },
    show: () => { for (const o of hidden) o.visible = true; hidden.length = 0; },
  };
  // the loop: at the screen's beat (requestAnimationFrame), or as fast as it goes (a message to itself: no 4 ms floor as setTimeout's, input still served between)
  const ch = new MessageChannel();
  api.loop = (frame) => {
    running = true;
    const step = () => {
      if (!running) return; // stopped (api.stop): the game's own loop took over
      const now = performance.now(), dt = frozen ? 0 : Math.max(0, Math.min(0.05, (now - last) / 1000));
      last = now;
      renderer.info.reset();
      t0 = performance.now(); t1 = 0;
      frame(dt);
      t2 = performance.now();
      gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
      const t3 = performance.now();
      info = { calls: renderer.info.render.calls, triangles: renderer.info.render.triangles };
      hist.push([t3, t3 - t0, (t1 || t2) - t0, t2 - (t1 || t2), t3 - t2]);
      while (hist.length && hist[0][0] < t3 - KEEP * 1000) hist.shift();
      for (const w of waiters.splice(0)) w(t3 - t0);
      if (uncapped) ch.port2.postMessage(0); else requestAnimationFrame(step);
    };
    ch.port1.onmessage = step;
    requestAnimationFrame(step);
  };
  const frames = (n) => new Promise((done) => { const got = []; const w = (ms) => (got.push(ms) < n ? waiters.push(w) : done(got)); waiters.push(w); });

  // ---- the panel
  const el = Object.assign(document.createElement("div"), { id: "perf" });
  el.innerHTML = `<style>
#perf { position: fixed; left: 16px; top: 16px; z-index: 50; width: 300px; padding: 10px 12px; border: 1px solid #ffffff2e; border-radius: 14px; background: #1c1626e0; backdrop-filter: blur(6px); color: #fff; font: 12px/1.35 Fredoka, sans-serif; }
#perf .big { display: flex; justify-content: space-between; align-items: baseline; } #perf .big b { font: 26px/1 "Lilita One", sans-serif; color: #ffd84a; }
#perf .dim { color: #c9bfdc; } #perf canvas { display: block; width: 100%; height: 46px; margin: 6px 0; border-radius: 6px; background: #00000040; }
#perf .cats { display: grid; grid-template-columns: 1fr 1fr; gap: 2px 6px; margin-top: 6px; } #perf .cats div, #perf .opts span { cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
#perf .cats div.off { color: #ffffff55; text-decoration: line-through; } #perf kbd { display: inline-block; min-width: 22px; color: #ffd84a; font: 600 10px Fredoka, sans-serif; }
#perf .opts { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 6px; } #perf .opts span, #perf button { padding: 2px 7px; border: 1px solid #ffffff3a; border-radius: 10px; background: #ffffff14; color: #fff; font: 12px Fredoka, sans-serif; cursor: pointer; }
#perf .opts span.on { background: #ffd84a; color: #241a2c; } #perf table { width: 100%; margin-top: 6px; border-collapse: collapse; font-size: 11px; } #perf td, #perf th { padding: 1px 3px; text-align: right; } #perf td:first-child, #perf th:first-child { text-align: left; }
#perf th { color: #c9bfdc; font-weight: 600; } #perf .audit:has(table) { position: fixed; left: 332px; top: 16px; width: 560px; max-height: calc(100vh - 32px); overflow: auto; padding: 10px 12px; border: 1px solid #ffffff2e; border-radius: 14px; background: #1c1626f0; }
#perf.lite .cats, #perf.lite .opts, #perf.lite .audit { display: none; } #perf .audit .x { float: right; } #perf .envoi { margin-top: 6px; } #perf td.low { color: #ffffff50; }
body.perf-nohud > *:not(canvas):not(#perf):not(#debug) { visibility: hidden !important; }
#score { left: 332px !important; }
</style>
<div class="big"><span><b class="fps">–</b> img/s</span><span class="dim may"></span></div>
<div class="ms dim"></div><div class="split dim"></div><div class="gpu dim"></div>
<canvas width="552" height="92"></canvas>
<div class="cats">${CATS.map(([k, n], j) => `<div data-cat="${k}"><kbd>${KEYS[j].replace("Key", "")}</kbd>${n}</div>`).join("")}</div>
<div class="opts"><span data-opt="uncapped" class="on" title="sans attendre l'écran">Sans limite</span><span data-opt="frozen" title="dt = 0 : la vie, les bots, les morts arrêtés">Monde figé</span><span data-opt="half" title="la moitié des pixels en largeur et en hauteur">Résolution ×0,5</span><span data-opt="all">Tout remettre</span></div>
<div class="opts"><button class="go">Lancer l'audit (≈ 2 min)</button><button class="json" disabled>JSON</button></div>
<div class="audit"></div>`;
  el.classList.toggle("lite", lite);
  document.body.append(el);
  api.stop = () => { running = false; off.clear(); set.frozen(false); set.half(false); paint(); el.remove(); }; // opened over a game (user 02/12): closed, the game as it was, its style gone too
  const $ = (s) => el.querySelector(s), curve = $("canvas"), g = curve.getContext("2d");
  const toggle = (k) => { off.has(k) ? off.delete(k) : off.add(k); paint(); };
  const set = { uncapped: (v) => (uncapped = v), frozen: (v) => (frozen = v), half: (v) => { if (v === half) return; if (v) full = renderer.getPixelRatio(); half = v; renderer.setPixelRatio(v ? full / 2 : full); dispatchEvent(new Event("resize")); } }; // half of whatever it was (the startup's fit included)
  const state = { uncapped: () => uncapped, frozen: () => frozen, half: () => half };
  const paint = () => {
    renderer.shadowMap.needsUpdate = true; // the shadow map is drawn on demand: drawn again with what is now shown
    el.querySelectorAll("[data-cat]").forEach((d) => d.classList.toggle("off", off.has(d.dataset.cat)));
    el.querySelectorAll("[data-opt]").forEach((d) => d.classList.toggle("on", !!state[d.dataset.opt]?.()));
    document.body.classList.toggle("perf-nohud", off.has("hud"));
  };
  el.addEventListener("click", (e) => {
    const c = e.target.closest("[data-cat]"), o = e.target.closest("[data-opt]");
    if (e.target.closest(".x")) $(".audit").textContent = "";
    if (c) toggle(c.dataset.cat);
    if (o?.dataset.opt === "all") { off.clear(); set.frozen(false); set.half(false); paint(); }
    else if (o) { set[o.dataset.opt](!state[o.dataset.opt]()); paint(); }
  });
  addEventListener("keydown", (e) => { const j = KEYS.indexOf(e.code); if (j >= 0 && el.isConnected && !lite) { e.preventDefault(); e.stopPropagation(); toggle(CATS[j][0]); } }, true);
  const f1 = (x) => x.toFixed(1);
  api.mesures = () => { // the readings of the last second, for a debug report (rapports.js)
    const now = performance.now(), one = hist.filter((h) => h[0] > now - 1000), mean = (i) => +(one.reduce((t, h) => t + h[i], 0) / (one.length || 1)).toFixed(2);
    const sorted = hist.map((h) => h[1]).sort((p, q) => p - q);
    return { imgParS: one.length, ms: mean(1), pires1pcMs: +(sorted[Math.floor(sorted.length * 0.99)] ?? 0).toFixed(2), cpuLogiqueMs: mean(2), cpuRenduMs: mean(3), gpuMs: mean(4), drawCalls: info.calls, triangles: info.triangles, programmes: renderer.info.programs.length, pixels: renderer.getPixelRatio(), sansLimite: uncapped, coupes: [...off] };
  };
  setInterval(() => { // 4 times a second
    const now = performance.now(), one = hist.filter((h) => h[0] > now - 1000), mean = (i, l = one) => l.reduce((s, h) => s + h[i], 0) / (l.length || 1);
    if (!one.length) return;
    const sorted = hist.map((h) => h[1]).sort((a, b) => a - b), worst = sorted[Math.floor(sorted.length * 0.99)] ?? 0, ms = mean(1);
    $(".fps").textContent = one.length;
    $(".may").textContent = `possible ≈ ${Math.round(1000 / ms)} img/s`;
    $(".ms").textContent = `image ${f1(ms)} ms · 1 % pires ${f1(worst)} ms`;
    $(".split").textContent = `CPU logique ${f1(mean(2))} · CPU rendu ${f1(mean(3))} · GPU attendu ${f1(mean(4))} ms`;
    $(".gpu").textContent = `${info.calls} draw calls · ${(info.triangles / 1e6).toFixed(2)} M triangles · ${renderer.info.programs.length} programmes · pixels ×${renderer.getPixelRatio()}${window.calibration?.leger ? " · mode léger (CPU lent)" : ""}`;
    const W = curve.width, H = curve.height, top = Math.max(34, worst * 1.2), y = (v) => H - (v / top) * H;
    g.clearRect(0, 0, W, H);
    g.strokeStyle = "#ffffff30"; g.fillStyle = "#ffffff70"; g.font = "18px Fredoka";
    for (const [v, n] of [[8.33, "120"], [16.67, "60"], [33.3, "30"]]) { g.beginPath(); g.moveTo(0, y(v)); g.lineTo(W, y(v)); g.stroke(); g.fillText(n, 4, y(v) - 3); }
    g.strokeStyle = "#ffd84a"; g.lineWidth = 2; g.beginPath();
    hist.forEach((h, k) => { const x = W - ((now - h[0]) / (KEEP * 1000)) * W; k ? g.lineTo(x, y(h[1])) : g.moveTo(x, y(h[1])); });
    g.stroke();
  }, 250);

  // ---- the audit: each scene, each part off in turn, measured against all on just before and just after (the machine's pace drifts: clocks, heat); a frame's mean over 30 frames
  // after 6 to settle (the shadows drawn every other frame: a mean, not a median). The noise: how far the « all on » measures of a scene stray from their mean
  let report = null;
  const measure = async () => { await frames(6); const l = await frames(30); return l.reduce((s, v) => s + v, 0) / l.length; };
  $(".go").onclick = async (e) => {
    const was = { uncapped, frozen, off: new Set(off) };
    e.target.disabled = true; set.uncapped(true); set.frozen(true); off.clear(); paint();
    const out = { date: new Date().toISOString(), screen: [innerWidth, innerHeight, renderer.getPixelRatio()], gpu: gl.getExtension("WEBGL_debug_renderer_info") ? gl.getParameter(gl.getExtension("WEBGL_debug_renderer_info").UNMASKED_RENDERER_WEBGL) : "?", scenes: [] };
    for (const s of scenes) {
      $(".audit").textContent = `${s.name}…`;
      await s.stage(); off.clear(); paint();
      const alls = [await measure()], row = { name: s.name, calls: info.calls, triangles: info.triangles, cost: {} };
      for (const [k] of CATS) { $(".audit").textContent = `${s.name} : ${k}…`; off.add(k); paint(); const without = await measure(); off.delete(k); paint(); alls.push(await measure()); row.cost[k] = (alls.at(-2) + alls.at(-1)) / 2 - without; }
      row.all = alls.reduce((t, v) => t + v, 0) / alls.length;
      row.noise = Math.sqrt(alls.reduce((t, v) => t + (v - row.all) ** 2, 0) / alls.length);
      out.scenes.push(row);
      await s.leave?.();
    }
    off.clear(); for (const k of was.off) off.add(k); set.uncapped(was.uncapped); set.frozen(was.frozen); paint();
    report = window.perfAudit = out;
    e.target.disabled = false; $(".json").disabled = false;
    const sc = out.scenes;
    const cell = (s, v) => `<td class="${Math.abs(v) < Math.max(0.5, 2 * s.noise) ? "low" : ""}">${f1(v)}</td>`; // under the noise: nothing
    $(".audit").innerHTML = `<button class="x">Fermer</button><b>Audit ${out.screen[0]}×${out.screen[1]} ×${out.screen[2]}</b><table><tr><th>ms</th>${sc.map((s) => `<th title="${s.name}">${s.name.replace(/ \(.*/, "")}</th>`).join("")}</tr>
<tr><td>Image entière</td>${sc.map((s) => `<td><b>${f1(s.all)}</b></td>`).join("")}</tr>
<tr><td class="dim">bruit ±</td>${sc.map((s) => `<td class="dim">${f1(s.noise)}</td>`).join("")}</tr>
${CATS.map(([k, n]) => `<tr><td>${n}</td>${sc.map((s) => cell(s, s.cost[k])).join("")}</tr>`).join("")}
<tr><td class="dim">reste (non rangé)</td>${sc.map((s) => `<td class="dim">${f1(s.all - CATS.reduce((t, [k]) => t + s.cost[k], 0))}</td>`).join("")}</tr></table>
<div class="dim">ms gagnées en coupant chaque partie seule ; en gris, sous le bruit : zéro. Elles ne s'additionnent pas tout à fait (une partie coupée en découvre une autre).</div>`;
  };
  $(".json").onclick = () => { const a = Object.assign(document.createElement("a"), { href: URL.createObjectURL(new Blob([JSON.stringify(report, null, 2)], { type: "application/json" })), download: `perf-${report.date.slice(0, 16).replace(/[:T]/g, "-")}.json` }); a.click(); };
  paint();
  window.perfStage = (i) => scenes[i].stage(); // the audit's scenes, for a look
  window.perfScene = { scene, renderer }; // for a look from the console
  // where the draw calls go: each call tallied by pass (screen, shadow, other target), part and object name over ~1 s, per frame
  window.perfCalls = async (ms = 1000) => {
    const top = (o) => { while (o.parent && o.parent !== scene) o = o.parent; return o; };
    const tally = {}, rbd = renderer.renderBufferDirect, render = renderer.render;
    let frames = 0;
    renderer.render = function (s, c) { if (s === scene && !this.getRenderTarget()) frames++; return render.apply(this, arguments); };
    renderer.renderBufferDirect = function (camera, sc, geo, mat, o) {
      const t = this.getRenderTarget(), pass = !t ? "écran" : t.depthTexture || mat.isMeshDepthMaterial || mat.isMeshDistanceMaterial ? "ombre" : "cible";
      const T = top(o), k = `${pass} · ${T.userData.cat ?? "?"} · ${T.name || T.type}#${scene.children.indexOf(T)} · ${o.name || o.geometry?.type} · ${mat.type}${o.isInstancedMesh ? " inst" : ""}`;
      tally[k] = (tally[k] ?? 0) + 1;
      return rbd.apply(this, arguments);
    };
    await new Promise((r) => setTimeout(r, ms));
    renderer.renderBufferDirect = rbd; renderer.render = render;
    return Object.entries(tally).map(([k, n]) => [k, +(n / Math.max(1, frames)).toFixed(1)]).sort((a, b) => b[1] - a[1]);
  };
  return api;
};
