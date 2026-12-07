// The heroes in the new smooth look (poc/corps.js: their shapes and their shader), drawn in the game over the world three.js drew.
// The old three.js bodies stay as they were, unseen: they still take the shots, hold the limbs' life, set the build. Each frame their pivots'
// poses are read into the shader (a matrix a piece), and they are hidden from the picture but still cast their shadows.
import * as THREE from "three";
import { FS, species, HIT, MAXHIT, NPUD, hull, dsp, EDUR, MORT, STUN, IMP, deathT, deathR, HOME } from "../poc/corps.js";
import { programme, gpuFini } from "../src/chargement.js";

const VS = "#version 300 es\nin vec2 a; void main() { gl_Position = vec4(a, 0.0, 1.0); }";
// how each lost piece went, as the shader paints its stump: 1 cut (bleeding), 2 shattered (ice), 3 melted (acid), 4 burnt (char)
const GONE = { cut: 1, shatter: 2, freeze: 2, melt: 3, burn: 4, hush: 7 }; // hush: hidden for the HUD doll's torso picture, no stump
// a wound as the POC draws it: the shooter's own weapon makes its own (the harpoon freezes and sticks, the shards go through: an open hole, nothing stuck (user 03/12), the fennec's boomerang slits,
// the owl's blades slit twice, the varan burns, the frog's acid digs, the stone dents, the quills stick); anything else, by its kind
const OWN = { Morse: ["freeze", [HIT.FROST, HIT.SPEAR]], Manchot: ["pierce", [HIT.HOLE]], Fennec: ["cut", [HIT.SLIT]], Varan: ["melt", [HIT.BURN]], Bouquetin: ["blunt", [HIT.DENT]], Chouette: ["cut", [HIT.SLIT, HIT.SLIT]], Grenouille: ["melt", [HIT.PIT]], Lapin: ["pierce", [HIT.QUILL]] };
const BYKIND = { pierce: [HIT.HOLE], cut: [HIT.SLIT], melt: [HIT.BURN], freeze: [HIT.FROST], blunt: [HIT.DENT] };
// what sticks out of each kind of hit, round its point (as the POC bounds them)
// a dying hero's balls in its body's units, as poc/joueurs.js heroBalls (06/12: one big ball round its whole fall made the dying's box 40–50 % of the screen, ≈ 6 ms on the laptop): the standing body's ball moved as each part of the death moves it (corps.js dpart), the laid pieces, the remains, the eyes, the stone
const sqr = (x) => x * x, cl01 = (x) => Math.max(0, Math.min(1, x)), sm = (a, b, x) => { const k = cl01((x - a) / (b - a)); return k * k * (3 - 2 * k); };
const vadd = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]], vsub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const rxV = (q, a) => { const c = Math.cos(a), s = Math.sin(a); return [q[0], c * q[1] - s * q[2], s * q[1] + c * q[2]]; };
const rollV = (q, a) => { const c = Math.cos(a), s = Math.sin(a); return [c * q[0] - s * q[1], s * q[0] + c * q[1], q[2]]; };
const unfall = (c, t, dir, z, delay, dur) => vadd(rxV(vsub(c, [0, 0, z]), -dir * 1.5 * sqr(cl01((t - delay) / dur))), [0, 0, z]);
const tossV = (P0, P1, hh, t) => { // the shader's toss: thrown hh over P0, landing on P1, bouncing twice
  t = Math.max(t, 0);
  const vy = Math.sqrt(19.6 * hh), t1 = (vy + Math.sqrt(vy * vy + 19.6 * Math.max(P0[1] - P1[1], 0))) / 9.8;
  let y, s;
  if (t < t1) { y = P0[1] + vy * t - 4.9 * t * t; s = (0.8 * t) / t1; }
  else if (t < t1 + 0.35) { const k = (t - t1) / 0.35; y = P1[1] + 0.6 * k * (1 - k); s = 0.8 + 0.15 * k; }
  else if (t < t1 + 0.52) { const k = (t - t1 - 0.35) / 0.17; y = P1[1] + 0.14 * k * (1 - k); s = 0.95 + 0.05 * k; }
  else { y = P1[1]; s = 1; }
  return [P0[0] + (P1[0] - P0[0]) * s, y, P0[2] + (P1[2] - P0[2]) * s];
};
const popEyesV = (i, dk, t) => { const sp = species[i], e = sp.eye, r = Math.max(e[3] * 1.6, 0.05), [TALL] = sp.consts.G, G2 = sp.consts.G2; return [1, -1].map((sg, k) => { const hz = (((i * 2 + k) * 0.618034 + 0.3) % 1) - 0.5;
  return dk === 9 ? tossV([sg * e[0] * 1.54, e[1] * 0.1 + r, e[2] * 1.54], [sg * (G2[0] * 1.15 + TALL * (0.3 + 0.15 * hz)), r, e[2] + TALL * 0.5 * hz], TALL * 0.35, t - 0.12)
    : tossV([sg * e[0], e[1], e[2]], [sg * TALL * (0.6 + 0.5 * hz), r, e[2] + TALL * (0.2 + 0.9 * hz)], TALL * 0.9, t); }); };
const deadBalls = (i, dk, t, lost, bt) => {
  const sp = species[i], { G, G2, BS, BL, AR, ST } = sp.consts, [TALL, ZB, ZF, YC] = G, c = BS.c, r = BS.r + 0.3, out = []; // + 0.3: the shader's own margin round the bound
  let n = dk === 5 ? 2 : dk === 6 ? 3 : dk === 11 ? 0 : 1;
  if ((dk === 4 && t > 1.8) || (dk === 8 && t > 2.2) || (dk === 12 && t > 2.7) || (dk === 13 && t > 0.4)) n = 0;
  for (let j = 0; j < n; j++) {
    if (dk === 1) out.push([unfall(c, t, -1, ZF, 0.1, 0.7), r]);
    else if (dk === 2) out.push([unfall(c, t, 1, -ZB, 0.05, 0.35), r]);
    else if (dk === 3 || dk === 10) out.push([unfall(c, t, 1, -ZB, dk === 3 ? 0.2 : 0.35, 0.7), r]);
    else if (dk === 5 && j === 0) out.push([unfall(c, t, -1, ZF, 0.9, 0.6), r]);
    else if (dk === 5) { const P = [0, YC, -ZB]; out.push([vsub(vadd(rxV(vsub(c, P), -1.5 * sm(0.05, 0.5, t)), P), [0, YC * sqr(cl01((t - 0.3) / 0.35)), 0]), r]); }
    else if (dk === 6 && j === 1) out.push([unfall(c, t, 1, -ZB, 0.15, 0.6), r]);
    else if (dk === 6) { const sg = j === 0 ? 1 : -1, P = [sg * G2[0], 0, 0]; out.push([vadd(rollV(vsub(c, P), -sg * 1.55 * sqr(cl01((t - 0.05) / 0.55))), P), r]); }
    else if (dk === 8 || dk === 9) { const kk = dk === 8 ? 1 - 0.88 * sm(0, 2, t) : 1 - 0.9 * cl01(t / 0.12), w = 1 + (1 - kk) * (dk === 8 ? 0.9 : 0.6); out.push([[c[0] * w, c[1] * kk, c[2] * w], r * w + 0.03]); }
    else out.push([c, r]);
  }
  if ([1, 2, 3, 4, 5].some((pc) => ((lost >> (3 * (pc - 1))) & 7) === 1)) out.push([BL.c, BL.r + 0.3]); // the laid pieces
  if (dk === 8) out.push([[0, 0, 0], 0.72]);
  if (dk === 11 && bt) bt.forEach((b, pc) => { if (!pc || !((lost >> (3 * (pc - 1))) & 7)) out.push([tossV(vadd(ST[pc], [0, sp.rig.hip, 0]), b, b[3], t), AR[pc] + 0.3]); });
  if (dk === 12 && t > 2) out.push([[0, 0.15, 0.1], 0.45]); // the eyes on the ash
  if (dk === 13) { const e = sp.eye; out.push([tossV([0, e[1], e[2]], [0, e[3], e[2] + 0.12], 0, t - 0.9), e[0] * 1.7 + e[3] + 0.3]); } // the vanished one's eyes, rolled apart (their widest, e[0] × 0.7 more)
  if ((dk === 9 && t > 0.12) || (dk === 11 && t > 0)) popEyesV(i, dk, t).forEach((c) => out.push([c, Math.max(sp.eye[3] * 1.6, 0.05) + 0.3]));
  if (dk === 9) { const y0 = TALL + 0.2, H0 = TALL + 1.7, y = (t < 0 ? H0 - (H0 - y0) * sqr(cl01(t / STUN + 1)) : y0 + (TALL * 0.1 - TALL) * cl01(t / 0.12)) + sqr(Math.max(t - 1.2, 0)) * 9; out.push([[0, y, (ZF - ZB) * 0.5], Math.hypot(G2[0] * 1.15, 0.2, (ZB + ZF) * 0.65) + 0.4]); } // the stone
  return out;
};
export const smooth01 = (x) => { const k = Math.max(0, Math.min(1, x)); return k * k * (3 - 2 * k); };
const REACH = [0.12, 0.33, 0, 0, 0, 0.12, 0.14, 0.88, 1.17, 0, 0.14, 0, 0, 0];
// the stun before each fall, as written (poc/joueurs.js FALL): a random share of it, then the death plays
const LAG = { 1: [0.5, 0.9], 2: [0.4, 0.7], 3: [0.8, 1.2], 5: [0.2, 0.4], 6: [0.3, 0.5], 9: [0.8, 0.8], 10: [0.6, 1.0] }; // 9: the stone on its way down
// a death's stun as played (D.lag) and when it lies still and starts to burn (D.still), drawn once: the game reads it too, for the essence
export const deathClock = (D) => { if (D.still !== undefined) return; const dk = D.mort, l = LAG[dk], S = dsp(dk); D.lag = l ? Math.max(STUN, (l[0] + (l[1] - l[0]) * Math.random()) / S) : 0; D.still = MORT - EDUR; }; // all burn at the same time whatever their stun and fall (the longest fits): the essence comes at MORT, with its owner back
// where each death's remains top out, in share of the height: the burning starts there and eats down to the ground
// shortcut: a fixed share per death, not the POC's box round its balls (burnBox); good enough while the fire hides the edge
const TOP = { 1: 0.35, 2: 0.35, 3: 0.35, 4: 0.7, 5: 0.35, 6: 0.35, 7: 0.7, 8: 0.15, 9: 0.1, 10: 0.35, 11: 0.3, 12: 0.3, 13: 0.2 };
// the deaths that bleed (not the frozen, burnt, melted, electrocuted, vanished: user 03/12), and where the trunk lies once down: in front, behind, where it stood
const BLOOD = { 1: 1, 2: -1, 3: -1, 5: -1, 6: -1, 9: 0, 10: -1, 11: 0 };
const POOL = new URLSearchParams(location.search).get("sang") === "0" ? 0 : 0.8; // the pool's radius, in body heights: three times the body, exaggerated on purpose (user 03/12); ?sang=0 without
// unseen but still in the sun's view: the shadow pass reads only the depth
const GHOST = new THREE.MeshBasicMaterial({ colorWrite: false, depthWrite: false });

export const heros = (renderer, after = Promise.resolve()) => { // after: another copy being built first (its programs then come from the GPU's cache)
  const gl = renderer.getContext();
  const src = (dead, sp) => FS.replace("#version 300 es\n", `#version 300 es\n#define GAME 1\n#define DEAD ${dead}\n#define SP ${sp}\n`) + "\n" +
    THREE.ShaderChunk.tonemapping_pars_fragment + "\n" + THREE.ShaderChunk.colorspace_pars_fragment +
    "\nvec3 tone(vec3 c) { return sRGBTransferOETF(vec4(AgXToneMapping(c), 1.0)).rgb; }\n"; // the world's own film curve
  const out = { ready: false };
  const vao = gl.createVertexArray(), buf = gl.createBuffer();
  gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  gl.bindVertexArray(null); renderer.resetState();
  // the textures the shader samples: the hits; the sun's view and the grid not in use yet: each its own unit, else they clash
  const tex = (target, make) => { const t = gl.createTexture(); gl.bindTexture(target, t); make(); [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER].forEach((p) => gl.texParameteri(target, p, gl.NEAREST)); return t; };
  const hitData = new Float32Array(MAXHIT * 3 * 8 * 4); // the hits, a row a hero
  const hitT = tex(gl.TEXTURE_2D, () => gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, MAXHIT * 3, 8, 0, gl.RGBA, gl.FLOAT, hitData));
  const smT = tex(gl.TEXTURE_2D, () => gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, 1, 1, 0, gl.RGBA, gl.FLOAT, new Float32Array(4)));
  const sdfT = tex(gl.TEXTURE_3D, () => gl.texImage3D(gl.TEXTURE_3D, 0, gl.R32F, 1, 1, 1, 0, gl.RED, gl.FLOAT, new Float32Array(1)));
  renderer.resetState();
  // two programs a species from one text: the living without any death code (it cost them even unused), the dying drawn after them; one species each (user 06/12:
  // the eight in one took minutes and 6 GB to build on a Linux AMD laptop, Chrome killed it; one each, its code built once: seconds, and 11–17 % faster to draw, 01/12)
  const progs = [], locs = Array.from({ length: 16 }, () => ({})); let prog = null, cur = 0; // progs[dead * 8 + species]
  const u = (fn, name, ...a) => { const loc = locs[cur]; if (!(name in loc)) loc[name] = gl.getUniformLocation(progs[cur], name); if (loc[name]) gl[fn](loc[name], ...a); };
  const LOOK = new THREE.Matrix4(), kdA = new Float32Array(24), fA = new Float32Array(48 * 12), hmA = new Float32Array(8 * 12), hbA = new Float32Array(32 * 4), lostA = new Int32Array(8), uaA = new Float32Array(8), flyA = new Int32Array(8), hNA = new Int32Array(8), hRA = new Int32Array(48), hsA = new Float32Array(48 * 4), dieA = new Float32Array(32), btA = new Float32Array(48 * 4);
  const fhA = new Float32Array(32), fwA = new Float32Array(32), scA = new Float32Array(8); // per hero: its essence's fire (middle and seed; width, height, strength, beam's height), and its beam's top for the scissor
  const ecA = new Float32Array(species.flatMap((sp) => [...[1, 3, 5].map((k) => parseInt(HOME[sp.key].slice(k, k + 2), 16) / 255), 0])); // each hero's region colour: the glow of its burning
  const pudA = new Float32Array(NPUD * 4), pqA = new Float32Array(NPUD * 4); let np = 0; // the blood pools drawn (vignette's floor gives out.ground): x y z, radius; seed, slope x z
  const grow = (t, k) => (t > 0 ? 1 - Math.exp(-k * t) : 0);
  const put = (B, r) => { if (np >= NPUD || r < 0.01) return; pudA.set([B[0], B[1], B[2], r], np * 4); pqA.set([B[4], B[5], B[6], 0], np * 4); np++; }; // shortcut: 12 stains at most (two a death), the rest unseen till one goes
  // a bleeding death's blood: drops under it while it stands stunned, then, from its fall's first contact, a pool spreading from under its trunk; gone as it burns
  const pool = (b, D, sp, i) => {
    const dk = D.mort, burn = 1 - smooth01((D.t - D.still) / EDUR);
    if (!D.pool) {
      const at = (x, z) => out.ground?.(x, z) ?? b.g.position.y;
      const blob = (x, z, r) => { const e = Math.max(0.3, r * 0.6); return [x, at(x, z) + 0.004, z, r, Math.random() * 10, (at(x + e, z) - at(x - e, z)) / (2 * e), (at(x, z + e) - at(x, z - e)) / (2 * e)]; };
      const R = POOL * sp.consts.G[0] * sp.s; v.set(0, 0, BLOOD[dk] * sp.consts.BS.c[1]).applyMatrix4(G);
      D.pool = { t1: dk === 11 ? 0.3 / dsp(11) : D.lag + deathR(dk, IMP[dk] ?? 0.1), body: blob(v.x, v.z, R), feet: null };
      const B = D.pool.body, fx = b.g.position.x, fz = b.g.position.z; // the drops under its feet lie on the big pool's plane, so the two merge flat
      if (D.lag > 0 && BLOOD[dk]) D.pool.feet = [fx, B[1] + B[5] * (fx - B[0]) + B[6] * (fz - B[2]), fz, R * 0.3, B[4] + 3.7, B[5], B[6]];
    }
    const P = D.pool;
    if (P.feet) put(P.feet, P.feet[3] * smooth01(D.t / D.lag) * burn);
    put(P.body, P.body[3] * grow(D.t - P.t1, dk === 9 ? 5 : dk === 11 ? 3 : 1.3) * burn); // the crushed and the blown up splash at once
  };
  // fallen, it lies limp (user 03/12: « on dirait que leur corps est en lévitation »): the torso falls stiff on its back or face (corps.js dpart), then each leg, arm and the head
  // turns at its joint till it reaches the ground, instead of staying up in the air as it stood. [delay, duration, 1 on its back / -1 on its face] as corps.js dpart
  const FALL = { 1: [0.1, 0.7, -1], 2: [0.05, 0.35, 1], 3: [0.2, 0.7, 1], 10: [0.35, 0.7, 1] };
  const flop = (g, dir) => { // half the limb's thickness only: a fat leg's sole is a block reaching past its middle (seen on the walrus)
    const up = (z) => (dir > 0 ? g.ZB + z : g.ZF - z), turn = (h, len, cap) => Math.asin(Math.min(cap, Math.max(0, h / len))); // a point's height once fallen, by its depth z; the turn bringing a reach len down by h
    return [0, -dir * turn(up(g.HP[2] + (dir > 0 ? g.HZ[0] : g.HZ[1])), g.HZ[2], 0.6), dir * turn(up(g.A0[2]) - g.AW * 0.5, g.AL, 0.95), dir * turn(up(g.A1[2]) - g.AW * 0.5, g.AL, 0.95), dir * turn(up(g.L0[2]) - g.LR * 0.5, g.hip, 0.95), dir * turn(up(g.L1[2]) - g.LR * 0.5, g.hip, 0.95)];
  };
  const J = new THREE.Matrix4(), JR = new THREE.Matrix4();
  const seenHits = []; // per hero: the hits list and its length last uploaded
  const G = new THREE.Matrix4(), Gi = new THREE.Matrix4(), M = new THREE.Matrix4(), MIRROR = new THREE.Matrix4().makeScale(-1, 1, 1), v = new THREE.Vector3(), u0 = new THREE.Vector3();
  // a matrix's top three rows, as the shader's mat3x4 reads them (its columns: the rows [M | t])
  const rows = (m, a, at) => { const e = m.elements; for (let r = 0; r < 3; r++) a.set([e[r], e[r + 4], e[r + 8], e[r + 12]], at + r * 4); };
  // the body's pieces, wherever they are under it now: tagged with their number by especes.js's build
  const piecesOf = (g) => { const P = []; g.traverse((o) => { if (o.pc !== undefined && P[o.pc] === undefined) P[o.pc] = o; }); return P; };
  const shown = (o, g) => { for (; o && o !== g; o = o.parent) if (!o.visible) return false; return !!o; };

  // a wound on body b (struck on part, at a point of the world, along dir, by a shooter or none): kept in its piece's frame, as the POC keeps them
  const hit = (b, part, kind, by, point, dir, T, ks0) => { // ks0: the marks themselves (a death's own, vignette's deathMarks)
    let p = part; while (p && p.pc === undefined) p = p.parent; // the tail: on the torso
    const own = OWN[by?.card?.name], ks = ks0 ?? (own?.[0] === kind ? own[1] : BYKIND[kind]);
    if (!p || !ks) return;
    p.updateWorldMatrix(true, false); M.copy(p.matrixWorld).invert();
    const P = point.clone().applyMatrix4(M), D = dir.clone().transformDirection(M);
    if (p.pc === 4) { P.x = -P.x; D.x = -D.x; }
    const U = new THREE.Vector3().crossVectors(D, Math.abs(D.y) < 0.9 ? new THREE.Vector3(0, 1, 0) : new THREE.Vector3(1, 0, 0)).normalize().applyAxisAngle(D, Math.random() * Math.PI), W = new THREE.Vector3().crossVectors(D, U);
    const two = ks.length === 2 && ks[0] === ks[1]; // the owl's two blades, side by side
    ks.forEach((k, j) => (b.hits ??= []).push({ pc: p.pc, kind: k, P: two ? P.clone().addScaledVector(W, j ? 0.03 : -0.03) : P, D, U, sz: k === HIT.SLIT && !two ? 1.3 : k === HIT.GAPE ? species.find((sp) => sp.name === b.card.name).rig.torsoW * 0.4 : 1, t0: T }));
    if (b.hits.length > MAXHIT) b.hits.splice(0, b.hits.length - MAXHIT);
  };
  // the hits of the heroes drawn, into their rows (only when they changed): sorted by piece, each keeping its rank; per piece, a ball round what sticks out
  const upHits = (i, hits) => {
    const was = seenHits[i]; if (was && was[0] === hits && was[1] === hits.length) return false;
    seenHits[i] = [hits, hits.length];
    hitData.fill(0, i * MAXHIT * 12, (i + 1) * MAXHIT * 12);
    let k = 0;
    for (let pc = 0; pc < 6; pc++) {
      const k0 = k, sticks = [];
      hits.forEach((t, j) => {
        if (t.pc !== pc) return;
        hitData.set([t.P.x, t.P.y, t.P.z, t.pc + 8 * t.kind + 128 * j, t.D.x, t.D.y, t.D.z, t.t0, t.U.x, t.U.y, t.U.z, t.sz], (i * MAXHIT * 3 + k++ * 3) * 4);
        const r = t.kind === HIT.PIT ? 0.06 * t.sz + 0.06 : REACH[t.kind]; if (r) sticks.push([t.P.toArray(), r]);
      });
      hRA[i * 6 + pc] = k0 | (k << 8);
      const ball = sticks.length ? hull(sticks) : { c: [0, 0, 0], r: -1e3 };
      hsA.set([...ball.c, ball.r], (i * 6 + pc) * 4);
    }
    hNA[i] = hits.length;
    return true;
  };

  let hitsDirty = false;
  const draw = (bodies, camera, scene, sunDir, T, fpv, souls = [], into = null) => { // into: { box } only the screen box of what would be drawn, or { rt, R, at } drawn into rt, as the R-sized screen seen from its corner at (the paws baked, vignette.js)
    if (!prog) return;
    np = 0; lostA.fill(0); hbA.fill(0); flyA.fill(0); dieA.fill(0); fhA.fill(0); fwA.fill(0); scA.fill(0); let live = 0, dying = 0, fires = 0, hitsNew = false;
    // the essences (vignette.js keeps them, after their owner came back too), as the POC's essence(): growing as the body burns away (age 0 → EDUR), floating and bobbing, shooting up thinning out once picked up
    // shortcut: over the feet where it lay, not over its trunk (the POC's burnBox); one a species at once (its fire slot)
    for (const so of souls) {
      const i = species.findIndex((sp) => sp.name === so.b.card.name), k = smooth01(so.age / EDUR), L = smooth01((so.age - EDUR) / 0.35), g = so.got < 0 ? 0 : so.got / 0.6;
      if (i < 0 || g >= 1) continue;
      const hh = 1.0 * k, y = so.y + 0.75 - 0.5 + 0.06 * Math.sin(T * 2.2 + i) * L + hh * 0.5 + 2.5 * g * g;
      fhA.set([so.x, y, so.z, i * 0.37], i * 4);
      fwA.set([0.85 * Math.sqrt(k) * (1 - 0.6 * g), hh * (1 + g), g ? 1 - g : L < 1 ? Math.min(1, k * 4) : 0.9 + 0.1 * Math.sin(T * 5 + i), 80 * k * k], i * 4);
      scA[i] = y + hh * (1 + g) * 0.15 + 80 * k * k; fires |= 1 << i;
    }
    for (const b of bodies) {
      const i = species.findIndex((sp) => sp.name === b.card.name), sp = species[i], s = sp.s;
      b.g.updateWorldMatrix(true, false); G.copy(b.g.matrixWorld); Gi.copy(G).invert();
      const P = piecesOf(b.g);
      if (!P[0] || !shown(P[0], b.g)) continue; // shattered whole: its shards are three.js's
      const D = b.dead, dk = D?.mort ?? 0, G0 = sp.consts.G[0];
      if (dk) { // dying: the shader plays its death from the pose it fell in (vignette's mourn leaves it be), then it burns away
        deathClock(D);
        if (dk === 11 && !D.bt) { const g = sp.rig; D.bt = [0, 1, 2, 3, 4, 5].map((pc) => (pc ? [(Math.random() - 0.5) * (sp.room / s) * 0.9, g.O[pc][1], (Math.random() < 0.5 ? -1 : 1) * (0.5 + 0.8 * Math.random()), 1.4 + Math.random()] : [(Math.random() - 0.5) * 0.3, g.ZB * 0.8, -(0.3 + 0.3 * Math.random()), 0.5])); } // where the blast throws each piece (as the POC)
        const ce = D.t - D.still;
        dieA.set([dk, deathT(dk, D.t - D.lag), ce >= 0 ? ce : -1, G0 * TOP[dk]], i * 4);
        if (D.bt) D.bt.forEach((t, pc) => btA.set(t, (i * 6 + pc) * 4));
        if (D.by?.g) { v.copy(D.by.g.position).applyMatrix4(Gi); kdA.set([v.x, v.y, v.z], i * 3); } else kdA.fill(0, i * 3, i * 3 + 3); // its killer, in its frame: the eyes left behind follow it
        dying |= 1 << i;
        if (BLOOD[dk] !== undefined) pool(b, D, sp, i);
      } else live |= 1 << i;
      rows(M.copy(Gi).premultiply(new THREE.Matrix4().makeScale(s, s, s)), hmA, i * 12); // the world into the hero's frame, in metres
      for (let pc = 0; pc < 6; pc++) {
        const p = P[pc];
        if (!p || !shown(p, b.g)) { if (pc) lostA[i] |= (GONE[p?.userData.gone] ?? 1) << (3 * (pc - 1)); continue; }
        M.multiplyMatrices(Gi, p.matrixWorld).invert(); // the body's frame (its units) into the piece's
        const F0 = dk && FALL[dk]; // limp once the torso is down: the piece turned at its joint, in the body's frame
        if (F0 && pc) { const k = smooth01((deathT(dk, D.t - D.lag) - F0[0] - F0[1] * 0.6) / (F0[1] * 0.8)), a = (D.flop ??= flop(sp.rig, F0[2]))[pc] * k; if (a) { J.multiplyMatrices(Gi, p.matrixWorld); v.setFromMatrixPosition(J); M.multiply(JR.makeTranslation(v.x, v.y, v.z).multiply(J.makeRotationX(-a)).multiply(LOOK.makeTranslation(-v.x, -v.y, -v.z))); } }
        if (pc === 4) M.premultiply(MIRROR); // the right leg is the left one mirrored
        if (pc === 1 && dk && D.lag > 0) M.premultiply(LOOK.makeRotationX((dk === 9 ? 0.7 : -0.55 * (1 - smooth01((D.t - D.lag + 0.5) / 0.3))) * smooth01(D.t / 0.3))); // stunned, it looks down at its belly (user 03/12: the underreaction), then looks up as the penny drops (SUR in corps.js), its « o » to the front
        rows(M, fA, (i * 6 + pc) * 12);
      }
      const wb = []; // its balls in the world (+ the shader's margin): the body, its flung pieces; four at most, the rest hulled into the last
      if (!dk) { const B = sp.consts.BS; v.fromArray(B.c).applyMatrix4(G); wb.push([v.x, v.y, v.z, (B.r + 0.3) * s * Math.max(1, b.g.scale.y / b.g.scale.x) * (b.g0 && b.vuSort === "gonfle" ? b.g.scale.x / b.g0.x : 1)]); } // standing, one ball round all of it (its cut pieces have their own)
      else if (D.t - D.still <= EDUR) for (const [c, r] of deadBalls(i, dk, deathT(dk, D.t - D.lag), lostA[i], D.bt)) { v.fromArray(c).applyMatrix4(G); wb.push([v.x, v.y, v.z, r * s]); } // burnt away: no body left to trace
      let nf = 0; // its cut pieces flying and lying, where three.js throws them: three at most, the rest unseen
      for (const p of b.flown ?? []) {
        if (!p.parent || p.pc === undefined || nf >= 3) continue;
        p.updateWorldMatrix(true, false); flyA[i] |= 1 << p.pc; nf++;
        M.multiplyMatrices(Gi, p.matrixWorld).invert(); if (p.pc === 4) M.premultiply(MIRROR);
        rows(M, fA, (i * 6 + p.pc) * 12);
        v.setFromMatrixPosition(p.matrixWorld); wb.push([v.x, v.y, v.z, (sp.consts.AR[p.pc] + 0.3) * s]);
      }
      if (wb.length > 4) { const m = hull(wb.splice(3).map((q) => [q, q[3]])); wb.push([...m.c, m.r]); }
      wb.forEach((q, k) => hbA.set(q, i * 16 + k * 4));
      if (b.hits?.length || seenHits[i]?.[1]) hitsNew = upHits(i, b.hits ?? []) || hitsNew;
      uaA[i] = T;
    }
    if (fpv) { // the first person: the player's paws alone (or, on the doll's renderer, one piece of a body at a time) (vignette's held copies, fpv.k times a body unit in the eye), each drawn at the body's own size
      // as many times farther along the same rays (k× as big, k× as far: the same picture), so the shader's units stay the hero's
      const b = fpv.b, i = species.findIndex((sp) => sp.name === b.card.name), s = species[i].s, c = b.g.scale.x / fpv.k;
      b.g.updateWorldMatrix(true, false); G.copy(b.g.matrixWorld); Gi.copy(G).invert();
      rows(M.copy(Gi).premultiply(new THREE.Matrix4().makeScale(s, s, s)), hmA, i * 12);
      camera.updateWorldMatrix(true, false); v.setFromMatrixPosition(camera.matrixWorld);
      const out = new THREE.Matrix4().makeTranslation(v.x, v.y, v.z).multiply(new THREE.Matrix4().makeScale(c, c, c)).multiply(new THREE.Matrix4().makeTranslation(-v.x, -v.y, -v.z));
      let slot = 0; // two balls a paw (slots 0–3)
      const ty = Math.tan((camera.fov * Math.PI) / 360) / camera.zoom, tx = ty * camera.aspect, nx = 1 / Math.hypot(1, tx), ny = 1 / Math.hypot(1, ty); // the frame's side planes
      for (const { o, pc, mirror, stump } of fpv.paws) {
        o.updateWorldMatrix(true, false); const W = o.matrixWorld.clone().premultiply(out);
        M.multiplyMatrices(Gi, W).invert(); if (mirror) M.premultiply(MIRROR); // the other arm, mirrored into this one's place
        rows(M, fA, (i * 6 + pc) * 12); flyA[i] |= (1 << pc) | (stump ? 1 << (8 + pc) : 0); // 8 + pc: a lost arm, its stump (corps.js moignon)
        const pb = species[i].consts.PB[pc]; // a ball round the arm's parts in sight only: the one round the whole arm held the eye, every pixel of the screen traced it (06/12, 12–15 ms on the laptop)
        if (pb) {
          const seen = [], k = W.getMaxScaleOnAxis(); // the arm's true scale, eye-scaling (out) included
          for (const [c, r0] of pb) {
            v.fromArray(c); if (mirror) v.x = -v.x; v.applyMatrix4(W); const r = r0 * k; u0.copy(v).applyMatrix4(camera.matrixWorldInverse);
            if (u0.z - r > -camera.near || (Math.abs(u0.x) + u0.z * tx) * nx > r || (Math.abs(u0.y) + u0.z * ty) * ny > r) continue; // behind the eye, or outside the frame
            seen.push([v.x, v.y, v.z, r, u0.z]);
          }
          seen.sort((a, b) => b[4] - a[4]); // nearest the eye first: the forearm, then the hand and its weapon
          const hullAt = (bs, sl) => { if (!bs.length) return; const lo = [0, 1, 2].map((j) => Math.min(...bs.map((q) => q[j] - q[3]))), hi = [0, 1, 2].map((j) => Math.max(...bs.map((q) => q[j] + q[3]))), m = lo.map((x, j) => (x + hi[j]) / 2);
            hbA.set([...m, Math.max(...bs.map((q) => Math.hypot(q[0] - m[0], q[1] - m[1], q[2] - m[2]) + q[3])) + 0.02], i * 16 + sl * 4); };
          const half = Math.ceil(seen.length / 2); hullAt(seen.slice(0, half), slot); hullAt(seen.slice(half), slot + 1); // two balls an arm: a long thin arm in one ball left most of it empty, every ray in it marched
          slot += 2;
        }
        else { v.setFromMatrixPosition(W); hbA.set([v.x, v.y, v.z, (species[i].consts.AR[pc] + 0.3) * s], i * 16 + slot++ * 4); } // any other piece alone (the HUD's doll), as a flung one
      }
      if (flyA[i]) { flyA[i] |= 64; live |= 1 << i; uaA[i] = T; if (b.hits?.length || seenHits[i]?.[1]) hitsNew = upHits(i, b.hits ?? []) || hitsNew; }
    }
    hitsDirty ||= hitsNew; // kept till a pass uploads them (a box-only call, an empty frame, would lose them)
    if (!(live | dying | fires)) return;
    const w = gl.drawingBufferWidth, h = gl.drawingBufferHeight, e = camera.matrixWorld.elements, view = camera.matrixWorldInverse;
    // the screen's box round some heroes (a pass's: the living, the dying): their balls, their essences' flames and beams; a ball round the eye: all of it; null: off the screen
    const t = Math.tan((camera.fov * Math.PI) / 360) / camera.zoom;
    const box = (mask, fmask, n) => {
      let x0 = 1, y0 = 1, x1 = 0, y1 = 0;
      const add = (p, r) => { // p in the eye's frame, before it
        if (-p.z <= r * 1.01) return true;
        const ry = r / (Math.sqrt(p.z * p.z - r * r) * t), rx = ry / camera.aspect; p.applyMatrix4(camera.projectionMatrix); // the ball's outline, a little wider than r / distance
        x0 = Math.min(x0, (p.x - rx) * 0.5 + 0.5); x1 = Math.max(x1, (p.x + rx) * 0.5 + 0.5); y0 = Math.min(y0, (p.y - ry) * 0.5 + 0.5); y1 = Math.max(y1, (p.y + ry) * 0.5 + 0.5);
      };
      for (let k = 0; k < 32; k++) { // four balls a hero: the body, its flung pieces
        const r = hbA[k * 4 + 3]; if (!((mask >> (k >> 2)) & 1) || r <= 0) continue;
        v.fromArray(hbA, k * 4).applyMatrix4(view);
        if (v.z <= r && add(v, r)) return [0, 0, w, h];
      }
      for (let i = 0; i < 8; i++) { // the flame and its beam, a thin segment up to the sky (a ball round it took the whole screen)
        if (!((fmask >> i) & 1) || fwA[i * 4 + 2] <= 0) continue;
        v.fromArray(fhA, i * 4).applyMatrix4(view); u0.set(fhA[i * 4], scA[i], fhA[i * 4 + 2]).applyMatrix4(view);
        const near = -0.1; if (v.z > near && u0.z > near) continue; // all behind the eye
        if (v.z > near) v.lerp(u0, (v.z - near) / (v.z - u0.z)); else if (u0.z > near) u0.lerpVectors(v, u0, (v.z - near) / (v.z - u0.z)); // cut at the eye
        if (add(v, 1.2) || add(u0, 0.15 + 0.008 * -u0.z)) return [0, 0, w, h]; // the beam: 4 × 0.0018 of its distance wide, at least 0.12 m (corps.js fires())
      }
      for (let j = 0; j < n; j++) { const r = pudA[j * 4 + 3] * 1.5 + 0.05; v.fromArray(pudA, j * 4).applyMatrix4(view); if (v.z <= r && add(v, r)) return [0, 0, w, h]; } // the blood pools, with their splashes
      x0 = Math.max(0, Math.floor(x0 * w)); y0 = Math.max(0, Math.floor(y0 * h)); x1 = Math.min(w, Math.ceil(x1 * w)); y1 = Math.min(h, Math.ceil(y1 * h));
      return x1 > x0 && y1 > y0 ? [x0, y0, x1 - x0, y1 - y0] : null;
    };
    // a pass a species: the living, then the dying over them (the depth test sorts them out); the dying draw their essence's fire, their owner dead or back, the first one the blood pools
    const passes = []; let pools = np;
    for (const k of [0, 1]) for (let sp = 0; sp < 8; sp++) {
      const m = (k ? dying : live) & (1 << sp), f = k ? fires & (1 << sp) : 0, n = k ? pools : 0;
      if (!m && !f && !n) continue;
      const bx = box(m, f, n); if (!bx) continue; // off the screen
      if (n) pools = 0;
      passes.push([k, sp, bx, n]);
    }
    if (!into) Object.assign(out, { passes, hb: hbA, cam: camera }); // ?debug readings: each pass's box, the balls
    if (!passes.length) return;
    if (into?.box) return passes[0][2];
    gl.bindVertexArray(vao);
    if (into) { renderer.setRenderTarget(into.rt); gl.viewport(0, 0, into.rt.width, into.rt.height); } else { gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, w, h); }
    gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LESS); gl.depthMask(true); gl.colorMask(true, true, true, true);
    gl.disable(gl.BLEND); gl.disable(gl.CULL_FACE); gl.disable(gl.STENCIL_TEST); gl.enable(gl.SCISSOR_TEST);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, hitT);
    gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, smT);
    gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_3D, sdfT);
    for (const [k, sp, bx, n] of passes) {
      cur = k * 8 + sp; gl.useProgram(progs[cur]); if (into) gl.disable(gl.SCISSOR_TEST); else gl.scissor(...bx);
      if (k) { gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); } // the essences' fires over the world (the bodies are opaque)
      u("uniform1i", "HT", 0); u("uniform1i", "SM", 1); u("uniform1i", "SDF", 2);
      u("uniform2f", "R", ...(into ? into.R : [w, h])); u("uniform2f", "OFF", ...(into ? into.at : [0, 0])); u("uniform3f", "eye", e[12], e[13], e[14]);
      u("uniformMatrix3fv", "cam", false, [e[0], e[1], e[2], e[4], e[5], e[6], e[8], e[9], e[10]]);
      u("uniform1f", "fov", Math.tan((camera.fov * Math.PI) / 360) / camera.zoom);
      u("uniform1f", "CN", camera.near); u("uniform1f", "CF", camera.far);
      u("uniform3f", "FOGC", scene.fog.color.r, scene.fog.color.g, scene.fog.color.b); u("uniform2f", "FOGR", scene.fog.near, scene.fog.far);
      u("uniform3f", "SUN", sunDir.x, sunDir.y, sunDir.z); u("uniform1f", "toneMappingExposure", renderer.toneMappingExposure);
      u("uniform1f", "T", T); u("uniform1f", "K", 1); u("uniform1f", "SK", out.stumpK ?? 1); u("uniform1i", "LIVE", live); u("uniform4fv", "die", dieA); u("uniform4fv", "BT", btA); u("uniform3fv", "KD", kdA); u("uniform4fv", "EC", ecA); u("uniform4fv", "FH", fhA); u("uniform4fv", "FW", fwA);
      u("uniformMatrix3x4fv", "F", false, fA); u("uniformMatrix3x4fv", "HM", false, hmA);
      u("uniform4fv", "HB", hbA); u("uniform1iv", "lost", lostA); u("uniform1fv", "ua", uaA); u("uniform1iv", "fly", flyA); u("uniform1f", "FPW", fpv?.wk ?? 1);
      u("uniform4fv", "pud", pudA); u("uniform4fv", "pq", pqA); u("uniform1i", "npud", n); u("uniform1iv", "hN", hNA); u("uniform1iv", "hR", hRA); u("uniform4fv", "HS", hsA);
      if (hitsDirty) { hitsDirty = false; gl.activeTexture(gl.TEXTURE0); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false); gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false); gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4); gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, MAXHIT * 3, 8, gl.RGBA, gl.FLOAT, hitData); }
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    gl.bindVertexArray(null);
    renderer.resetState();
  };

  // the old bodies out of the picture: gone altogether, or, when the shadows are drawn this frame, still there for the sun but unseen
  const kept = [];
  const hide = (bodies, shadows) => {
    if (!prog) return;
    for (const b of bodies) for (const o of [b.g, ...(b.flown ?? []).filter((p) => p.parent)]) { // the body and its cut pieces
      if (!shadows || b.dead?.mort) { kept.push([o, "visible", o.visible]); o.visible = false; continue; } // dying: the old body lies still, its shadow would lie
      o.traverse((m) => { if (m.isMesh) { kept.push([m, "material", m.material]); m.material = GHOST; } });
    }
  };
  const show = () => { for (let k = kept.length - 1; k >= 0; k--) { const [o, key, val] = kept[k]; o[key] = val; } kept.length = 0; };

  // built in the background (then kept on disk); the old bodies show till then. By lots, the page breathing between them, even where the GPU builds
  // on its own threads: each blocks the GPU a few seconds on a weak one, all 16 at once held it ~55 s cold (07/12: the laptop, a tester's Chrome frozen at 10 %)
  const jobs = Array.from({ length: 16 }, (_, j) => () => programme(gl, VS, src(j >> 3, j & 7), { a: 0 }));
  const LOT = gl.getExtension("KHR_parallel_shader_compile") ? 4 : 1; // laptop cold 07/12: 16 at once 90 s load, 55 s with no frame; by 8 75 s, 21 s; by 4 90 s, 11 s; one by one 164 s, 5 s
  const all = after.catch(() => {}).then(async () => { const ps = []; for (let k = 0; k < jobs.length; k += LOT) { await new Promise((ok) => setTimeout(ok, 30)); ps.push(...(await Promise.all(jobs.slice(k, k + LOT).map((f) => f())))); } return ps; });
  out.load = all.then(async (ps) => {
    for (const p of ps) {
    gl.useProgram(p); gl.bindVertexArray(vao); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.enable(gl.SCISSOR_TEST); gl.scissor(0, 0, 1, 1);
    for (const [n, k] of [["HT", 0], ["SM", 1], ["SDF", 2]]) gl.uniform1i(gl.getUniformLocation(p, n), k);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, hitT); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, smT); gl.activeTexture(gl.TEXTURE2); gl.bindTexture(gl.TEXTURE_3D, sdfT);
    gl.drawArrays(gl.TRIANGLES, 0, 3); // one pixel, nothing on it: the GPU builds it now, not in the middle of play
    gl.disable(gl.SCISSOR_TEST); gl.bindVertexArray(null); renderer.resetState();
    }
    await gpuFini(gl);
    progs.push(...ps); prog = ps[0]; out.ready = true;
  });
  return Object.assign(out, { draw, hide, show, hit });
};
