// The 8 playable species with no polygon (their shapes and shader: corps.js), each death, each wound, on a stage to try them
import { bits, NEAR, FAR } from "./particules.js";
import { Chargement, programme, gpuFini } from "../src/chargement.js";
import { MORTS, mortPar } from "../maquettes/morts.js";
import { MORT, STUN, deathT, deathR, rot, mul, app, add, I3, mv, RX, RY, RZ, place, tf, ellZ, E, S0, Bx, Y, Rc, N, chain, cone, digits, lin, PAL, PROP, WOUND, BONE, palette, BLACK, VIOLET, CREAM, WOOD, STONE, GM, SPECIES, balls, hull, moved, mirror, around, f, v3, isI, m3, local, stmt, piece, eyeOf, HOME, DSP, DSPK, dsp, EDUR, EREADY, STILL, species, glslWho, WHO, SPAN, HIT, MAXHIT, NPUD, FS } from "./corps.js";
// the GPU's work, before play: the shader read, then built by the GPU at its first draw (≈ 20 s the first time, then kept on disk)
const ch = new Chargement({ titre: "Héros en courbes", etapes: [
  { nom: "formes", texte: "Lecture des formes des 8 espèces", ms: [700, 300] },
  { nom: "image", texte: "La carte graphique prépare l'image", ms: [12000, 200], fige: true },
] });
const canvas = document.getElementById("vue"), gl = canvas.getContext("webgl2"), $ = (s) => document.querySelector(s);

const dT = (h) => deathT(h.dk, T - h.tD); // with its stop at the impact
const FSG = FS.replace("#version 300 es\n", "#version 300 es\n#define DEAD 0\n#define GRIN 1\n"); // the living with the feats' leer (the Rictus button), built when first asked
const FSV = FS.replace("#version 300 es\n", "#version 300 es\n#define DEAD 0\n"), FSM = FS.replace("#version 300 es\n", "#version 300 es\n#define DEAD 1\n");
ch.pour(FSV + FSM);
const VS = "#version 300 es\nin vec2 a; void main() { gl_Position = vec4(a, 0.0, 1.0); }";
// copie: a small shader that copies the float image to the screen, and a bake slice to its grid
// ssao: the occlusion, from the image's distances (its alpha: t in mm, and the share the occlusion darkens). Each pixel back in the world,
// 12 points in the half ball over it (20 cm) put back on the screen: hidden behind something nearer, they count. Then aoMix blurs it and darkens the image
const SSAO = `#version 300 es
precision highp float; uniform highp sampler2D S; uniform vec2 R; uniform vec3 eye; uniform mat3 cam; uniform float fov; out vec4 o;
float tAt(ivec2 q) { float a = texelFetch(S, clamp(q, ivec2(0), ivec2(R) - 1), 0).a; return a >= 60000.0 ? 1e3 : floor(a) / 1000.0; }
vec3 ray(vec2 f) { return normalize(cam * vec3((f * 2.0 - R) / R.y * fov, -1.0)); }
void main() {
  ivec2 q = ivec2(gl_FragCoord.xy); float t = tAt(q);
  if (t > 59.0) { o = vec4(1.0, t, 0.0, 1.0); return; }
  vec3 p = eye + ray(gl_FragCoord.xy) * t;
  float tx0 = tAt(q - ivec2(1, 0)), tx1 = tAt(q + ivec2(1, 0)), ty0 = tAt(q - ivec2(0, 1)), ty1 = tAt(q + ivec2(0, 1));
  vec3 px = abs(tx1 - t) < abs(tx0 - t) ? eye + ray(gl_FragCoord.xy + vec2(1, 0)) * tx1 - p : p - eye - ray(gl_FragCoord.xy - vec2(1, 0)) * tx0; // the nearer side: no normal across an edge
  vec3 py = abs(ty1 - t) < abs(ty0 - t) ? eye + ray(gl_FragCoord.xy + vec2(0, 1)) * ty1 - p : p - eye - ray(gl_FragCoord.xy - vec2(0, 1)) * ty0;
  vec3 n = normalize(cross(px, py)); if (dot(n, eye - p) < 0.0) n = -n;
  vec3 a = normalize(abs(n.y) < 0.9 ? cross(n, vec3(0, 1, 0)) : cross(n, vec3(1, 0, 0))), b = cross(n, a);
  float rot = 6.2832 * fract(52.9829 * fract(dot(gl_FragCoord.xy, vec2(0.06711, 0.00584)))), occ = 0.0; // the turn differs per pixel, the blur evens it
  for (int k = 0; k < 12; k++) {
    float fk = (float(k) + 0.5) / 12.0, an = float(k) * 2.39996 + rot, r = 0.25 * (0.15 + 0.85 * fk * fk), z = sqrt(1.0 - fk);
    vec3 s = p + (a * cos(an) * sqrt(fk) + b * sin(an) * sqrt(fk) + n * z) * r, v = (s - eye) * cam; // v: the point in the camera's frame
    if (v.z > -0.01) continue;
    vec2 f = (v.xy / (-v.z * fov) * R.y + R) * 0.5; float ts = tAt(ivec2(f)), ls = length(s - eye);
    if (ts < ls - 0.01) occ += smoothstep(0.0, 1.0, 0.4 / max(ls - ts, 1e-3)) ; // nearer, and not far in front (else a body before the point darkens it)
  }
  o = vec4(clamp(1.0 - occ / 12.0 * 2.4, 0.0, 1.0), t, 0.0, 1.0);
}`;
const AOMIX = `#version 300 es
precision highp float; uniform highp sampler2D S, A; uniform vec2 R; out vec4 o;
void main() {
  ivec2 q = ivec2(gl_FragCoord.xy); vec4 c = texelFetch(S, q, 0); float t = texelFetch(A, q, 0).g, s = 0.0, w = 0.0;
  for (int k = 0; k < 16; k++) { vec2 e = texelFetch(A, clamp(q + ivec2(k % 4, k / 4) - 2, ivec2(0), ivec2(R) - 1), 0).rg; float ww = step(abs(e.y - t), 0.05 * t + 0.02); s += e.x * ww; w += ww; } // only what lies at its depth
  o = vec4(c.rgb * (1.0 - fract(c.a) * (1.0 - s / max(w, 1.0))), 1.0);
}`;
const [progV, progM, copie, ssao, aoMix] = await ch.etape("formes", () => Promise.all([programme(gl, VS, FSV, { a: 0 }), programme(gl, VS, FSM, { a: 0 }), programme(gl, VS, "#version 300 es\nprecision highp float; uniform highp sampler2D S; out vec4 o; void main() { o = texelFetch(S, ivec2(gl_FragCoord.xy), 0); }", { a: 0 }), programme(gl, VS, SSAO, { a: 0 }), programme(gl, VS, AOMIX, { a: 0 })]));
const ua = Object.fromEntries(["R", "eye", "cam", "fov"].map((n) => [n, gl.getUniformLocation(ssao, n)])), um = gl.getUniformLocation(aoMix, "R");
gl.useProgram(ssao); gl.uniform1i(gl.getUniformLocation(ssao, "S"), 2);
gl.useProgram(aoMix); gl.uniform1i(gl.getUniformLocation(aoMix, "S"), 2); gl.uniform1i(gl.getUniformLocation(aoMix, "A"), 5);
gl.useProgram(copie); gl.uniform1i(gl.getUniformLocation(copie, "S"), 2);
gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
gl.enableVertexAttribArray(0);
gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
// the uniforms both big programs share: kept here, each program given what changed since it last drew (drawWith)
const vals = {}, locs = new Map(), seen = new Map(); let stamp = 0;
const uset = (fn, name, ...a) => { vals[name] = [fn, a.map((x) => (ArrayBuffer.isView(x) ? x.slice() : x)), ++stamp]; };
const drawWith = (p) => {
  gl.useProgram(p); if (!locs.has(p)) { locs.set(p, {}); seen.set(p, {}); }
  const L = locs.get(p), S = seen.get(p);
  for (const n in vals) { const [fn, a, st] = vals[n]; if (S[n] === st) continue; S[n] = st; if (!(n in L)) L[n] = gl.getUniformLocation(p, n); if (L[n]) gl[fn](L[n], ...a); }
  gl.drawArrays(gl.TRIANGLES, 0, 3);
};
let progL = progV, progG = null; // the living's program: plain, or with the leer
let dyingDrawn = false; // a dying hero still has a body to draw (upload)
// the living and the stage first (their depth written whatever was there), then the dying over them where they are nearer
// scr (the camera's image): the dying drawn only in the screen box of their balls, a hit can be nowhere else
const drawScene = (scr) => {
  gl.depthFunc(gl.ALWAYS); drawWith(progL);
  if (!dyingDrawn) return;
  const b = scr && dyingBox();
  if (b === null) return; // none on screen
  gl.depthFunc(gl.LESS);
  if (b) { gl.enable(gl.SCISSOR_TEST); gl.scissor(...b); }
  drawWith(progM); gl.disable(gl.SCISSOR_TEST);
};
// pixels [x, y, w, h] round the dying heroes' balls, null when none is on screen, false when one wraps the eye (whole image)
const dyingBox = () => {
  const t = Math.tan((40 * Math.PI) / 360), W = canvas.width, Hh = canvas.height, asp = W / Hh;
  // a coordinate over the depth, bounded for the ball's whole box [a ± r] × [z ± r]: the nearest depth wherever it pushes outwards
  const hi = (a, z, r) => (a + r) / (a + r > 0 ? z - r : z + r), lo = (a, z, r) => (a - r) / (a - r < 0 ? z - r : z + r);
  let x0 = 1, x1 = -1, y0 = 1, y1 = -1;
  for (let i = 0; i < 8; i++) {
    if (!H[i].dk) continue;
    for (let k = 0; k < 4; k++) {
      const o = (i * 4 + k) * 4, r = hbA[o + 3]; if (r <= 0) continue;
      const d = [0, 1, 2].map((j) => hbA[o + j] - CAM.eye[j]), z = -dt3(d, CAM.back);
      if (z + r < 0) continue; // behind the eye
      if (z - r < 0.05) return false;
      const x = dt3(d, CAM.right), y = dt3(d, CAM.up);
      x0 = Math.min(x0, lo(x, z, r) / (t * asp)); x1 = Math.max(x1, hi(x, z, r) / (t * asp)); y0 = Math.min(y0, lo(y, z, r) / t); y1 = Math.max(y1, hi(y, z, r) / t);
    }
  }
  x0 = Math.max(x0, -1); x1 = Math.min(x1, 1); y0 = Math.max(y0, -1); y1 = Math.min(y1, 1);
  if (x1 <= x0 || y1 <= y0) return null;
  const px = Math.floor(((x0 + 1) / 2) * W) - 1, py = Math.floor(((y0 + 1) / 2) * Hh) - 1;
  return [px, py, Math.ceil(((x1 + 1) / 2) * W) + 1 - px, Math.ceil(((y1 + 1) / 2) * Hh) + 1 - py];
};
// the hits live in a float texture, a row per hero
const hitTex = gl.createTexture(), hitData = new Float32Array(MAXHIT * 3 * 8 * 4);
gl.activeTexture(gl.TEXTURE0);
gl.bindTexture(gl.TEXTURE_2D, hitTex);
gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, MAXHIT * 3, 8, 0, gl.RGBA, gl.FLOAT, hitData);
gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
uset("uniform1i", "HT", 0);
// one float target for all the big shader draws: the image, the aim (one ray, one pixel: the point and what it hit), the bake.
// Each new kind of target makes the GPU build the shader again (≈ 20 s cold): three kinds took a minute to load. copie() puts the image on the screen
if (!gl.getExtension("EXT_color_buffer_float")) throw new Error("EXT_color_buffer_float manquant : pas de visée");
const scene = { fb: gl.createFramebuffer(), col: gl.createTexture(), dep: gl.createRenderbuffer() }, px4 = new Float32Array(4);
const ao = { fb: gl.createFramebuffer(), col: gl.createTexture() };
const sceneSize = (w, h) => {
  gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, scene.col); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, Math.max(w, 64), Math.max(h, 64), 0, gl.RGBA, gl.FLOAT, null);
  gl.activeTexture(gl.TEXTURE5); gl.bindTexture(gl.TEXTURE_2D, ao.col); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, Math.max(w, 64), Math.max(h, 64), 0, gl.RGBA, gl.FLOAT, null); gl.activeTexture(gl.TEXTURE0);
  gl.bindRenderbuffer(gl.RENDERBUFFER, scene.dep); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, Math.max(w, 64), Math.max(h, 64));
};
gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_2D, scene.col);
gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST); gl.activeTexture(gl.TEXTURE0);
sceneSize(64, 64);
gl.bindFramebuffer(gl.FRAMEBUFFER, scene.fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, scene.col, 0); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, scene.dep);
gl.activeTexture(gl.TEXTURE5); gl.bindTexture(gl.TEXTURE_2D, ao.col);
gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST); gl.activeTexture(gl.TEXTURE0);
gl.bindFramebuffer(gl.FRAMEBUFFER, ao.fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, ao.col, 0);
gl.bindFramebuffer(gl.FRAMEBUFFER, null);
// the image to the screen: its occlusion first (ssao into ao), then aoMix
const present = (eye = CAM.eye, m = CAM.m) => { // the warm-up comes before CAM: it gives its own
  const w = canvas.width, h = canvas.height;
  gl.disable(gl.DEPTH_TEST); gl.bindFramebuffer(gl.FRAMEBUFFER, ao.fb); gl.viewport(0, 0, w, h);
  gl.useProgram(ssao); gl.uniform2f(ua.R, w, h); gl.uniform3fv(ua.eye, eye); gl.uniformMatrix3fv(ua.cam, false, m); gl.uniform1f(ua.fov, Math.tan((40 * Math.PI) / 360)); gl.drawArrays(gl.TRIANGLES, 0, 3);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.useProgram(aoMix); gl.uniform2f(um, w, h); gl.drawArrays(gl.TRIANGLES, 0, 3);
};
// the shadows: the sun's view of the heroes' balls only (the ground casts none), traced into the same kind of float target as the image (no new shader build).
// Its box hugs what the camera sees, its texel 6 mm at most, redrawn every other image (a sun shadow moves slowly)
const sm = { fb: gl.createFramebuffer(), col: gl.createTexture(), dep: gl.createRenderbuffer(), w: 0, h: 0, k: 0 };
const SUNV = (() => { const v = [-0.45, 0.75, 0.55], l = Math.hypot(...v); return v.map((x) => x / l); })();
gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_2D, sm.col); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
[gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T].forEach((w) => gl.texParameteri(gl.TEXTURE_2D, w, gl.CLAMP_TO_EDGE)); gl.activeTexture(gl.TEXTURE0);
uset("uniform1i", "SM", 4); uset("uniform1f", "LT", 0);
const dt3 = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const smPass = (force) => {
  if (!force && sm.k++ % 2) return;
  const S = SUNV, X = (() => { const c = [S[2], 0, -S[0]], l = Math.hypot(...c); return c.map((x) => x / l); })(), Y = [S[1] * X[2] - S[2] * X[1], S[2] * X[0] - S[0] * X[2], S[0] * X[1] - S[1] * X[0]];
  const t = Math.tan((40 * Math.PI) / 360), asp = canvas.width / canvas.height, seen = (q, r) => { const d = q.map((x, k) => x - CAM.eye[k]), z = -dt3(d, CAM.back); return z > -r && Math.abs(dt3(d, CAM.right)) < (z * t * asp + r * 1.5) && Math.abs(dt3(d, CAM.up)) < (z * t + r * 1.5); };
  let x0 = 1e9, x1 = -1e9, y0 = 1e9, y1 = -1e9, s1 = -1e9, z0 = 1e9;
  for (let k = 0; k < 32; k++) {
    const r = hbA[k * 4 + 3]; if (r <= 0) continue;
    const c = [hbA[k * 4], hbA[k * 4 + 1], hbA[k * 4 + 2]], g = Math.max(0, (c[1] + 0.45) / S[1]), f = c.map((x, i) => x - S[i] * g); // f: its shadow on the ground
    if (!seen(c, r) && !seen(f, r + 0.3)) continue;
    z0 = Math.min(z0, Math.hypot(...c.map((x, i) => x - CAM.eye[i])) - r);
    x0 = Math.min(x0, dt3(c, X) - r); x1 = Math.max(x1, dt3(c, X) + r); y0 = Math.min(y0, dt3(c, Y) - r); y1 = Math.max(y1, dt3(c, Y) + r); s1 = Math.max(s1, dt3(c, S) + r);
  }
  if (x1 < x0) { uset("uniform1f", "LT", 0); return; }
  // + 10 cm: the rim the lookup leaves out. A texel of 1.5 screen pixels at the nearest hero, 6 mm at least; 768 at most
  // (the pass costs as the heroes in it: 2.3 ms at 768, 3.7 at 1024, measured close up; 512 ripples on the ground)
  const tx = Math.max(0.006, (Math.max(z0, 0.5) * 2 * t * 1.5) / canvas.height), ex = (x1 - x0) / 2 + 0.1, ey = (y1 - y0) / 2 + 0.1;
  const w = Math.max(16, Math.min(768, Math.ceil((2 * ex) / tx))), h = Math.max(16, Math.min(768, Math.ceil((w * ey) / ex))), cx = (x0 + x1) / 2, cy = (y0 + y1) / 2;
  if (w !== sm.w || h !== sm.h) {
    sm.w = w; sm.h = h;
    gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_2D, sm.col); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, w, h, 0, gl.RGBA, gl.FLOAT, null); gl.activeTexture(gl.TEXTURE0);
    gl.bindRenderbuffer(gl.RENDERBUFFER, sm.dep); gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, w, h);
    gl.bindFramebuffer(gl.FRAMEBUFFER, sm.fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, sm.col, 0); gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, sm.dep);
  }
  // just over the highest ball along the sun: the trace's 0.05 % slack stays under a millimetre
  uset("uniform3fv", "LO", [0, 1, 2].map((k) => X[k] * cx + Y[k] * cy + S[k] * (s1 + 0.1))); uset("uniform3fv", "LX", X.map((x) => x * ex)); uset("uniform3fv", "LY", Y.map((x) => x * ey)); uset("uniform1f", "LT", Math.max((2 * ex) / w, (2 * ey) / h));
  gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_2D, null); gl.activeTexture(gl.TEXTURE0); // drawn into, it cannot be read
  gl.bindFramebuffer(gl.FRAMEBUFFER, sm.fb); gl.viewport(0, 0, w, h); gl.enable(gl.DEPTH_TEST); uset("uniform2f", "R", w, h); uset("uniform1i", "pickMode", 3); drawScene();
  gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_2D, sm.col); gl.activeTexture(gl.TEXTURE0);
  uset("uniform2f", "R", canvas.width, canvas.height); uset("uniform1i", "pickMode", 0);
};
const fx = bits(gl);
// a dead hero that no longer moves is measured once into a grid of distances, 64³ in its own frame, the eight one above the other
const NG = 64, sdfTex = gl.createTexture(), bakeFbo = gl.createFramebuffer(), cbA = new Float32Array(32), ceA = new Float32Array(32), baked = [];
gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_3D, sdfTex);
gl.texImage3D(gl.TEXTURE_3D, 0, gl.R16F, NG, NG, NG * 8, 0, gl.RED, gl.HALF_FLOAT, null);
[gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T, gl.TEXTURE_WRAP_R].forEach((w) => gl.texParameteri(gl.TEXTURE_3D, w, gl.CLAMP_TO_EDGE));
gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
gl.activeTexture(gl.TEXTURE0);
uset("uniform1i", "SDF", 1);
// one pixel drawn as the game will draw (the big shader into its target, the copy to the screen and to a bake grid), so nothing is built on the first click
await ch.etape("image", () => {
  gl.bindFramebuffer(gl.FRAMEBUFFER, scene.fb); gl.viewport(0, 0, 1, 1); uset("uniform1i", "pickMode", 0); gl.enable(gl.DEPTH_TEST); drawWith(progL); drawWith(progM);
  gl.useProgram(copie); gl.bindFramebuffer(gl.FRAMEBUFFER, bakeFbo); gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, sdfTex, 0, 0); gl.drawArrays(gl.TRIANGLES, 0, 3);
  present([0, 0, 0], [1, 0, 0, 0, 1, 0, 0, 0, 1]);
  return gpuFini(gl);
});

// ---- an orbit round a target; the buttons glide it to one hero, three-quarter face; the action buttons act on that one, or on all
const ALL = { x: 0, y: 0.6, z: 0, yaw: 0, pitch: 0.2, dist: SPAN * 0.95 };
const goal = { ...ALL }, view = { ...ALL }, CAM = {};
let focus = -1;
const qui = $("#qui");
species.forEach((sp, i) => { const b = document.createElement("button"); b.dataset.f = i; b.textContent = sp.name; qui.append(b); });
qui.querySelectorAll("button").forEach((b) => b.addEventListener("click", () => {
  qui.querySelectorAll("button").forEach((o) => o.classList.toggle("on", o === b));
  focus = b.dataset.f === "tous" ? -1 : +b.dataset.f;
  const sp = species[focus];
  Object.assign(goal, sp ? { x: sp.x, y: 0.45 * sp.tall, z: sp.z + 0.3 * sp.s, yaw: sp.face + 0.4, pitch: 0.25, dist: 1.6 * sp.tall + 0.9 } : ALL);
}));
const each = (fn) => species.reduce((n, _, i) => n + (focus < 0 || focus === i ? !!fn(i) : 0), 0); // how many it acted on (fn true)

// ---- the game in small: life, limbs, the weapons and how each one kills
const R = Math.random, sub = (a, b) => a.map((x, i) => x - b[i]), scale = (a, k) => a.map((x) => x * k), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const norm = (a) => scale(a, 1 / Math.hypot(...a)), cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const leanV = (q, [kx, kz, a]) => { const al = q[0] * kx + q[2] * kz, c = Math.cos(a), s = Math.sin(a), d = al * c - q[1] * s - al; return [q[0] + kx * d, al * s + q[1] * c, q[2] + kz * d]; }; // the shader's lean
const yawV = (q, a) => { const c = Math.cos(a), s = Math.sin(a); return [c * q[0] - s * q[2], q[1], s * q[0] + c * q[2]]; };
const rxV = (q, a) => { const c = Math.cos(a), s = Math.sin(a); return [q[0], c * q[1] - s * q[2], s * q[1] + c * q[2]]; };
let T = 0, slowUntil = 0, hitsDirty = true, hold = null; // hold: the clock stopped there, for the tests
const DEATHS = MORTS;
const WEAPONS = {
  harpon: { name: "Harpon", kind: "freeze", dmg: 40, n: 1 }, eclats: { name: "Éclats", kind: "shard", dmg: 13, n: 3 }, boomerang: { name: "Boomerang", kind: "slit", dmg: 20, n: 1 },
  feu: { name: "Feu", kind: "burn", dmg: 24, n: 1 }, pierre: { name: "Pierre", kind: "dent", dmg: 18, n: 1 }, lames: { name: "Lames", kind: "slit2", dmg: 30, n: 1 },
  acide: { name: "Acide", kind: "pit", dmg: 23, n: 1 }, piquants: { name: "Piquants", kind: "quill", dmg: 7, n: 4 },
};
// the death each weapon gives, by the piece the last hit took (morts.js, shared with the game; every shot here strikes straight on, no zone)
const OWNER = { freeze: "Morse", shard: "Manchot", slit: "Fennec", burn: "Varan", dent: "Bouquetin", slit2: "Chouette", pit: "Grenouille", quill: "Lapin" };
const deathOf = (kind, pc) => mortPar(OWNER[kind], { tete: pc === 1, torse: pc === 0 });
const loseOf = { slit: 1, slit2: 1, burn: 4, pit: 3, freeze: 2 }; // how a limb at 0 goes; the rest lies cut (shortcut: in the game, pierced and crushed limbs hang limp; not drawn here)
// ---- the sounds, made up on the spot (no file): one per contact with silence between, each as long as what it goes with. Off when localStorage says muted
let actx = null, hiss = null, master = null, muted = true;
const SON = false; // shortcut: all sound off till its own pass (01/12, the user's ask); true brings back the sounds and the Son button
try { muted = !SON || localStorage.getItem("muted") === "1"; } catch {} // no storage: on
const sfx = () => {
  if (muted || !window.AudioContext) return null;
  if (!actx) {
    actx = new AudioContext(); master = actx.createGain(); master.gain.value = 0.5; master.connect(actx.destination);
    hiss = actx.createBuffer(1, actx.sampleRate * 2, actx.sampleRate); hiss.getChannelData(0).forEach((_, k, d) => (d[k] = Math.random() * 2 - 1));
  }
  actx.resume();
  return actx;
};
addEventListener("pointerdown", sfx, { once: true }); // the sound card wakes (~0.1 s) on the first press, not in the frame of the first hit
const env = (c, at, dur, peak, attack) => { const g = c.createGain(), t = c.currentTime + at; g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(peak, t + attack); g.gain.exponentialRampToValueAtTime(0.0001, t + dur); g.connect(master); return [g, t]; };
// filtered noise sweeping from one frequency to another; a tone sliding from one pitch to another
const noise = (type, from, to, dur, peak, at = 0, q = 1, attack = 0.005) => { const c = sfx(); if (!c) return; const [g, t] = env(c, at, dur, peak, attack), src = c.createBufferSource(), fl = c.createBiquadFilter(); src.buffer = hiss; src.loop = true; fl.type = type; fl.Q.value = q; fl.frequency.setValueAtTime(from, t); fl.frequency.exponentialRampToValueAtTime(to, t + dur); src.connect(fl).connect(g); src.start(t, Math.random() * 1.5); src.stop(t + dur); };
const tone = (type, from, to, dur, peak, at = 0, attack = 0.005) => { const c = sfx(); if (!c) return; const [g, t] = env(c, at, dur, peak, attack), o = c.createOscillator(); o.type = type; o.frequency.setValueAtTime(from, t); o.frequency.exponentialRampToValueAtTime(to, t + dur); o.connect(g); o.start(t); o.stop(t + dur); };
const rep = (n, every, fn) => { for (let k = 0; k < n; k++) fn(k * every * (0.6 + 0.8 * Math.random()), k); }; // n little sounds strewn over a stretch
const SFX = {
  // each weapon's hit
  freeze: (at) => { noise("lowpass", 1800, 300, 0.08, 0.6, at); tone("sine", 2400, 2300, 0.45, 0.06, at + 0.02); tone("sine", 3150, 3050, 0.4, 0.04, at + 0.02); }, // the spear's thunk, the ice ringing
  shard: (at) => { tone("triangle", 3400, 2600, 0.07, 0.12, at); noise("highpass", 5000, 7000, 0.03, 0.2, at); },
  slit: (at) => { noise("highpass", 2500, 6000, 0.1, 0.1, at); noise("bandpass", 900, 350, 0.16, 0.9, at + 0.04, 2); tone("sine", 380, 160, 0.1, 0.25, at + 0.05); }, // the swish, then the wet squelch
  burn: (at) => { noise("bandpass", 500, 1800, 0.25, 0.4, at, 0.7); noise("highpass", 4000, 6500, 1.5, 0.07, at + 0.1, 1, 0.15); }, // the whoosh, then the sizzle, the 1.5 s it burns
  dent: (at) => { tone("sine", 480, 170, 0.16, 0.6, at); tone("sine", 150, 55, 0.13, 0.5, at); noise("lowpass", 1600, 300, 0.06, 0.5, at); }, // a cartoon bonk
  pit: (at) => { noise("bandpass", 1300, 600, 0.08, 0.3, at); rep(10, 0.14, (d) => tone("sine", 280 + Math.random() * 500, 700 + Math.random() * 600, 0.05, 0.1, at + 0.1 + d)); }, // splash, then bubbling 1.5 s
  quill: (at) => { tone("triangle", 1900, 800, 0.05, 0.12, at); noise("highpass", 5000, 7000, 0.03, 0.12, at); }, // thwip
  // the falls: one sound a contact
  // as Fallout's: the weight at 120–600 Hz with a slap on top, not a sub-bass a laptop cannot play
  knee: (at) => { tone("sine", 280, 120, 0.12, 0.5, at); noise("bandpass", 900, 400, 0.1, 0.6, at, 1.5); noise("highpass", 2500, 2000, 0.03, 0.3, at); },
  body: (at) => { tone("sine", 230, 80, 0.28, 0.8, at); tone("sine", 95, 40, 0.3, 0.4, at); noise("bandpass", 1200, 250, 0.3, 1.1, at, 0.8); noise("highpass", 2500, 2000, 0.04, 0.6, at); }, // flop, with the slap on top
  tink: (at) => { tone("sine", 2300, 2100, 0.07, 0.12, at); },
  tap: (at) => { tone("sine", 340, 190, 0.09, 0.3, at); noise("bandpass", 1500, 700, 0.03, 0.25, at, 2); }, // a bounce
  plop: (at) => { tone("sine", 700, 180, 0.08, 0.3, at); }, // an eyeball landing
  // the deaths' own
  crackle: (at, dur) => rep(Math.round(dur * 30), 1 / 30, (d) => noise("highpass", 3000 + Math.random() * 3000, 2000, 0.02, 0.08 + Math.random() * 0.1, at + d)),
  shatter: (at) => { noise("bandpass", 2500, 1200, 0.35, 0.6, at, 0.8); rep(16, 0.03, (d) => tone("triangle", 1100 + Math.random() * 2400, 900, 0.09, 0.12, at + d)); },
  roar: (at, dur) => { noise("lowpass", 350, 900, dur, 0.3, at, 1, 0.3); SFX.crackle(at, dur); },
  gurgle: (at, dur) => rep(Math.round(dur * 9), 1 / 9, (d) => tone("sine", 110 + Math.random() * 160, 240 + Math.random() * 200, 0.09, 0.25, at + d)),
  crunch: (at) => { tone("sine", 200, 60, 0.3, 0.8, at); tone("sine", 90, 30, 0.4, 0.5, at); noise("bandpass", 1400, 300, 0.2, 1.2, at, 0.8); rep(6, 0.03, (d) => noise("bandpass", 1500 + Math.random() * 1500, 800, 0.03, 0.3, at + d, 4)); },
  boom: (at) => { tone("sine", 75, 24, 1.3, 0.6, at, 0.03); tone("sine", 190, 60, 0.8, 0.6, at, 0.02); noise("bandpass", 900, 160, 1.4, 1.4, at, 0.6, 0.05); noise("lowpass", 3000, 90, 1.5, 0.6, at, 1, 0.07); SFX.crackle(at + 0.05, 0.8); }, // it swells, crackles, dies away
  buzz: (at, dur) => { tone("sawtooth", 110, 116, dur, 0.1, at, 0.02); tone("square", 220, 230, dur, 0.04, at, 0.02); rep(Math.round(dur * 14), 1 / 14, (d) => noise("highpass", 6000, 3000, 0.03, 0.2, at + d)); },
  poof: (at) => noise("lowpass", 1500, 90, 0.45, 0.45, at, 1, 0.02),
  pew: (at) => { tone("square", 1700, 110, 0.38, 0.12, at); noise("highpass", 3000, 9000, 0.3, 0.12, at); }, // the vanishing: a falling pitch and a breath
  whoosh: (at) => noise("bandpass", 300, 1500, 0.4, 0.3, at, 2, 0.15),
};
SFX.slit2 = SFX.slit; // the twin blades cut the same

// ---- the voices: a buzz through a vowel's formants, its pitch drawn as a curve (Fallout's death cries fall ~600 → 230 Hz in 0.7 s)
const VOW = { a: [800, 1250, 2600], e: [480, 1900, 2600], i: [320, 2300, 3100], o: [430, 800, 2500], u: [330, 750, 2400] };
const voice = (at, { f, dur, vow = "a", up = 1, vib = 0, rough = 0, rate = 30, peak = 0.5, wave = "sawtooth" }) => {
  const c = sfx(); if (!c) return;
  const t = c.currentTime + at, g = c.createGain(), o = c.createOscillator(), a = c.createGain();
  g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(peak, t + 0.03); g.gain.setValueAtTime(peak, t + dur * 0.6); g.gain.linearRampToValueAtTime(0, t + dur); g.connect(master);
  o.type = wave; o.frequency.setValueCurveAtTime(Float32Array.from(f), t, dur); o.connect(a);
  const lfo = (hz, depth, to) => { const l = c.createOscillator(), lg = c.createGain(); l.frequency.value = hz; lg.gain.value = depth; l.connect(lg).connect(to); l.start(t); l.stop(t + dur); };
  if (vib) lfo(vib, f[0] * 0.05, o.frequency);
  if (rough) { a.gain.value = 1 - rough / 2; lfo(rate, rough / 2, a.gain); } // a growl, a croak, a bleat: the loudness beats
  VOW[vow].forEach((F, k) => { const b = c.createBiquadFilter(), bg = c.createGain(); b.type = "bandpass"; b.frequency.value = F * up; b.Q.value = 5; bg.gain.value = [3, 2, 0.8][k]; a.connect(b).connect(bg).connect(g); });
  o.start(t); o.stop(t + dur);
};
// each species' cry; `p` its pitch for a short yelp when hurt
const VOX = {
  morse: { p: 170, cry: { f: [130, 150, 120, 85], dur: 1.0, vow: "a", up: 0.85, rough: 0.6, rate: 28, peak: 0.85 } },
  manchot: { p: 800, cry: { f: [700, 1100, 1300, 900], dur: 0.38, vow: "i", up: 1.3, peak: 0.9 } },
  fennec: { p: 900, cry: { f: [950, 1250, 1050, 700], dur: 0.5, vow: "a", up: 1.4, peak: 0.2 } },
  varan: { p: 0 }, // it hisses, it has no voice
  bouquetin: { p: 450, cry: { f: [420, 450, 420, 330], dur: 0.9, vow: "e", rough: 0.8, rate: 7, peak: 0.25 } },
  chouette: { p: 450, cry: { f: [420, 400], dur: 0.25, vow: "u", wave: "triangle", peak: 0.32 }, two: { f: [380, 430, 330], dur: 0.7, vow: "u", wave: "triangle", peak: 0.32 } },
  grenouille: { p: 160, cry: { f: [110, 125, 95], dur: 0.8, vow: "a", up: 1.1, rough: 0.9, rate: 42, peak: 1.2 } },
  lapin: { p: 1200, cry: { f: [1400, 1750, 1500], dur: 0.7, vow: "i", up: 1.4, vib: 9, peak: 0.63 } },
};
const cry = (key, at = 0) => {
  const v = VOX[key];
  if (!v.cry) { noise("bandpass", 3600, 2400, 0.9, 1.25, at, 1.2, 0.08); tone("sine", 1800, 900, 0.04, 0.2, at + 0.9); return; } // shhhk
  voice(at, v.cry); if (v.two) voice(at + 0.35, v.two);
};
const yelp = (key, at = 0) => { const v = VOX[key]; if (!v.p) return noise("bandpass", 3600, 2800, 0.22, 0.8, at, 1.2, 0.02); voice(at, { ...v.cry, f: [v.p * 1.3, v.p * 1.05], dur: 0.2, vib: 0 }); };
Object.assign(SFX, { cry, yelp });
// test hook: plays fn into an offline context and hands back its samples (44.1 kHz mono)
window.renderSfx = async (fn, dur = 3) => {
  const keep = [actx, master, muted, hiss];
  actx = new OfflineAudioContext(1, 44100 * dur, 44100); actx.resume = () => {};
  master = actx.createGain(); master.gain.value = 0.5; master.connect(actx.destination); muted = false;
  hiss = actx.createBuffer(1, 88200, 44100); hiss.getChannelData(0).forEach((_, k, d) => (d[k] = Math.random() * 2 - 1));
  try { fn(); return (await actx.startRendering()).getChannelData(0); } finally { [actx, master, muted, hiss] = keep; }
};

const H = species.map(() => ({}));
const puddles = [], later = [], emitters = [];
const dropPuddles = (i) => { for (let k = puddles.length - 1; k >= 0; k--) if (puddles[k].i === i) puddles.splice(k, 1); };
const relever = (i) => {
  Object.assign(H[i], { hp: 100, lhp: [0, 70, 35, 35, 35, 35], frozen: [0, 0, 0, 0, 0, 0], lost: 0, hits: [], dk: 0, tD: 0, ua: T, gen: (H[i].gen ?? 0) + 1, kick: null, kb: [0, 0, 0], fl: null, bt: null, tC: 0, got: 0, box: null }); // tC: when its body starts burning away, got: when its essence was picked up, box: its burnBox
  dropPuddles(i);
  hitsDirty = true;
};
species.forEach((_, i) => relever(i));
const lostOf = (h, pc) => (h.lost >> (3 * (pc - 1))) & 7;
// a point of hero i's frame (world sizes) into the world, and back
const toWorld = (i, l) => { const sp = species[i]; return add(yawV(l, -sp.face), [sp.x, 0, sp.z]); };
// each piece's frame from the hero's (its units), standing idle: rows [M | t], l = M (q - c). The shader reads them (F), toPiece too.
// Its moves: rot("y", -a) is the shader's yaw(q, a), rot("x", a) its rx
const aff = (M, c) => M.flatMap((r) => [...r, -dot(r, c)]);
const restFrames = (i) => {
  const sp = species[i], g = sp.rig, h = H[i], u = h.ua + sp.ph, br = Math.sin(u * 2), sway = Math.sin(u * 1.1) * 0.06;
  const T0 = [0, (lostOf(h, 4) && lostOf(h, 5) ? g.drop : g.hip) + br * 0.006, 0]; // with no leg left, the torso sits on the ground
  const look = h.dk && h.fl ? (h.dk === 9 ? -0.7 : 0.55 * (1 - smooth(-0.5, -0.2, T - h.tD))) * smooth(0, 0.3, T - h.fl.t0) : 0; // stunned, it looks down at its belly (user 03/12: the underreaction), then looks up as the penny drops (SUR), its « o » mouth to the front; flattened: up at the stone coming down
  return [aff(I3, T0), aff(mul(rot("x", -look), mul(rot("y", -Math.sin(u * 0.7) * 0.35), rot("x", -br * 0.03))), add(T0, g.HP)), aff(rot("x", g.lift + sway), add(T0, g.A0)), aff(rot("x", -sway), add(T0, g.A1)), aff([[-1, 0, 0], [0, 1, 0], [0, 0, 1]], g.L0), aff(I3, g.L1)];
};
// a world point (or a direction) into the frame piece pc's shape is written in: the shader's moves, replayed
const toPiece = (i, pc, w, dir) => {
  const sp = species[i], h = H[i];
  let q = yawV(dir ? w : sub(w, [sp.x, 0, sp.z]), sp.face);
  if (!dir) q = scale(q, 1 / sp.s);
  q = leanV(q, h.kb);
  const F = restFrames(i)[pc];
  return [0, 4, 8].map((r) => F[r] * q[0] + F[r + 1] * q[1] + F[r + 2] * q[2] + (dir ? 0 : F[r + 3]));
};
const pick = (ro, rd) => {
  upload(); // the bodies as they are now, not as the last frame drew them (a hero just raised, a hit just landed)
  gl.bindFramebuffer(gl.FRAMEBUFFER, scene.fb); gl.viewport(0, 0, 1, 1); gl.enable(gl.DEPTH_TEST);
  uset("uniform1i", "pickMode", 1); uset("uniform3fv", "pro", ro); uset("uniform3fv", "prd", rd);
  drawScene(); gl.disable(gl.DEPTH_TEST);
  gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.FLOAT, px4);
  uset("uniform1i", "pickMode", 0); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, canvas.width, canvas.height);
  const m = px4[3] + 0.5;
  if (m < 1000) return null;
  return { p: [px4[0], px4[1], px4[2]], hero: Math.floor(m / 10000), pc: Math.floor((m % 10000) / 1000) - 1, rd };
};
// a shooter 4 m before the hero, aiming at a random spot of its body; or the ray given, a little shaken for the second shard on
const aimAt = (i) => { const sp = species[i], ro = toWorld(i, [(R() - 0.5) * 1.5, sp.tall * 0.6, 4]), at = toWorld(i, [(R() - 0.5) * 0.6 * sp.room, sp.tall * (0.12 + 0.8 * R()), 0]); return [ro, norm(sub(at, ro))]; };
const shake = ([ro, rd], k) => [ro, norm(rd.map((x) => x + (R() - 0.5) * k))];
// one shot's hit on hero i: returns true when it landed
const tryHit = (i, ray) => { const g = pick(...ray); return g && g.hero === i && g.pc >= 0 && g.pc <= 5 ? g : null; };
const addHit = (i, pc, kind, P, D, U, sz = 1) => { const h = H[i]; h.hits.push({ pc, kind, P, D, U, sz, t0: T }); if (h.hits.length > MAXHIT) h.hits.shift(); hitsDirty = true; };
const sideOf = (D) => { const a = Math.abs(D[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0], U = norm(cross(D, a)), k = R() * Math.PI; return norm(add(scale(U, Math.cos(k)), scale(cross(D, U), Math.sin(k)))); };
const say = (t) => { $("#evt").textContent = t; };

const lose = (i, pc, cause, at) => {
  const h = H[i], sp = species[i];
  if (lostOf(h, pc)) return;
  h.lost |= cause << (3 * (pc - 1)); h.frozen[pc] = 0;
  if (cause === 1) fx.spawn("blood", at, 25, 0.03);
  if (cause === 2) fx.spawn("ice", at, 30, 0.08 * sp.s);
  if (cause === 3) { fx.spawn("goo", at, 15, 0.05); puddles.push({ i, x: at[0], z: at[2], r: 0.16 * sp.s, t0: T }); }
  if (cause === 4) { fx.spawn("ash", at, 25, 0.08); fx.spawn("ember", at, 12, 0.05); puddles.push({ i, x: at[0], z: at[2], r: -0.1 * sp.s, t0: T }); }
  if (pc === 1) kill(i, cause === 1 ? 10 : cause === 2 ? 4 : cause === 3 ? 8 : 7);
};
const land = (i, W, { p, pc, rd }, at = 0) => {
  const h = H[i], sp = species[i], P = toPiece(i, pc, p, false), D = norm(toPiece(i, pc, rd, true)), U = sideOf(D);
  SFX[W.kind](at);
  if (pc && h.frozen[pc] && W.kind !== "freeze") { SFX.shatter(at); lose(i, pc, 2, p); return; } // a frozen limb bursts at the next hit
  const kind = W.kind, dmg = W.dmg * (pc === 1 ? 2 : 1) * ((kind === "slit" || kind === "slit2") && pc === 0 ? 0.5 : 1);
  if (kind === "freeze") { addHit(i, pc, HIT.FROST, P, D, U); addHit(i, pc, HIT.SPEAR, P, D, U); h.frozen[pc] = 1; fx.spawn("ice", p, 8, 0.03); fx.spawn("blood", p, 4, 0.02); }
  if (kind === "shard") { addHit(i, pc, HIT.SHARD, P, D, U); fx.spawn("ice", p, 3, 0.02); fx.spawn("blood", p, 3, 0.02); }
  if (kind === "slit") { addHit(i, pc, HIT.SLIT, P, D, U, 1.3); fx.spawn("blood", p, 12, 0.03, scale(U, 1.5)); }
  if (kind === "slit2") { const Wd = cross(D, U); [-1, 1].forEach((s) => addHit(i, pc, HIT.SLIT, add(P, scale(Wd, s * 0.03)), D, U)); fx.spawn("blood", p, 16, 0.04, scale(U, 1.5)); }
  if (kind === "burn") { addHit(i, pc, HIT.BURN, P, D, U); fx.spawn("ember", p, 10, 0.03); fx.spawn("smoke", p, 3, 0.02); emitters.push({ i, gen: h.gen, until: T + 1.5, every: 0.12, next: T, fn: () => { fx.spawn("smoke", p, 1, 0.03); fx.spawn("ember", p, 1, 0.03); } }); }
  if (kind === "dent") { addHit(i, pc, HIT.DENT, P, D, U); fx.spawn("dust", p, 6, 0.03); fx.spawn("blood", p, 2, 0.02); }
  if (kind === "pit") { addHit(i, pc, HIT.PIT, P, D, U); fx.spawn("goo", p, 6, 0.02); emitters.push({ i, gen: h.gen, until: T + 1.5, every: 0.15, next: T, fn: () => fx.spawn("bubble", p, 1, 0.03) }); }
  if (kind === "quill") { addHit(i, pc, HIT.QUILL, P, D, U); fx.spawn("blood", p, 2, 0.01); }
  h.hp -= dmg;
  if (pc) { h.lhp[pc] -= dmg; if (h.lhp[pc] <= 0) { if (pc === 1) h.hp = 0; else if (kind === "freeze") h.lhp[pc] = 1; else lose(i, pc, loseOf[kind] ?? 1, p); } } // a frozen limb holds, harpoon in, till the next hit bursts it
  if (h.hp <= 0) { kill(i, deathOf(kind, pc), kind); return; }
  // still standing: the damage's colour flashes on it, it reels back 0.4 s, and now and then a yelp
  const d = toPiece(i, 0, rd, true), l = Math.hypot(d[0], d[2]) || 1;
  h.kick = { t0: T, d: [d[0] / l, d[2] / l], amp: Math.min(0.22, 0.06 + W.dmg / 150), dur: 0.4 };
  h.fl = { t0: T, rgb: FLASH[kind] };
  if (R() < 0.6) yelp(species[i].key, at + 0.12);
};
const fire = (i, wk, ray) => {
  const W = WEAPONS[wk]; let hit = false;
  for (let n = 0; n < W.n && !H[i].dk; n++) {
    let g = null;
    for (let k = 0; k < 6 && !g; k++) g = tryHit(i, ray ? (n || k ? shake(ray, 0.08) : ray) : aimAt(i));
    if (g) { land(i, W, g, n * 0.08); hit = true; }
  }
  if (!hit) SFX.whoosh(0); // missed: still a sound
  const h = H[i];
  say(h.dk ? `${species[i].name} : ${DEATHS[h.dk]} !` : `${species[i].name} : ${Math.max(0, Math.round(h.hp))} PV`);
};
// the colour a hit flashes, by weapon and by death
const FLASH = Object.fromEntries(Object.entries({ freeze: "#7FD0FF", shard: "#E0F4FF", slit: "#FF4040", slit2: "#FF4040", burn: "#FF8A30", dent: "#FFF0C0", pit: "#9AF060", quill: "#FFE070",
  1: "#FFE8C0", 2: "#FFE070", 3: "#7FD0FF", 4: "#7FD0FF", 5: "#FF4040", 6: "#FF4040", 7: "#FF8A30", 8: "#9AF060", 9: "#FFF0C0", 10: "#FF4040", 11: "#FFC060", 12: "#80D8FF", 13: "#E0C8FF" }).map(([k, c]) => [k, lin(c)]));
// the deaths that fall: how long it stands stunned first (s, from..to), each contact with the ground (s after the fall starts), the part the blood spreads from, which way it falls (1 face down)
const FALL = {
  1: { lag: [0.5, 0.9], hits: [[0.55, "knee"], [0.8, "body"]], pool: 0, dir: 1 },
  2: { lag: [0.4, 0.7], hits: [[0.4, "body"]], pool: 0, dir: -1 },
  3: { lag: [0.8, 1.2], hits: [[0.6, "knee"], [0.9, "body"]], pool: 0, dir: -1 },
  5: { lag: [0.2, 0.4], hits: [[0.65, "body"], [1.5, "body"]], pool: 1, dir: -1 },
  6: { lag: [0.3, 0.5], hits: [[0.6, "knee"], [0.65, "knee"], [0.75, "body"]], pool: 1, dir: -1 },
  9: { lag: [0.8, 0.8], hits: [[0.15, "crunch"]], pool: 0, dir: 0 }, // the stun: the stone on its way down (corps.js stone())
  10: { lag: [0.6, 1.0], hits: [[0.75, "knee"], [1.05, "body"]], pool: 0, dir: -1 },
};
const IMPACT = { 1: "shard", 2: "quill", 3: "freeze", 4: "freeze", 5: "slit", 6: "slit", 7: "burn", 8: "pit", 9: "dent", 10: "slit" }; // finished off by a button: the hit's sound
// dead: what each death needs before the body is frozen in it, and what flies off after
const kill = (i, dk, why) => {
  const h = H[i], sp = species[i], g = sp.rig, at = (y, z = 0) => toWorld(i, [0, y * sp.s, z * sp.s]), mid = at(g.YC);
  if (h.dk) return;
  const holes = (n, kind) => { for (let k = 0; k < n; k++) { const gg = tryHit(i, aimAt(i)); if (gg) { const D = norm(toPiece(i, gg.pc, gg.rd, true)); addHit(i, gg.pc, kind, toPiece(i, gg.pc, gg.p, false), D, sideOf(D)); fx.spawn("blood", gg.p, kind === HIT.HOLE ? 6 : 2, 0.02, scale(gg.rd, 1.5)); } } };
  if (dk === 1) holes(10, HIT.HOLE);
  if (dk === 2) holes(14, HIT.QUILL);
  if (dk === 3) { // the harpoon right through the torso
    const ro = at(g.YC, 4), gg = tryHit(i, [ro, norm(sub(mid, ro))]);
    if (gg && gg.pc === 0) { const D = norm(toPiece(i, 0, gg.rd, true)); addHit(i, 0, HIT.GAPE, toPiece(i, 0, gg.p, false), D, sideOf(D), g.torsoW * 0.4); }
    fx.spawn("blood", at(g.YC, -g.ZB), 30, 0.05, scale(norm(sub(mid, ro)), 3)); fx.spawn("ice", at(g.YC, -g.ZB), 15, 0.05, scale(norm(sub(mid, ro)), 2));
  }
  if (dk === 10 && !lostOf(h, 1)) { h.lost |= 1; fx.spawn("blood", at(g.hip + g.HP[1]), 30, 0.03); }
  const F = FALL[dk], S = dsp(dk), L = F ? F.lag[0] + (F.lag[1] - F.lag[0]) * R() : 0, lag = L ? Math.max(STUN, L / S) : 0; // L: the stun as written, lag: as played, never under the realisation beat
  Object.assign(h, { dk, tD: T + lag, hp: 0, fl: { t0: T, rgb: FLASH[dk] }, kick: F?.dir ? { t0: T, d: [0, -F.dir], amp: 0.1, dur: lag, rear: true } : null }); // it rears up against the way it will fall
  slowUntil = performance.now() + 0; // slow motion after the blow, in ms: 600, then 200 (01/12: the player waited too long), 0 to try without
  const dd = (x) => x / S; // a time from now written at the deaths' first pace, as played (DSP)
  const gen = h.gen, after = (dt, fn) => later.push({ i, gen, at: T + dt, fn }), when = (dt, fn) => after(dd(dt), fn), emit = (t0, t1, every, fn) => emitters.push({ i, gen, next: T + dd(t0), until: T + dd(t1), every, fn });
  const onBody = () => at(g.TALL * R() * 0.9, (R() - 0.5) * 0.3);
  if (!why && IMPACT[dk]) SFX[IMPACT[dk]](0);
  if (F) {
    F.hits.forEach(([t, k]) => after(lag + deathR(dk, t), () => SFX[k](0)));
    after(lag + deathR(dk, F.hits.at(-1)[0]), () => { const c = heroBalls(i)[F.pool][0], w = toWorld(i, scale([c[0], 0, c[2]], sp.s)); puddles.push({ i, x: w[0], z: w[2], r: (dk === 9 ? 0.55 : 0.34) * sp.s, t0: T, blood: 1 }); });
  }
  if (dk === 10) emitters.push({ i, gen, next: T, until: T + lag, every: 0.04, fn: () => fx.spawn("blood", at(g.hip + g.HP[1]), 2, 0.02, [0, 1.2, 0]) }); // the neck spurting while it stands
  if (dk === 4) { SFX.crackle(0, 0.5 / S); when(1.8, () => SFX.shatter(0)); }
  if (dk === 7) SFX.roar(0, 2.6 / S);
  if (dk === 8) SFX.gurgle(0, 2.2 / S);
  if (dk === 9) after(lag + deathR(9, 1.2), () => SFX.whoosh(0));
  if (dk === 11) { // each piece thrown up high, landing with a thud and two little bounces; tufts of its coat drifting down
    h.bt = [0, 1, 2, 3, 4, 5].map((pc) => (pc ? [(R() - 0.5) * (sp.room / sp.s) * 0.9, g.O[pc][1], (R() < 0.5 ? -1 : 1) * (0.5 + 0.8 * R()), 1.4 + R()] : [(R() - 0.5) * 0.3, g.ZB * 0.8, -(0.3 + 0.3 * R()), 0.5]));
    SFX.boom(0);
    fx.spawn("flash", mid, 6, 0.15 * sp.s); fx.spawn("ember", mid, 40, 0.15 * sp.s); fx.spawn("smoke", mid, 25, 0.2 * sp.s); fx.spawn("blood", mid, 50, 0.15 * sp.s); fx.spawn("dust", at(0.05), 30, 0.2 * sp.s);
    fx.spawn("fur", mid, 60, 0.2 * sp.s, [0, 1, 0], PAL[Object.values(sp.cols)[0]]);
    h.bt.forEach((b, pc) => { if (pc && lostOf(h, pc)) return; const { t1 } = tossV(pieceAt(i, pc), b, b[3], 0); when(t1, () => SFX[pc ? "knee" : "body"](0)); when(t1 + 0.35, () => SFX.tap(0)); when(t1 + 0.52, () => SFX.tap(0)); });
    when(0.3, () => puddles.push({ i, x: mid[0], z: mid[2], r: 0.4 * sp.s, t0: T, blood: 1 }));
  }
  if (dk === 12) { // the bolts while it lights up, a puff when it goes black, then it falls to ash
    SFX.buzz(0, 1.3 / S);
    emit(0, 1.3, 0.03, () => fx.spawn("bolt", onBody(), 3, 0.05));
    when(1.3, () => { SFX.poof(0); fx.spawn("smoke", mid, 12, 0.15 * sp.s); });
    emit(1.3, 1.8, 0.08, () => fx.spawn("smoke", onBody(), 1, 0.05));
    when(1.8, () => { SFX.crackle(0, 0.8 / S); const o = at(0); puddles.push({ i, x: o[0], z: o[2], r: -0.42 * sp.s, t0: T }); });
    emit(1.8, 2.7, 0.05, () => fx.spawn("ash", onBody(), 2, 0.1));
  }
  if (dk === 13) { // a flash, and nothing left but the eyes, smoking, a moment in the air before they drop
    SFX.pew(0);
    fx.spawn("flash", mid, 4, 0.1 * sp.s); fx.spawn("spark", mid, 40, 0.2 * sp.s); emit(0, 0.4, 0.02, () => fx.spawn("spark", onBody(), 2, 0.03));
    emit(0.4, 2.4, 0.14, () => { const [c] = vanishEyes(i, dT(h)); [-1, 1].forEach((k) => fx.spawn("smoke", toWorld(i, scale(add(c, [k * sp.eye[0], 0, 0]), sp.s)), 1, 0.01)); });
    const { t1 } = tossV([0, sp.eye[1], 0], [0, sp.eye[3], 0], 0, 0);
    [0, 0.35, 0.52].forEach((d, k) => when(0.9 + t1 + d, () => SFX[k ? "tap" : "plop"](0)));
  }
  if (dk === 4) when(1.8, () => { for (let k = 0; k < 9; k++) fx.spawn("ice", at((g.TALL * k) / 9), 9, 0.15 * sp.s); });
  if (dk === 5) fx.spawn("blood", mid, 40, 0.1);
  if (dk === 6) for (let k = 0; k < 5; k++) fx.spawn("blood", at((g.TALL * (k + 0.5)) / 5), 8, 0.08);
  if (dk === 7) { emit(0, 2.6, 0.04, () => { fx.spawn("ember", onBody(), 1, 0.05); fx.spawn("smoke", onBody(), 1, 0.05); }); emit(1.3, 2.8, 0.05, () => fx.spawn("ash", onBody(), 2, 0.1)); when(1.3, () => puddles.push({ i, x: mid[0], z: mid[2], r: -0.42 * sp.s, t0: T })); }
  if (dk === 8) { puddles.push({ i, x: mid[0], z: mid[2], r: 0.55 * sp.room, t0: T }); emit(0, 2.6, 0.06, () => fx.spawn("bubble", at(g.TALL * 0.3 * R()), 1, 0.15 * sp.s)); emit(0, 1.5, 0.1, () => fx.spawn("goo", onBody(), 1, 0.05)); }
  if (dk === 9) after(lag + 0.12, () => { fx.spawn("dust", at(0.05), 40, 0.2 * sp.s); fx.spawn("blood", at(0.05), 15, 0.1); });
  // once still, it burns away in its region's fire, and its essence comes out of it like a soul, floating there till picked up
  const still = MORT - EDUR; // every death the same length (the game's wait before coming back)
  h.tC = T + still;
  after(still + EDUR, () => dropPuddles(i)); // its blood and ash, shrunk with it (upload), gone with it
  after(still + EREADY, () => say(`Le corps de ${sp.name} s'est consumé : clique sa flamme pour ramasser son essence.`));
  say(`${sp.name} : ${DEATHS[dk]} !`);
};
// a dead hero's box round its balls (its frame, unscaled) as it starts burning: middle and half size, for its grid and its burning (kept: the burning takes the balls away); its top no higher than 0.7 of its height
// and its trunk (its biggest ball): where its essence comes out, not in the void between a head flown off and the rest
const burnBox = (i) => {
  const h = H[i], sp = species[i];
  if (!h.box) {
    const bs = heroBalls(i); if (h.dk === 9) bs.pop(); // the stone, flown off, left out
    if (!bs.length) bs.push([sp.consts.B.c, sp.consts.B.r]); // nothing left of it (the ice statue shattered): where it stood
    const lo = [0, 1, 2].map((k) => Math.min(...bs.map(([c, r]) => c[k] - r))), hi = [0, 1, 2].map((k) => Math.max(...bs.map(([c, r]) => c[k] + r)));
    h.box = { c: lo.map((x, k) => (x + hi[k]) / 2), e: hi.map((x, k) => (x - lo[k]) / 2), trunk: bs.reduce((a, b) => (b[1] > a[1] ? b : a))[0] };
    h.box.top = Math.min(h.box.c[1] + h.box.e[1], sp.consts.G[0] * 0.7);
  }
  return h.box;
};
// a hero's fire, from the start of its burning to its essence picked up: its middle, width, height, strength; null: none
const essence = (i) => {
  const h = H[i], sp = species[i], ce = T - h.tC;
  if (!h.dk || !h.tC || ce < 0) return null;
  // k: the share of the body gone, the very curve of the shader's burnTop (smoothstep over EDUR): the essence grows by what the body loses.
  // Its foot stays where it appears, over the trunk: it only grows upward, to float there (its middle at 0.75 m), then bobs (L)
  const { trunk: c, top } = burnBox(i), k = smooth(0, EDUR, ce), L = smooth(EDUR, EDUR + 0.35, ce), hh = 1.0 * k;
  const at = toWorld(i, scale([c[0], top, c[2]], sp.s)), foot = 0.75 - 1.0 / 2 + 0.06 * Math.sin(T * 2.2 + i) * L;
  const e = { c: [at[0], foot + hh * 0.5, at[2]], w: 0.85 * Math.sqrt(k), h: hh, beam: 80 * k * k, life: L < 1 ? Math.min(1, k * 4) : 0.9 + 0.1 * Math.sin(T * 5 + i) };
  if (!h.got) return e;
  const g = (T - h.got) / 0.6; // picked up: it shoots up, thinning out
  return g > 1 ? null : { ...e, c: [e.c[0], e.c[1] + 2.5 * g * g, e.c[2]], w: e.w * (1 - 0.6 * g), h: e.h * (1 + g), life: 1 - g };
};
let essences = 0;
// picks up hero i's essence, once it floats
const ramasser = (i) => {
  const h = H[i], e = essence(i);
  if (!e || h.got || T - h.tC < EREADY) return false;
  h.got = T; essences++;
  fx.spawn("flash", e.c, 3, 0.05, [0, 0, 0], lin(HOME[species[i].key]));
  SFX.tap(0);
  say(`Essence de ${species[i].name} ramassée · ${essences} en tout.`);
  return true;
};

// ---- the buttons
const tirer = $("#tirer");
let wsel = "harpon";
Object.entries(WEAPONS).forEach(([k, W]) => { const b = document.createElement("button"); b.dataset.w = k; b.textContent = W.name; tirer.append(b); });
tirer.querySelectorAll("button").forEach((b) => b.addEventListener("click", () => { wsel = b.dataset.w; tirer.querySelectorAll("button").forEach((o) => o.classList.toggle("on", o === b)); if (!each((i) => !H[i].dk && (fire(i, wsel), true))) SFX.tap(0); })); // every button sounds: on no one standing, a tap
const achever = $("#achever");
DEATHS.forEach((d, k) => { if (!k) return; const b = document.createElement("button"); b.textContent = d[0].toUpperCase() + d.slice(1); b.addEventListener("click", () => { if (!each((i) => !H[i].dk && (kill(i, k), true))) SFX.tap(0); }); achever.append(b); });
$("#relever").addEventListener("click", () => { each(relever); say("Relevés."); });
$("#rictus").addEventListener("click", async (ev) => {
  const on = progL === progV; ev.target.classList.toggle("on", on);
  if (on) { progG ??= await programme(gl, VS, FSG, { a: 0 }); progL = progG; } else progL = progV;
  say(on ? "Le rictus des cartes d'exploit." : "Visages normaux.");
});
const son = $("#son"), showSon = () => (son.textContent = muted ? "🔇 Son coupé" : "🔊 Son");
son.addEventListener("click", () => { muted = !muted; try { localStorage.setItem("muted", muted ? "1" : "0"); } catch {} if (muted) actx?.suspend(); showSon(); });
showSon(); son.hidden = !SON;
// the cut buttons: bit = the piece (1 head, 2 right arm, 4 left arm, 8 right leg, 16 left leg), cut clean
$("#coupe").querySelectorAll("button[data-c]").forEach((b) => b.addEventListener("click", () => {
  const bit = +b.dataset.c, pcs = [1, 2, 4, 8, 16].map((m, k) => (bit & m ? k + 1 : 0)).filter(Boolean);
  const cut = each((i) => {
    const h = H[i], was = h.lost;
    if (bit === 0) { h.lost = 0; h.frozen.fill(0); return; }
    const all = pcs.every((pc) => lostOf(h, pc));
    pcs.forEach((pc) => { if (pcs.length > 1 || !all) { if (!lostOf(h, pc)) h.lost |= 1 << (3 * (pc - 1)); } else h.lost &= ~(7 << (3 * (pc - 1))); });
    return h.lost & ~was; // a piece newly off
  });
  if (cut) SFX.slit(0); // sewn back on: silent
}));
let drag = null, moved0 = 0;
canvas.addEventListener("pointerdown", (e) => { drag = [e.clientX, e.clientY]; moved0 = 0; canvas.setPointerCapture(e.pointerId); canvas.style.cursor = "grabbing"; });
canvas.addEventListener("pointerup", (e) => {
  drag = null; canvas.style.cursor = "grab";
  if (moved0 > 4) return;
  // a click on a hero: the chosen weapon hits right there
  const r = canvas.getBoundingClientRect(), x = ((e.clientX - r.left) / r.width) * 2 - 1, y = 1 - ((e.clientY - r.top) / r.height) * 2, fov = Math.tan((40 * Math.PI) / 360), asp = r.width / r.height;
  const rd = norm(add(add(scale(CAM.right, x * asp * fov), scale(CAM.up, y * fov)), scale(CAM.back, -1)));
  if (H.some((h, i) => { const e = essence(i), v = e && sub(e.c, CAM.eye), t = e && dot(v, rd); return e && t > 0 && Math.hypot(...sub(v, scale(rd, t))) < Math.max(e.w, e.h) * 0.6 && ramasser(i); })) return; // a click on a floating essence picks it up
  const g = pick(CAM.eye, rd);
  if (g && g.pc >= 0 && g.pc <= 5 && !H[g.hero].dk) fire(g.hero, wsel, [CAM.eye, rd]);
});
canvas.addEventListener("pointermove", (e) => {
  if (!drag) return;
  moved0 += Math.abs(e.clientX - drag[0]) + Math.abs(e.clientY - drag[1]);
  goal.yaw -= (e.clientX - drag[0]) * 0.006; goal.pitch = Math.max(-0.05, Math.min(1.2, goal.pitch + (e.clientY - drag[1]) * 0.004));
  drag = [e.clientX, e.clientY];
});
canvas.addEventListener("wheel", (e) => { e.preventDefault(); goal.dist = Math.max(0.9, Math.min(16, goal.dist * Math.exp(e.deltaY * 0.001))); }, { passive: false });

const size = () => { const k = +$("#def").value; canvas.width = Math.round(canvas.clientWidth * devicePixelRatio * k); canvas.height = Math.round(canvas.clientHeight * devicePixelRatio * k); gl.viewport(0, 0, canvas.width, canvas.height); sceneSize(canvas.width, canvas.height); };
addEventListener("resize", size);
$("#def").addEventListener("change", size);
size();

const place3 = () => {
  const cp = Math.cos(view.pitch), back = [Math.sin(view.yaw) * cp, Math.sin(view.pitch), Math.cos(view.yaw) * cp];
  const right = [back[2], 0, -back[0]].map((v) => v / Math.hypot(back[0], back[2])), up = [back[1] * right[2] - back[2] * right[1], back[2] * right[0] - back[0] * right[2], back[0] * right[1] - back[1] * right[0]];
  Object.assign(CAM, { right, up, back, eye: [view.x + back[0] * view.dist, view.y + back[1] * view.dist, view.z + back[2] * view.dist], m: [...right, ...up, ...back] });
  uset("uniformMatrix3fv", "cam", false, CAM.m);
  uset("uniform3fv", "eye", CAM.eye);
};
// each hero's balls in the world: the living body's bound, moved as each part of a death moves it (the shader's dpart, undone), the laid pieces, the remains, the stone
const sqr = (x) => x * x, cl01 = (x) => Math.max(0, Math.min(1, x)), smooth = (a, b, x) => { const k = cl01((x - a) / (b - a)); return k * k * (3 - 2 * k); };
const rollV = (q, a) => { const c = Math.cos(a), s = Math.sin(a); return [c * q[0] - s * q[1], s * q[0] + c * q[1], q[2]]; };
const unfall = (c, t, dir, z, delay, dur) => add(rxV(sub(c, [0, 0, z]), -dir * 1.5 * sqr(cl01((t - delay) / dur))), [0, 0, z]);
// the shader's toss: thrown hh over P0, landing on P1, bouncing twice; t1: when it first lands
const tossV = (P0, P1, hh, t) => {
  t = Math.max(t, 0);
  const vy = Math.sqrt(19.6 * hh), t1 = (vy + Math.sqrt(vy * vy + 19.6 * Math.max(P0[1] - P1[1], 0))) / 9.8;
  let y, s;
  if (t < t1) { y = P0[1] + vy * t - 4.9 * t * t; s = (0.8 * t) / t1; }
  else if (t < t1 + 0.35) { const k = (t - t1) / 0.35; y = P1[1] + 0.6 * k * (1 - k); s = 0.8 + 0.15 * k; }
  else if (t < t1 + 0.52) { const k = (t - t1 - 0.35) / 0.17; y = P1[1] + 0.14 * k * (1 - k); s = 0.95 + 0.05 * k; }
  else { y = P1[1]; s = 1; }
  return { p: [P0[0] + (P1[0] - P0[0]) * s, y, P0[2] + (P1[2] - P0[2]) * s], s, t1 };
};
const pieceAt = (i, pc) => add(species[i].consts.ST[pc], [0, species[i].rig.hip, 0]); // a piece's pivot, standing
// the vanished hero's eyes: their middle, and how far they have rolled apart (0..1)
// squashed or blown up, its two eyes thrown out (corps.js popEyes: the same throws), for the balls round them
const popEyesV = (i, t) => { const sp = species[i], e = sp.eye, r = Math.max(e[3] * 1.6, 0.05), [TALL] = sp.consts.G, G2 = sp.consts.G2, dk = H[i].dk; return [1, -1].map((sg, k) => { const hz = (((i * 2 + k) * 0.618034 + 0.3) % 1) - 0.5;
  return dk === 9 ? tossV([sg * e[0] * 1.54, e[1] * 0.1 + r, e[2] * 1.54], [sg * (G2[0] * 1.15 + TALL * (0.3 + 0.15 * hz)), r, e[2] + TALL * 0.5 * hz], TALL * 0.35, t - 0.12).p
    : tossV([sg * e[0], e[1], e[2]], [sg * TALL * (0.6 + 0.5 * hz), r, e[2] + TALL * (0.2 + 0.9 * hz)], TALL * 0.9, t).p; }); };
const vanishEyes = (i, t) => { const e = species[i].eye, { p, s } = tossV([0, e[1], e[2]], [0, e[3], e[2] + 0.12], 0, t - 0.9); return [p, s]; };
const heroBalls = (i) => {
  const h = H[i], sp = species[i], { G, G2, B, BS, BL } = sp.consts, [TALL, ZB, ZF, YC] = G, c = BS.c, r = BS.r + 0.3, dk = h.dk, t = dT(h); // + 0.3: the shader's own margin round the bound
  if (!dk) return [[B.c, B.r + 0.3]];
  if (h.tC && T - h.tC > EDUR) return []; // burnt away
  const out = [];
  let n = dk === 5 ? 2 : dk === 6 ? 3 : dk === 11 ? 0 : 1;
  if ((dk === 4 && t > 1.8) || (dk === 8 && t > 2.2) || (dk === 12 && t > 2.7) || (dk === 13 && t > 0.4)) n = 0;
  for (let j = 0; j < n; j++) {
    if (dk === 1) out.push([unfall(c, t, -1, ZF, 0.1, 0.7), r]);
    else if (dk === 2) out.push([unfall(c, t, 1, -ZB, 0.05, 0.35), r]);
    else if (dk === 3 || dk === 10) out.push([unfall(c, t, 1, -ZB, dk === 3 ? 0.2 : 0.35, 0.7), r]);
    else if (dk === 5 && j === 0) out.push([unfall(c, t, -1, ZF, 0.9, 0.6), r]);
    else if (dk === 5) { const P = [0, YC, -ZB]; out.push([sub(add(rxV(sub(c, P), -1.5 * smooth(0.05, 0.5, t)), P), [0, YC * sqr(cl01((t - 0.3) / 0.35)), 0]), r]); }
    else if (dk === 6 && j === 1) out.push([unfall(c, t, 1, -ZB, 0.15, 0.6), r]);
    else if (dk === 6) { const sg = j === 0 ? 1 : -1, P = [sg * G2[0], 0, 0]; out.push([add(rollV(sub(c, P), -sg * 1.55 * sqr(cl01((t - 0.05) / 0.55))), P), r]); }
    else if (dk === 8 || dk === 9) { const kk = dk === 8 ? 1 - 0.88 * smooth(0, 2, t) : 1 - 0.9 * cl01(t / 0.12), w = 1 + (1 - kk) * (dk === 8 ? 0.9 : 0.6); out.push([[c[0] * w, c[1] * kk, c[2] * w], r * w + 0.03]); }
    else out.push([c, r]);
  }
  if ([1, 2, 3, 4, 5].some((pc) => lostOf(h, pc) === 1)) out.push([BL.c, BL.r + 0.3]); // the laid pieces
  if (dk === 8) out.push([[0, 0, 0], 0.72]);
  if (dk === 11) h.bt.forEach((b, pc) => { if (!pc || !lostOf(h, pc)) out.push([tossV(pieceAt(i, pc), b, b[3], t).p, sp.consts.AR[pc] + 0.3]); });
  if (dk === 12 && t > 2) out.push([[0, 0.15, 0.1], 0.45]); // the eyes on the ash
  if (dk === 13) { const e = sp.eye, [c, s] = vanishEyes(i, t); out.push([c, e[0] * (1 + 0.7 * s) + e[3] + 0.3]); }
  if ((dk === 9 && t > 0.12) || (dk === 11 && t > 0)) popEyesV(i, t).forEach((c) => out.push([c, Math.max(sp.eye[3] * 1.6, 0.05) + 0.3])); // before the stone, which burnBox leaves out (the last)
  if (dk === 9) { const y0 = TALL + 0.2, H0 = TALL + 1.7, y = (t < 0 ? H0 - (H0 - y0) * sqr(cl01(t / STUN + 1)) : y0 + (TALL * 0.1 - TALL) * cl01(t / 0.12)) + sqr(Math.max(t - 1.2, 0)) * 9; out.push([[0, y, (ZF - ZB) * 0.5], Math.hypot(G2[0] * 1.15, 0.2, (ZB + ZF) * 0.65) + 0.4]); } // the stone
  return out;
};
const hbA = new Float32Array(32 * 4), hRA = new Int32Array(48), hsA = new Float32Array(48 * 4);
const lostA = new Int32Array(8), hNA = new Int32Array(8), dieA = new Float32Array(32), uaA = new Float32Array(8), pudA = new Float32Array(NPUD * 4);
const fhA = new Float32Array(32), fwA = new Float32Array(32), ecA = new Float32Array(species.flatMap((sp) => [...[1, 3, 5].map((k) => parseInt(HOME[sp.key].slice(k, k + 2), 16) / 255), 0]));
const fA = new Float32Array(48 * 12), hmA = new Float32Array(8 * 12), kbA = new Float32Array(32), flA = new Float32Array(32), btA = new Float32Array(48 * 4), kdA = new Float32Array(24), pkA = new Int32Array(NPUD);
const upload = () => {
  H.forEach((h, i) => {
    // the lean: a hit's quick reel back and slow return over 0.4 s; before a fall, rearing up and holding it till the fall starts
    const k = h.kick ? T - h.kick.t0 : 1e3, K = h.kick;
    const a = !K || k > K.dur ? 0 : K.rear ? K.amp * smooth(0, 0.15, k) * (1 - smooth(K.dur - 0.12, K.dur, k)) : K.amp * Math.sin((Math.min(k / 0.07, 1) * Math.PI) / 2) * (1 - smooth(0.07, K.dur, k));
    h.kb = a ? [...K.d, a] : [0, 0, 0];
    kbA.set([...h.kb, 0], i * 4);
    const w = h.fl ? Math.max(0, 1 - (T - h.fl.t0) / 0.25) ** 2 * 1.0 : 0;
    flA.set(w ? [...h.fl.rgb, w] : [0, 0, 0, 0], i * 4);
    if (h.bt) h.bt.forEach((b, pc) => btA.set(b, (i * 6 + pc) * 4));
  });
  uset("uniform4fv", "KB", kbA); uset("uniform4fv", "FL", flA); uset("uniform4fv", "EC", ecA); uset("uniform4fv", "BT", btA);
  uset("uniform3fv", "KD", kdA.map((_, k) => { const i = k / 3 | 0, sp = species[i], d = yawV([CAM.eye[0] - sp.x, 0, CAM.eye[2] - sp.z], sp.face); return d[k % 3]; })); // here the killer is the one looking: the eyes left behind stare at the camera
  H.forEach((h, i) => { if (!h.dk) h.ua = T; lostA[i] = h.lost; hNA[i] = h.hits.length; dieA[i * 4] = h.dk; dieA[i * 4 + 1] = dT(h); const burning = h.dk && h.tC && T >= h.tC; dieA[i * 4 + 2] = burning ? T - h.tC : -1; dieA[i * 4 + 3] = burning ? burnBox(i).top : 0; uaA[i] = h.ua;
    const e = essence(i); fhA.set(e ? [...e.c, i * 0.37] : [0, 0, 0, 0], i * 4); fwA.set(e ? [e.w, e.h, e.life, e.beam] : [0, 0, 0, 0], i * 4); });
  uset("uniform4fv", "FH", fhA); uset("uniform4fv", "FW", fwA);
  uset("uniform1iv", "lost", lostA); uset("uniform1iv", "hN", hNA); uset("uniform4fv", "die", dieA); uset("uniform1fv", "ua", uaA);
  species.forEach((sp, i) => { restFrames(i).forEach((m, pc) => fA.set(m, (i * 6 + pc) * 12)); hmA.set(aff(rot("y", -sp.face), [sp.x, 0, sp.z]), i * 12); });
  uset("uniformMatrix3x4fv", "F", false, fA); uset("uniformMatrix3x4fv", "HM", false, hmA);
  while (puddles.length > NPUD) puddles.shift();
  puddles.forEach((p, k) => { const h = H[p.i], gone = h?.tC && T >= h.tC ? smooth(0, EDUR, T - h.tC) : 0; pudA.set([p.x, p.z, p.r * (1 - gone), p.t0], k * 4); pkA[k] = p.blood ? 1 : 0; }); // its blood and ash shrink as the body burns
  uset("uniform4fv", "pud", pudA); uset("uniform1iv", "pk", pkA); uset("uniform1i", "npud", puddles.length);
  hbA.fill(0);
  species.forEach((sp, i) => {
    const bs = heroBalls(i);
    if (bs.length > 4) { const m = hull(bs.splice(3)); bs.push([m.c, m.r]); } // four a hero: the rest in one
    bs.forEach(([c, r], k) => hbA.set([...toWorld(i, scale(c, sp.s)), r * sp.s], (i * 4 + k) * 4));
  });
  uset("uniform4fv", "HB", hbA);
  uset("uniform1i", "LIVE", H.reduce((m, h, i) => (h.dk ? m : m | (1 << i)), 0));
  dyingDrawn = H.some((h, i) => h.dk && hbA[i * 16 + 3] > 0); // its balls: none once burnt away
  if (hitsDirty) {
    hitData.fill(0);
    // sorted by piece, each keeping its rank; per piece, a ball round what sticks out (shards, quills, harpoons, crystals, blisters)
    hsA.fill(0);
    H.forEach((h, i) => {
      let k = 0;
      for (let pc = 0; pc < 6; pc++) {
        const k0 = k, out = [];
        h.hits.forEach((t, j) => {
          if (t.pc !== pc) return;
          hitData.set([...t.P, t.pc + 8 * t.kind + 128 * j, ...t.D, t.t0, ...t.U, t.sz], (i * MAXHIT * 3 + k++ * 3) * 4);
          const reach = [0.12, 0.33, 0, 0, 0, 0.06 * t.sz + 0.06, 0.14, 0.88, 1.17, 0][t.kind];
          if (reach) out.push([t.P, reach]);
        });
        hRA[i * 6 + pc] = k0 | (k << 8);
        const b = out.length ? hull(out) : { c: [0, 0, 0], r: -1e3 };
        hsA.set([...b.c, b.r], (i * 6 + pc) * 4);
      }
    });
    uset("uniform1iv", "hR", hRA); uset("uniform4fv", "HS", hsA);
    gl.bindTexture(gl.TEXTURE_2D, hitTex);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, MAXHIT * 3, 8, gl.RGBA, gl.FLOAT, hitData);
    hitsDirty = false;
  }
  bakeSettled();
};
// two grids, one slot a hero: falling, its body as it stood (pose: its moving parts read it in their own frame, poseGrid), once its hits have grown (frost crystals: 0.3 s);
// still (STILL says when each death stops moving, long before it burns since all last MORT), the whole of it where it lies, till burnt away. A change of any of it measures again.
// One a frame: eight dead at once would freeze one image
const bakeSettled = () => {
  let one = false;
  species.forEach((sp, i) => {
    const h = H[i], still = h.dk && h.tC && T >= Math.min(h.tC, h.tD + deathR(h.dk, STILL[h.dk] ?? 0) + 0.1), pose = h.dk && h.dk !== 11 && !still && T > h.tD && h.hits.every((x) => T - x.t0 > 0.3); // every death in one or more parts reads it (the blast's pieces are their own)
    const key = (still && T - h.tC < EDUR) || pose ? [still ? "lies" : "pose", h.gen, h.dk, h.tD, h.lost, h.hits.length, h.hits.at(-1)?.t0, $("#fondu").value].join() : "";
    if (key === baked[i] || (key && one)) return;
    one ||= !!key;
    baked[i] = key; ceA[i * 4 + 3] = 0;
    if (!key) return;
    const { c, e: half } = still ? burnBox(i) : { c: species[i].consts.BS.c, e: Array(3).fill(species[i].consts.BS.r + 0.1) };
    cbA.set([...c, still ? 0 : 1], i * 4); ceA.set(half, i * 4);
    uset("uniform4fv", "CB", cbA); uset("uniform4fv", "CE", ceA); // its margin still 0: the bake measures the body itself
    gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_3D, null); gl.activeTexture(gl.TEXTURE0); // drawn into, it cannot be read
    gl.viewport(0, 0, NG, NG); gl.disable(gl.DEPTH_TEST);
    uset("uniform1i", "pickMode", 2); uset("uniform1i", "bakeI", i);
    for (let z = 0; z < NG; z++) { // a slice into the float target, then copied into its layer of the grid
      gl.bindFramebuffer(gl.FRAMEBUFFER, scene.fb); uset("uniform1i", "bakeZ", z); drawWith(progM); // only the dying are measured
      gl.bindFramebuffer(gl.FRAMEBUFFER, bakeFbo); gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, sdfTex, 0, i * NG + z); gl.useProgram(copie); gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    uset("uniform1i", "pickMode", 0); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, canvas.width, canvas.height);
    gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_3D, sdfTex); gl.activeTexture(gl.TEXTURE0);
    ceA[i * 4 + 3] = Math.hypot(...half.map((e) => (2 * e) / (NG - 1))) * 0.5 + 0.006; // half a cell's diagonal (a distance read between 8 corners is off by no more), and the blisters' bubbling
  });
  uset("uniform4fv", "CB", cbA); uset("uniform4fv", "CE", ceA);
};
let last = performance.now(), avg = 16, done = null;
const frame = (now) => {
  // the GPU still on the last image: skip this one. Else, slower than the screen, images pile up (5 at 120 Hz): the view lags 60 ms behind and each click's aim waits for them all
  if (done && gl.getSyncParameter(done, gl.SYNC_STATUS) !== gl.SIGNALED) { requestAnimationFrame(frame); return; }
  if (done) gl.deleteSync(done);
  const real = Math.min(0.05, (now - last) / 1000); last = now;
  const dt = hold !== null ? 0 : real * (now < slowUntil ? 0.25 : 1); T += dt;
  for (let k = later.length - 1; k >= 0; k--) { const e = later[k]; if (e.gen !== H[e.i].gen) later.splice(k, 1); else if (T >= e.at) { later.splice(k, 1); e.fn(); } }
  for (let k = emitters.length - 1; k >= 0; k--) { const e = emitters[k]; if (e.gen !== H[e.i].gen || T > e.until) { emitters.splice(k, 1); continue; } while (e.next <= T) { e.fn(); e.next += e.every; } }
  const kk = 1 - Math.exp(-real * 6);
  for (const key in view) view[key] += (goal[key] - view[key]) * kk;
  place3();
  uset("uniform2f", "R", canvas.width, canvas.height);
  uset("uniform1f", "T", T); uset("uniform1f", "K", +$("#fondu").value); uset("uniform1f", "fov", Math.tan((40 * Math.PI) / 360));
  upload(); smPass();
  gl.bindFramebuffer(gl.FRAMEBUFFER, scene.fb); gl.viewport(0, 0, canvas.width, canvas.height);
  gl.enable(gl.DEPTH_TEST); gl.depthMask(true);
  drawScene(true);
  fx.step(dt);
  gl.depthFunc(gl.LEQUAL); gl.depthMask(false); gl.colorMask(true, true, true, false); // the bits leave the alpha alone: the occlusion reads it
  fx.draw(CAM.m, CAM.eye, Math.tan((40 * Math.PI) / 360), canvas.width / canvas.height, canvas.height);
  gl.depthMask(true); gl.colorMask(true, true, true, true);
  present();
  done = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0); gl.flush();
  avg += (real * 1000 - avg) * 0.05;
  $("#ms").textContent = `${canvas.width}×${canvas.height} px · ${avg.toFixed(1)} ms par image · ${Math.round(1000 / avg)} i/s`;
  requestAnimationFrame(frame);
};
requestAnimationFrame(frame);
ch.fin();
// for the tests: one frame, the GPU waited for; snap() jumps the camera to its goal at once
window.bench = (n = 30) => { const t0 = performance.now(); for (let k = 0; k < n; k++) { smPass(); gl.bindFramebuffer(gl.FRAMEBUFFER, scene.fb); gl.viewport(0, 0, canvas.width, canvas.height); gl.enable(gl.DEPTH_TEST); drawScene(true); present(); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px1); } return (performance.now() - t0) / n; }; // the whole image: shadows (every other), body, occlusion
const px1 = new Uint8Array(4);
window.benchParts = (n = 20) => { // ms per pass: the sun's view, the main image, the occlusion and copy (each waited for)
  const f4 = new Float32Array(4), sync = (fb) => { gl.bindFramebuffer(gl.FRAMEBUFFER, fb); fb ? gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.FLOAT, f4) : gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px1); }, r = [0, 0, 0];
  for (let k = 0; k < n; k++) {
    let t = performance.now(); smPass(true); sync(sm.fb); r[0] += performance.now() - t;
    t = performance.now(); gl.bindFramebuffer(gl.FRAMEBUFFER, scene.fb); gl.viewport(0, 0, canvas.width, canvas.height); gl.enable(gl.DEPTH_TEST); drawScene(true); sync(scene.fb); r[1] += performance.now() - t;
    t = performance.now(); present(); sync(null); r[2] += performance.now() - t;
  }
  return r.map((x) => +(x / n).toFixed(2));
};
window.snap = (g) => { Object.assign(goal, g); Object.assign(view, goal); };
// the tests: a scene copied from one page to another, and its pixels
window.state = () => JSON.stringify({ T, H, puddles });
window.setState = (s) => { const o = JSON.parse(s); hold = T = o.T; o.H.forEach((h, i) => Object.assign(H[i], h)); puddles.splice(0, puddles.length, ...o.puddles); later.length = emitters.length = 0; fx.clear(); hitsDirty = true; };
window.grab = () => {
  const w = canvas.width, h = canvas.height, px = new Uint8Array(w * h * 4);
  place3(); uset("uniform2f", "R", w, h); uset("uniform1f", "T", T); upload(); smPass(true); gl.bindFramebuffer(gl.FRAMEBUFFER, scene.fb); gl.viewport(0, 0, w, h); gl.enable(gl.DEPTH_TEST); drawScene(true); present(); gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, px);
  let b = ""; for (let k = 0; k < px.length; k += 0x8000) b += String.fromCharCode(...px.subarray(k, k + 0x8000)); return btoa(b);
};
// after grab(): each pixel's distance in mm from the main pass (its alpha), bottom row first; 60000 for the sky. For cutting the portraits out (portraits.html)
window.depths = () => { const w = canvas.width, h = canvas.height, a = new Float32Array(w * h * 4); gl.bindFramebuffer(gl.FRAMEBUFFER, scene.fb); gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, a); gl.bindFramebuffer(gl.FRAMEBUFFER, null); return a.filter((_, k) => k % 4 === 3).map(Math.floor); };
Object.assign(window, { ramasser, essence, CAM, goal, species, FS, H, fire, kill, SFX, relever, lose, fx, pick, toPiece, toWorld, setFocus: (i) => (focus = i), clock: () => T });
