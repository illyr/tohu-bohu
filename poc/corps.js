// The 8 playable species with no polygon: the game's pieces (maquettes/especes.js) rewritten as signed distances, on the same rig of pivots
// (torso at the hip, head, two arms, two legs, tail, weapon), so the head and each limb are a shape of their own: cut one, the stump bleeds and the piece lies in front.
// JS describes each piece as a list of primitives and writes the GLSL; the shader sphere-traces them (bestioles.js's pipeline). Plain WebGL2, no library.
// Shared by poc/joueurs.html (the POC) and the game (maquettes/heros.js): the shapes, their GLSL, the one shader (GAME 1: the heroes alone, over the world, posed by the game)
import { NEAR, FAR } from "./particules.js";
// ---- little 3D maths, for placing primitives (three.js's order: scale, then the ops one after the other)
const rot = (ax, a) => { const c = Math.cos(a), s = Math.sin(a); return ax === "x" ? [[1, 0, 0], [0, c, -s], [0, s, c]] : ax === "y" ? [[c, 0, s], [0, 1, 0], [-s, 0, c]] : [[c, -s, 0], [s, c, 0], [0, 0, 1]]; };
const mul = (A, B) => A.map((r) => [0, 1, 2].map((j) => r[0] * B[0][j] + r[1] * B[1][j] + r[2] * B[2][j]));
const app = (A, v) => A.map((r) => r[0] * v[0] + r[1] * v[1] + r[2] * v[2]);
const add = (a, b) => a.map((x, i) => x + b[i]);
const I3 = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const mv = (x, y, z) => ["t", x, y, z], RX = (a) => ["x", a], RY = (a) => ["y", a], RZ = (a) => ["z", a];
const place = (ops = []) => { let c = [0, 0, 0], M = I3; for (const o of ops) { if (o[0] === "t") c = add(c, o.slice(1)); else { const r = rot(o[0], o[1]); c = app(r, c); M = mul(r, M); } } return { c, M }; };
const tf = (ops, p) => ops.reduce((v, o) => (o[0] === "t" ? add(v, o.slice(1)) : app(rot(o[0], o[1]), v)), p);
const ellZ = (c, r, x, y, side = 1) => c[2] + side * r[2] * Math.sqrt(Math.max(0, 1 - ((x - c[0]) / r[0]) ** 2 - ((y - c[1]) / r[1]) ** 2)); // a point on a body's front (or back), to stud it

// ---- the primitives. m: a colour's name in the species' palette; k: how wide it melts into what is before it (times the Fondu slider); x2: mirrored in x
const E = (r, m, ops, o = {}) => ({ t: "E", r, m, k: 0.03, ...place(ops), ...o }); // ellipsoid
const S0 = (r, m, c, o = {}) => E([r, r, r], m, [mv(...c)], o); // ball
const Bx = (w, h, d, m, ops, o = {}) => ({ t: "B", h: [w / 2, h / 2, d / 2], rd: Math.min(w, h, d) * 0.25, m, k: 0, ...place(ops), ...o }); // rounded box, as kit.js's B
const Y = (rt, rb, h, m, ops, o = {}) => ({ t: "Y", rt, rb, hh: h / 2, m, k: 0, sz: 1, ...place(ops), ...o }); // cylinder or cone frustum, as THREE's
const Rc = (a, b, r0, r1, m, o = {}) => ({ t: "R", a, b, r0, r1, m, k: 0, ...o }); // a cone with a ball at each end; flat: squashed to a slab of that half thickness at z = fz
const N = (hw, th, m, ops, o = {}) => ({ t: "N", hw, th, m, ...place(ops), ...o }); // a band hugging what the piece has so far (belts, sashes); front: only where z > front·|x|
const chain = (pts, r0, r1, m, o) => pts.slice(1).map((q, k) => Rc(pts[k], q, r0 + ((r1 - r0) * k) / (pts.length - 1), r0 + ((r1 - r0) * (k + 1)) / (pts.length - 1), m, o));
const cone = (r, h, m, ops, o = {}) => Rc(tf(ops, [0, -h / 2, 0]), tf(ops, [0, h / 2, 0]), r, r * 0.12, m, o);
// n digits from a hand at h, spread across x, reaching (dx·offset, dy, dz): sticks, and a nail at each tip when nail = [radius, length, colour]
const digits = (h, n, spread, [dx, dy, dz], r, m, nail, o = { k: 0.01 }) => [...Array(n)].flatMap((_, k) => {
  const f = k - (n - 1) / 2, a = [h[0] + f * spread, h[1], h[2]], t = [a[0] + f * dx, a[1] + dy, a[2] + dz], d = [f * dx, dy, dz], l = Math.hypot(...d);
  return [Rc(a, t, r, r * 0.75, m, { ...o, dig: 1 }), ...(nail ? [Rc(t, add(t, d.map((x) => (x / l) * nail[1])), nail[0], nail[0] * 0.15, nail[2], { dig: 1 })] : [])];
});
// the hand that holds the weapon, closed on it (user 01/12: « une lance ou un objet se tiennent par les doigts »), in arm0's frame (the right arm, the weapon's parent).
// g: at (the grip, in the weapon's frame), R (the handle's radius); ax: the handle's axis, a fist round it (fingers curled round, the thumb across them);
// no ax: a cup round a ball of radius R (the varan's fire), claws spread round it. The palm sits on the wrist's side (+y, up the hanging arm)
// the fennec's boomerang is turned (weapon ry 2.17) so the branch in its fist runs ahead like a shaft, and set back so the fist ends the forearm: held on the slant, the wrist looked broken (user 01/12)
const nrm = (v) => { const l = Math.hypot(...v); return v.map((x) => x / l); }, crs = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const sc = (v, k) => v.map((x) => x * k), dt3 = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const grip = (g, WR, WP) => {
  const C = add(app(WR, g.at), WP), r = g.r, out = [], seg = (pts, r0, r1, m, o) => pts.slice(1).forEach((q, k) => out.push(Rc(pts[k], q, r0 + ((r1 - r0) * k) / (pts.length - 1), r0 + ((r1 - r0) * (k + 1)) / (pts.length - 1), m, o)));
  const nail = (P, Q) => g.nail && out.push(Rc(Q, add(Q, sc(nrm(add(Q, sc(P, -1))), g.nail[1])), g.nail[0], g.nail[0] * 0.15, g.nail[2]));
  if (g.ax) {
    const a = nrm(app(WR, g.ax)), u = nrm(add([0, 1, 0], sc(a, -a[1]))); let v = nrm(crs(a, u)); if (v[0] < 0) v = sc(v, -1); // u: to the wrist; v: to the body (+x): a right hand (user 01/12: the other way read as a left one)
    const Rr = g.R + r * 0.95, at = (o, th, k = 1) => add(add(C, sc(a, o)), add(sc(u, Rr * k * Math.cos(th)), sc(v, Rr * k * Math.sin(th))));
    const span = (g.spread * (g.n - 1)) / 2;
    out.push(Rc(add(at(-span, 0, 1.3), sc(a, r * 0.5)), add(at(span, 0, 1.45), sc(a, r * 0.4)), r * 1.1, r * 1.7, g.m, { k: 0.02 })); // the back of the fist, thick at the thumb, thinning to the little finger: its round end there read as a thumb at the back (user 02/12: « le pouce est devant »)
    for (let k = 0; k < g.n; k++) { const o = -span + k * g.spread, P = [0.35, 1.3, 2.25, 3.1].map((th) => at(o, th)); seg(P, r, r * 0.85, g.m, { k: 0.012 }); nail(P[2], P[3]); }
    const T = [[0, 1.25], [-0.9, 1.05], [-1.8, 1.0], [-2.6, 1.0]].map(([th, k]) => at(span + g.spread * 0.95, th, k)); // the thumb, round the other way at the tip's end
    seg(T, r * 1.2, r * 0.95, g.m, { k: 0.012 }); nail(T[2], T[3]);
  } else {
    const u = nrm([0, 1, -0.5]), e1 = nrm(crs(u, [1, 0, 0])), e2 = crs(u, e1), Rr = g.R + r;
    out.push(S0(r * 2.2, g.m, add(C, sc(u, Rr + r * 0.6)), { k: 0.02 })); // the palm over the ball
    for (let k = 0; k < g.n; k++) { // the claws down round it to just over its middle, spread over the half away from the eye (ph −62°…118°; the first-person eye sits at ph ≈ 208°, 80° off the palm): one there ran down the face (user 02/12: « le doigt du milieu traverse la fiole »)
      const ph = -1.08 + (k / (g.n - 1)) * Math.PI, d = add(sc(e1, Math.cos(ph)), sc(e2, Math.sin(ph)));
      const P = [0.3, 0.75, 1.12, 1.42].map((th) => add(C, add(sc(u, Rr * Math.cos(th)), sc(d, Rr * Math.sin(th)))));
      seg(P, r, r * 0.8, g.m, { k: 0.012 }); nail(P[2], P[3]);
    }
  }
  return out;
};

// ---- the palette: linear colours, and per colour: gloss, fur (light wraps, fuzzy rim), glow
const lin = (hex) => [1, 3, 5].map((i) => (parseInt(hex.slice(i, i + 2), 16) / 255) ** 2.2);
const PAL = [[0, 0, 0], [0, 0, 0], [0, 0, 0], lin("#9A1E2C"), lin("#F0E6D0")], PROP = [[0, 0, 0], [0, 0, 0], [0, 0, 0], [0.7, 0, 0], [0.3, 0, 0]]; // 1 grass, 2 plinth, 3 wound, 4 bone
const WOUND = 3, BONE = 4;
const palette = (cols) => Object.fromEntries(Object.entries(cols).map(([n, [hex, g = 0, f = 0, e = 0]]) => { PAL.push(lin(hex)); PROP.push([g, f, e]); return [n, PAL.length - 1]; }));
const BLACK = "#2A1E3A", VIOLET = "#6E5A8A", CREAM = "#F2E8D8", WOOD = "#7A4A2A", STONE = "#8E9AAE";
// the wounds' and deaths' own colours, shared by all
const GM = palette({ ICE: ["#BFEFFF", 0.9, 0, 0.25], FROST: ["#E6F6FF", 0.5, 0.3, 0.12], QUILLC: ["#3A3040", 0.4], CHAR: ["#1C1512", 0.1], EMBER: ["#FF5A10", 0, 0, 1.2],
  BRUISE: ["#5A3468", 0.2], ACIDB: ["#7A8A28", 0.5], ACID: ["#9AF060", 0.6, 0, 0.8], WOODC: [WOOD, 0.1], GOO: ["#6EC032", 0.8, 0, 0.15], ASH: ["#5E5852", 0, 0.6],
  STONEC: [STONE, 0.1], GUTS: ["#C8505E", 0.5], EYEWHITE: ["#F4F2EE", 0.6], XEYE: ["#1A1420", 0.3], CRACK: ["#2A5A80", 0.6], SCARF: [VIOLET, 0, 1],
  SNARL: ["#3A1620", 0.2], TEETH: ["#F6F4EE", 0.5], TONGUE: ["#A84860", 0.5], MOUTHR: ["#9A2E44", 0.3],
  BLOODP: ["#5A0A16", 0.9], PINSTEEL: ["#DDE2EA", 1.0], PINHEAD: ["#D11F3C", 0.75], TRAW: ["#C42A32", 0.6], TMOUST: ["#4A2C18", 0.3], TTARGET: ["#D8302A", 0.4], TDUNG: ["#7B4A22", 0.5], TSNAIL: ["#E09A38", 0.5], TTHUMB: ["#F2C230", 0.4], TEARS: ["#9C9AAE", 0.3], XRAY: ["#FFD83A", 0, 0, 0.6], BONEX: ["#F4FBFF", 0.3, 0, 0.9], VANISH: ["#F0DCFF", 0, 0, 2.2], ESS: ["#FFFFFF", 0, 0, 0.7] }); // ESS: the essence's fire, in the hero's region colour (EC); T…: the tattoos' own colours (user 05/12: « couleur crotte pour crotte »)

// ---- the 8 species, numbers from especes.js. Arms and legs are written for the left side (+x) and mirrored for the right; the weapon is in the right hand (arms[0], -x).
// wr: the stumps' radii (neck, shoulder, hip)
const SPECIES = [
  { key: "morse", name: "Morse", scale: 1.3, hip: 0.4, leg: [0.18, 0], head: [0, 0.8, 0.06], arm: [0.4, 0.58, 0.02], weapon: [0.06, -0.5, 0.12, 1.65, 0, 0], wr: [0.2, 0.11, 0.15], grip: { at: [0, 0, 0], ax: [0, 1, 0], R: 0.025, n: 4, r: 0.026, spread: 0.046, m: "dark", nail: [0.014, 0.04, "ivory"] },
    cols: { skin: ["#9A7262", 0.15], dark: ["#6E4E44", 0.15], pad: ["#C49A86", 0.1], ivory: ["#F2EAD6", 0.5], cap: [VIOLET, 0, 1], brim: [CREAM, 0, 1], strap: ["#4A3428", 0.2], wood: [WOOD, 0.1], ice: ["#9ADCF0", 0.9, 0, 0.5], eye: [BLACK, 1] },
    torso: [E([0.42, 0.462, 0.357], "skin", [mv(0, 0.4, 0)]), E([0.3, 0.33, 0.165], "pad", [mv(0, 0.36, 0.22)]), N(0.035, 0.02, "strap", [RZ(0.6), mv(0, 0.45, 0)])],
    headP: [E([0.2625, 0.2375, 0.25], "skin", [mv(0, 0.14, 0)]), E([0.11, 0.0935, 0.099], "pad", [mv(0.075, 0.06, 0.2)], { x2: 1, grin: { r: [0.08, 0.06, 0.08], c: [0.06, 0.105, 0.2] } }), Rc([0.07, 0.04, 0.25], [0.07, -0.24, 0.25], 0.03, 0.006, "ivory", { x2: 1, grin: { a: [0.17, 0.03, 0.15], b: [0.27, -0.22, 0.22] } }), // grin: smaller snout, tusks splayed out of the leer's way, roots still in the skin (user 02/12)
      S0(0.04, "eye", [0, 0.13, 0.27], { k: 0.005 }), E([0.03, 0.04, 0.035], "eye", [mv(0.12, 0.22, 0.2)], { x2: 1, k: 0, eye: 1 }), Y(0.21, 0.25, 0.16, "cap", [mv(0, 0.36, -0.01)]), S0(0.07, "cap", [0, 0.48, -0.01], { k: 0.02 }), Y(0.255, 0.26, 0.05, "brim", [mv(0, 0.29, -0.01)])],
    armP: [...chain([[0, 0, 0], [0.06, -0.22, 0.03], [0.06, -0.42, 0.1]], 0.12, 0.085, "skin", { k: 0.03 }), E([0.115, 0.15, 0.05], "dark", [mv(0.06, -0.56, 0.12)], { hand: 1 }), ...digits([0.06, -0.62, 0.13], 4, 0.04, [0.004, -0.06, 0.02], 0.02, "dark", [0.014, 0.04, "ivory"])],
    legP: [E([0.16, 0.192, 0.176], "skin", [mv(0, -0.16, 0)]), Bx(0.24, 0.08, 0.34, "dark", [mv(0.03, -0.36, 0.07)], { k: 0.02 })],
    weaponP: [Rc([0, -1, 0], [0, 0.7, 0], 0.025, 0.025, "wood"), Y(0.035, 0.035, 0.08, "strap", [mv(0, 0.68, 0)]), Rc([0, 0.73, 0], [0, 0.96, 0], 0.06, 0.006, "ice"), Bx(0.14, 0.03, 0.03, "ice", [RZ(-0.6), mv(0.05, 0.76, 0)], { x2: 1 })] }, // held past its middle (user 02/12: « au milieu minimum »), the fist at 0

  { key: "manchot", name: "Manchot", scale: 0.7, hip: 0.12, leg: [0.1, 0.02], head: [0, 0.8, 0], arm: [0.27, 0.62, 0], weapon: [0.07, -0.4, 0.05, 0.4, 0, 0], wr: [0.14, 0.05, 0.045],
    cols: { black: ["#1E1A2A", 0.25], white: ["#F4F2EE", 0.1, 0.5], orange: ["#E8863A", 0.3], scarf: [VIOLET, 0, 1], ice: ["#B8ECF8", 0.9, 0, 0.5], eye: [BLACK, 1] },
    torso: [E([0.28, 0.434, 0.252], "black", [mv(0, 0.4, 0)]), E([0.2208, 0.336, 0.168], "white", [mv(0, 0.36, 0.09)], { k: 0.02 }), Y(0.15, 0.19, 0.07, "scarf", [mv(0, 0.78, 0)]), Bx(0.14, 0.04, 0.16, "black", [RX(0.5), mv(0, 0.08, -0.26)], { k: 0.03 })],
    headP: [S0(0.19, "black", [0, 0.12, 0]), E([0.06, 0.06, 0.03], "white", [mv(0.08, 0.15, 0.155)], { x2: 1, k: 0 }), S0(0.03, "eye", [0.08, 0.15, 0.18], { x2: 1, k: 0, eye: 1 }), Rc([0, 0.08, 0.165], [0, 0.08, 0.32], 0.05, 0.008, "orange", { k: 0.01 })],
    armP: [E([0.032, 0.21, 0.085], "black", [mv(0, -0.2, 0), RZ(0.18)], { k: 0.02 }), E([0.02, 0.185, 0.062], "white", [mv(-0.014, -0.21, -0.02), RZ(0.18)], { k: 0.01 })],
    legP: [Y(0.04, 0.05, 0.1, "orange", [mv(0, -0.04, 0)]), Bx(0.13, 0.04, 0.2, "orange", [mv(0, -0.1, 0.06)], { k: 0.02 })],
    weaponP: [Rc([0, 0, 0], [0, 0.154, 0], 0.05, 0.005, "ice"), Rc([0, 0, 0], [0, -0.154, 0], 0.05, 0.005, "ice")] },

  { key: "fennec", name: "Fennec", scale: 0.86, hip: 0.56, leg: [0.1, 0], head: [0, 0.44, 0], ear: [0.1, 0.28, -0.02, 0.35], arm: [0.19, 0.33, 0], tail: [0, 0.08, -0.15], weapon: [0.05, -0.39, 0.007, 0, 2.17, 0], wr: [0.09, 0.06, 0.09], grip: { at: [0.05, 0, -0.03], ax: [Math.cos(0.6), 0, -Math.sin(0.6)], R: 0.032, n: 4, r: 0.017, spread: 0.024, m: "cream" },
    cols: { fur: ["#DDAA66", 0, 1], cream: ["#F6E6C8", 0, 1], ear: ["#E8A890", 0.1, 0.5], eye: [BLACK, 1], scarf: [VIOLET, 0, 1], belt: ["#6A4028", 0.2], gold: ["#E8C050", 0.9], wood: [WOOD, 0.15] },
    torso: [E([0.2, 0.22, 0.17], "fur", [mv(0, 0.21, 0)]), E([0.13, 0.1625, 0.078], "cream", [mv(0, 0.21, 0.1)], { k: 0.02 }), N(0.03, 0.02, "belt", [mv(0, 0.05, 0)]),
      Bx(0.08, 0.07, 0.03, "gold", [mv(0, 0.05, ellZ([0, 0.21, 0], [0.2, 0.22, 0.17], 0, 0.05) + 0.027)]), Y(0.13, 0.17, 0.08, "scarf", [mv(0, 0.4, 0)]),
      Bx(0.07, 0.2, 0.03, "scarf", [RZ(0.15), mv(0.05, 0.31, -0.15)], { k: 0.01 }), Bx(0.07, 0.16, 0.03, "scarf", [RZ(-0.2), mv(-0.02, 0.32, -0.15)], { k: 0.01 })],
    headP: [E([0.209, 0.1805, 0.19], "fur", [mv(0, 0.16, 0)]), Rc([0, 0.1, 0.13], [0, 0.1, 0.35], 0.085, 0.03, "cream", { k: 0.03 }), E([0.13, 0.08, 0.09], "cream", [mv(0, 0.09, 0.11)]),
      S0(0.034, "eye", [0, 0.115, 0.35], { k: 0.005 }), E([0.0405, 0.0585, 0.035], "eye", [mv(0.085, 0.2, 0.15)], { x2: 1, k: 0, eye: 1 })],
    earP: [Rc([0, 0.02, 0], [0, 0.36, 0], 0.1, 0.015, "fur", { flat: 0.025 }), Rc([0, 0.05, 0.022], [0, 0.3, 0.022], 0.065, 0.01, "ear", { flat: 0.012, fz: 0.022 })],
    armP: [...chain([[0, 0, 0], [0.04, -0.17, 0.01], [0.05, -0.32, 0.05]], 0.065, 0.045, "fur", { k: 0.03 }), E([0.05, 0.04, 0.055], "cream", [mv(0.05, -0.355, 0.065)], { k: 0.02, hand: 1 }),
      Y(0.054, 0.054, 0.028, "gold", [RX(-0.25), mv(0.047, -0.29, 0.042)]), ...digits([0.05, -0.38, 0.095], 4, 0.022, [0.004, -0.025, 0.02], 0.017, "cream")],
    legP: [E([0.1, 0.15, 0.11], "fur", [mv(0, -0.1, 0)]), ...chain([[0, -0.18, 0], [0, -0.49, -0.02]], 0.055, 0.04, "fur", { k: 0.03 }), Bx(0.12, 0.07, 0.22, "cream", [mv(0, -0.525, 0.05)], { k: 0.02 })],
    tailP: [S0(0.07, "fur", [0, 0, 0]), E([0.114, 0.114, 0.24], "fur", [RX(-0.25), mv(0, 0, -0.27)], { k: 0.04 }), E([0.08, 0.08, 0.104], "eye", [mv(0, 0.08, -0.5)], { k: 0.02 })],
    weaponP: [-1, 1].flatMap((s) => [Bx(0.3, 0.03, 0.07, "wood", [mv(0.13, 0, 0), RY(s * 0.6)]), Bx(0.06, 0.035, 0.072, "scarf", [mv(0.2, 0, 0), RY(s * 0.6)])]) },

  ((L) => ({ key: "varan", name: "Varan", scale: 1, hip: 0.5, leg: [0.15, -0.02], head: [0, 0.56, 0.2], arm: [0.22, 0.42, 0.14], tail: [0, 0.04, -0.12], weapon: [0.03, -0.38, 0.17, 0, 0, 0], lift: 0.9, wr: [0.09, 0.055, 0.11], grip: { at: [0, 0, 0], R: 0.09, n: 4, r: 0.014, m: "scale", nail: [0.009, 0.04, "claw"] },
    cols: { scale: ["#7E8A5A", 0.3], band: ["#4E5A3A", 0.3], belly: ["#D0C894", 0.2], claw: [CREAM, 0.4], sash: [VIOLET, 0, 1], eye: ["#E8C040", 1, 0, 0.2], black: [BLACK, 1], tongue: ["#D86078", 0.5], fire: ["#A82800", 0, 0, 0.35], flame: ["#C06808", 0, 0, 0.35] },
    torso: [E([0.22, 0.341, 0.198], "scale", L), E([0.153, 0.238, 0.102], "belly", [mv(0, -0.02, 0.08), ...L], { k: 0.02 }),
      ...[-0.2, -0.07, 0.06, 0.19].map((t) => Bx(0.05, 0.07, 0.07, "band", [mv(0, t, ellZ([0, 0, 0], [0.22, 0.34, 0.2], 0, t, -1)), ...L], { k: 0.02 })),
      Y(0.2, 0.21, 0.08, "sash", [mv(0, 0.06, 0.03)], { sz: 0.9 }), Bx(0.1, 0.18, 0.02, "sash", [mv(0, -0.04, 0.22)])],
    headP: [E([0.12, 0.114, 0.138], "scale", [mv(0, 0.1, 0.06)]), Rc([0, 0.07, 0.13], [0, 0.07, 0.35], 0.075, 0.048, "scale", { k: 0.04 }), Bx(0.12, 0.04, 0.22, "belly", [mv(0, 0.025, 0.2)], { k: 0.02 }),
      Bx(0.07, 0.03, 0.07, "band", [RZ(-0.25), mv(0.07, 0.19, 0.11)], { x2: 1, k: 0.01 }), S0(0.035, "eye", [0.1, 0.145, 0.1], { x2: 1, k: 0 }), Bx(0.01, 0.045, 0.02, "black", [mv(0.134, 0.145, 0.11)], { x2: 1, eye: 1, xs: 0.03, xf: "x" }),
      S0(0.012, "black", [0.025, 0.09, 0.355], { x2: 1, k: 0 }), Bx(0.015, 0.008, 0.08, "tongue", [mv(0, 0.03, 0.38)]), Bx(0.015, 0.008, 0.07, "tongue", [RY(0.35), mv(0.015, 0.03, 0.44)], { x2: 1 })],
    armP: [...chain([[0, 0, 0], [0.03, -0.14, 0.06], [0.03, -0.28, 0.12]], 0.06, 0.045, "scale", { k: 0.03 }), E([0.0525, 0.0336, 0.042], "scale", [mv(0.03, -0.31, 0.13)], { k: 0.02, hand: 1 }),
      ...digits([0.03, -0.31, 0.13], 4, 0.022, [0.015, -0.06, 0.035], 0.013, "scale", [0.009, 0.04, "claw"]), Y(0.064, 0.064, 0.024, "band", [RX(0.4), mv(0.015, -0.08, 0.03)]), Y(0.053, 0.053, 0.022, "band", [RX(0.4), mv(0.03, -0.22, 0.095)])],
    legP: [E([0.13, 0.169, 0.156], "scale", [mv(0, -0.08, 0)]), ...chain([[0, -0.18, 0.02], [0, -0.3, 0.1], [0, -0.47, 0.04]], 0.07, 0.05, "scale", { k: 0.03 }), Bx(0.14, 0.06, 0.2, "scale", [mv(0, -0.47, 0.1)], { k: 0.02 }),
      ...[-1, 0, 1].map((k) => Rc([k * 0.045, -0.48, 0.19], [k * 0.045, -0.48, 0.27], 0.02, 0.004, "claw"))],
    tailP: ((pts) => [...chain(pts, 0.14, 0.03, "scale", { k: 0.03 }), ...pts.slice(1, 4).map(([x, y, z], k) => Bx(0.04, 0.05, 0.05, "band", [mv(x, y + 0.1 - k * 0.02, z)], { k: 0.01 }))])([[0, 0, 0], [0, -0.2, -0.3], [0.05, -0.42, -0.6], [0.15, -0.5, -0.95], [0.3, -0.52, -1.2]]),
    weaponP: [S0(0.09, "fire", [0, 0, 0], { k: 0 }), Rc([0, 0.05, 0], [0, 0.2, 0], 0.06, 0.005, "flame", { k: 0.02 })] }))([RX(0.35), mv(0, 0.28, 0.06)]),

  { key: "bouquetin", name: "Bouquetin", scale: 1.25, hip: 0.82, leg: [0.13, 0], head: [0, 0.6, 0.05], arm: [0.29, 0.52, 0], tail: [0, 0.1, -0.2], weapon: [0.05, -0.5, 0.08, 0, 0.3, 0], wr: [0.1, 0.075, 0.12],
    cols: { fur: ["#A08262", 0, 1], dark: ["#6E5440", 0, 1], cream: ["#EFE2C8", 0, 1], horn: ["#D8C8A0", 0.3], hoof: ["#3A3030", 0.4], cloth: [VIOLET, 0, 0.6], leather: ["#6A4028", 0.2], stone: ["#C8A848", 0.1, 0, 0.45], eye: [BLACK, 1] },
    torso: [E([0.26, 0.325, 0.221], "fur", [mv(0, 0.3, 0)]), E([0.17, 0.221, 0.0935], "cream", [mv(0, 0.28, 0.13)], { k: 0.02 }), N(0.035, 0.02, "cloth", [RZ(-0.6), mv(0, 0.32, 0)]), N(0.03, 0.02, "leather", [mv(0, 0.08, 0)])],
    headP: [Y(0.09, 0.12, 0.16, "fur", [mv(0, 0.04, 0)], { k: 0.04 }), E([0.135, 0.15, 0.1725], "fur", [mv(0, 0.16, 0.04)], { k: 0.04 }), E([0.068, 0.064, 0.115], "cream", [mv(0, 0.1, 0.17)]),
      S0(0.03, "eye", [0, 0.12, 0.275], { k: 0.005 }), E([0.026, 0.034, 0.03], "eye", [mv(0.085, 0.2, 0.15)], { x2: 1, k: 0, eye: 1 }), cone(0.04, 0.14, "dark", [RX(Math.PI), mv(0, 0, 0.19)], { k: 0.02 }),
      cone(0.035, 0.12, "dark", [RZ(-1.3), mv(0.15, 0.22, 0)], { x2: 1, k: 0.01 }), ...chain([[0.05, 0.27, 0.02], [0.08, 0.42, -0.02], [0.1, 0.53, -0.13], [0.11, 0.55, -0.27], [0.1, 0.48, -0.38]], 0.05, 0.02, "horn", { x2: 1, k: 0.01 })],
    armP: [...chain([[0, 0, 0], [0.04, -0.2, 0.01], [0.05, -0.38, 0.06]], 0.08, 0.055, "fur", { k: 0.03 }), E([0.068, 0.0442, 0.068], "cream", [mv(0.05, -0.37, 0.065)], { k: 0.02 }),
      ...[-1, 1].map((d) => E([0.0315, 0.0483, 0.0462], "hoof", [mv(0.05 + d * 0.022, -0.43, 0.075)], { k: 0.01 }))],
    legP: [E([0.13, 0.195, 0.1495], "fur", [mv(0, -0.14, 0)]), ...chain([[0, -0.26, 0.02], [0, -0.5, -0.06], [0, -0.74, 0]], 0.07, 0.05, "dark", { k: 0.03 }), Y(0.065, 0.085, 0.09, "hoof", [mv(0, -0.775, 0.02)], { k: 0.01 })],
    tailP: [cone(0.06, 0.14, "dark", [RX(-2.2)], { k: 0.02 })],
    weaponP: [Bx(0.24, 0.2, 0.22, "stone", [mv(0, -0.06, 0)])] },

  ((C0, R0) => ({ key: "chouette", name: "Chouette", scale: 0.92, hip: 0.22, leg: [0.1, 0.02], head: [0, 0.7, 0], arm: [0.3, 0.58, 0], weapon: [0.06, -0.42, 0.1, 1.3, 1.57, 0], wr: [0.15, 0.06, 0.07],
    cols: { feather: ["#8A6A50", 0, 1], dark: ["#5E4636", 0, 1], face: ["#EADFC8", 0, 1], chest: ["#D8C6A6", 0, 1], beak: ["#D8A848", 0.5], iris: ["#F2B030", 1, 0, 0.15], mantle: [VIOLET, 0, 1], feet: ["#D8B060", 0.2], talon: ["#3A3030", 0.5], blade: ["#C8D0DA", 1], eye: [BLACK, 1] },
    torso: [E([0.3, 0.39, 0.27], "feather", [mv(0, 0.36, 0)]), E(R0, "chest", [mv(...C0)], { k: 0.02 }),
      ...[[-0.08, 0.22], [0.06, 0.3], [-0.03, 0.4], [0.1, 0.18], [0, 0.14], [-0.11, 0.34], [0.12, 0.4]].map(([x, y]) => E([0.0308, 0.0154, 0.011], "dark", [mv(x, y, ellZ(C0, R0, x, y))], { k: 0 })),
      Y(0.2, 0.33, 0.16, "mantle", [mv(0, 0.66, 0)], { sz: 0.9 }), ...[-1, 0, 1].map((k) => Bx(0.07, 0.02, 0.24, "dark", [RY(k * 0.3), RX(-0.5), mv(k * 0.05, 0.08, -0.28)], { k: 0.01 }))],
    headP: [E([0.275, 0.23, 0.2375], "feather", [mv(0, 0.18, 0)]), E([0.23, 0.2, 0.07], "face", [mv(0, 0.17, 0.17)]), Y(0.07, 0.07, 0.03, "iris", [RX(Math.PI / 2), mv(0.085, 0.2, 0.235)], { x2: 1 }),
      E([0.04, 0.04, 0.02], "eye", [mv(0.085, 0.2, 0.255)], { x2: 1, k: 0, eye: 1 }), cone(0.035, 0.1, "beak", [RX(Math.PI + 0.4), mv(0, 0.1, 0.25)], { k: 0.01 }), cone(0.05, 0.16, "dark", [RZ(-0.4), mv(0.17, 0.4, 0)], { x2: 1, k: 0.02 })],
    armP: [E([0.0532, 0.266, 0.14], "feather", [mv(0.02, -0.2, -0.02), RZ(0.12)], { k: 0.02 }),
      ...[0, 1, 2, 3, 4].map((j) => E([0.014, 0.11 - Math.abs(j - 1.5) * 0.012, 0.036], "dark", [RX(0.18 * (j - 2)), mv(0.03, -0.42 + j * 0.018, -0.08 + j * 0.042), RZ(0.12)], { k: 0.01 }))],
    legP: [E([0.08, 0.104, 0.08], "chest", [mv(0, -0.08, 0)]), ...[-1, 0, 1].map((k) => Bx(0.035, 0.035, 0.12, "feet", [RY(k * 0.4), mv(k * 0.04, -0.2, 0.06)], { k: 0.01 })),
      ...[-1, 0, 1].map((k) => cone(0.015, 0.05, "talon", [RX(Math.PI / 2 + 0.6), mv(k * 0.065, -0.21, 0.13)]))],
    weaponP: [...[-1, 0, 1].flatMap((k) => [E([0.035, 0.18, 0.012], "blade", [mv(0, 0.22, 0), RZ(k * 0.4)], { k: 0 }), Bx(0.012, 0.3, 0.016, "dark", [mv(0, 0.2, 0.006), RZ(k * 0.4)])]), Y(0.03, 0.03, 0.1, "mantle", [])] }))([0, 0.32, 0.14], [0.23, 0.299, 0.1265]),

  ((C0, R0) => ({ key: "grenouille", name: "Grenouille", scale: 0.8, hip: 0.32, leg: [0.17, -0.04], head: [0, 0.44, 0.06], arm: [0.28, 0.34, 0.06], weapon: [0.3, 0.12, 0.02, 0, 0, 0], weaponOn: "torso", wr: [0.15, 0.045, 0.11], fpGrip: { c: [-0.04, -0.355, 0.16], at: [0, -0.04, 0], R: 0.08, n: 4, r: 0.02, m: "skin", tilt: 2.1 },
    cols: { skin: ["#6EA040", 0.6], dark: ["#3E6A2A", 0.6], belly: ["#E6DE9E", 0.4], eye: ["#D8E060", 1], mouth: ["#3A2A30", 0.2], kerchief: [VIOLET, 0, 1], gourd: ["#B08048", 0.3], cork: [WOOD, 0.1], acid: ["#9AF060", 0.6, 0, 1.2], black: [BLACK, 1] },
    torso: [E(R0, "skin", [mv(...C0)]), E([0.22, 0.2, 0.11], "belly", [mv(0, 0.18, 0.12)], { k: 0.02 }),
      ...[[-0.12, 0.3], [0.1, 0.36], [0.03, 0.2], [-0.06, 0.42], [0.18, 0.24]].map(([x, y]) => E([0.045, 0.045, 0.018], "dark", [mv(x, y, ellZ(C0, R0, x, y, -1))], { k: 0 })),
      Y(0.17, 0.2, 0.05, "kerchief", [mv(0, 0.45, 0)]), Rc([0, 0.44, 0.22], [0, 0.31, 0.22], 0.1, 0.01, "kerchief", { flat: 0.02, fz: 0.22 })],
    headP: [E([0.299, 0.138, 0.23], "skin", [mv(0, 0.06, 0.02)]), E([0.26, 0.08, 0.19], "belly", [mv(0, 0, 0.04)], { k: 0.02 }), N(0.008, 0.006, "mouth", [mv(0, 0.035, 0)], { front: 0.28 }),
      S0(0.085, "skin", [0.14, 0.17, 0.06], { x2: 1, k: 0.04 }), S0(0.07, "eye", [0.15, 0.19, 0.1], { x2: 1, k: 0 }), Bx(0.07, 0.025, 0.02, "black", [mv(0.155, 0.19, 0.17)], { x2: 1, eye: 1, xs: 0.04 })],
    armP: [...chain([[0, 0, 0], [0.05, -0.12, 0.06], [0.04, -0.24, 0.1]], 0.05, 0.035, "skin", { k: 0.03 }), E([0.0375, 0.021, 0.033], "skin", [mv(0.04, -0.255, 0.11)], { k: 0.02, hand: 1 }),
      ...digits([0.04, -0.255, 0.11], 4, 0.024, [0.016, -0.05, 0.028], 0.009, "skin", [0.016, 0.001, "dark"]),
      E([0.016, 0.016, 0.0064], "dark", [mv(0.05, -0.06, 0.045)], { k: 0 }), E([0.016, 0.016, 0.0064], "dark", [mv(0.015, -0.15, 0.08)], { k: 0 })],
    legP: [E([0.143, 0.117, 0.182], "skin", [mv(0.03, -0.08, 0.02)]), ...chain([[0.05, -0.12, 0.12], [0.06, -0.26, -0.06]], 0.065, 0.045, "skin", { k: 0.03 }), Bx(0.15, 0.04, 0.28, "skin", [mv(0.06, -0.3, 0.06)], { k: 0.02 }),
      ...[-1, 0, 1].map((k) => S0(0.025, "dark", [0.06 + k * 0.05, -0.3, 0.21], { k: 0 }))],
    weaponP: [S0(0.08, "gourd", [0, -0.04, 0], { k: 0 }), S0(0.05, "gourd", [0, 0.06, 0]), Y(0.02, 0.025, 0.04, "cork", [mv(0, 0.12, 0)]), Y(0.082, 0.082, 0.03, "acid", [mv(0, -0.04, 0)])] }))([0, 0.22, 0], [0.3105, 0.27, 0.2565]),

  ((C0, R0, up) => ({ key: "lapin", name: "Lapin", scale: 0.92, hip: 0.46, leg: [0.11, -0.03], head: [0, 0.46, 0.02], ear: [0.07, 0.29, -0.02, 0.15], arm: [0.19, 0.36, 0], tail: [0, 0.06, -0.19], weapon: [0.04, -0.34, 0.08, 1.6, 0, -0.25], wr: [0.09, 0.05, 0.1], grip: { at: [0, 0.02, 0], ax: [0, 1, 0], R: 0.03, n: 3, r: 0.02, spread: 0.026, m: "white" },
    cols: { fur: ["#E8E0D4", 0, 1], back: ["#A89888", 0, 1], pink: ["#E8A0A8", 0.2, 0.4], vest: [VIOLET, 0.05, 0.5], button: ["#E8C050", 0.9], quiver: ["#6A4028", 0.2], quill: ["#3A3040", 0.4], white: ["#FFFFFF", 0, 1], eye: [BLACK, 1] },
    torso: [E(R0, "vest", [mv(...C0)]), E([0.104, 0.182, 0.078], "fur", [mv(0, 0.24, 0.1)], { k: 0.02 }), ...[0.14, 0.24, 0.34].map((y) => S0(0.018, "button", [0.09, y, ellZ(C0, R0, 0.09, y)], { k: 0 })),
      Y(0.06, 0.05, 0.42, "quiver", [RZ(0.4), mv(-0.04, 0.3, -0.2)]), ...[-0.03, 0, 0.03].map((k) => cone(0.015, 0.16, "quill", [RZ(0.4), mv(-0.04 + up[0] * 0.29 + k, 0.3 + up[1] * 0.29, -0.2 + k)]))],
    headP: [E([0.17, 0.1615, 0.17], "fur", [mv(0, 0.15, 0)]), S0(0.065, "white", [0.05, 0.08, 0.13], { x2: 1 }), S0(0.025, "pink", [0, 0.12, 0.19], { k: 0.005 }), Bx(0.05, 0.05, 0.015, "white", [mv(0, 0.03, 0.17)]),
      E([0.036, 0.052, 0.032], "eye", [mv(0.08, 0.19, 0.13)], { x2: 1, k: 0, eye: 1 })],
    earP: [E([0.063, 0.252, 0.0315], "back", [mv(0, 0.24, 0)], { k: 0 }), E([0.04, 0.16, 0.015], "pink", [mv(0, 0.24, 0.02)], { k: 0 })],
    armP: [...chain([[0, 0, 0], [0.03, -0.15, 0.02], [0.04, -0.29, 0.06]], 0.055, 0.04, "fur", { k: 0.03 }), E([0.048, 0.0408, 0.0552], "white", [mv(0.04, -0.32, 0.07)], { k: 0.02, hand: 1 }),
      ...[-1, 0, 1].map((o) => S0(0.019, "white", [0.04 + o * 0.022, -0.35, 0.105], { k: 0.01, dig: 1 }))],
    legP: [E([0.12, 0.162, 0.15], "fur", [mv(0, -0.12, 0)]), ...chain([[0, -0.26, -0.02], [0, -0.42, -0.04]], 0.05, 0.04, "fur", { k: 0.03 }), Bx(0.13, 0.07, 0.34, "fur", [mv(0, -0.425, 0.08)], { k: 0.02 })],
    tailP: [S0(0.08, "white", [0, 0, 0])],
    weaponP: [-1, 0, 1].map((k) => cone(0.018, 0.3, "quill", [mv(0, 0.15, 0), RZ(k * 0.3)])) }))([0, 0.22, 0], [0.2, 0.24, 0.176], [-Math.sin(0.4), Math.cos(0.4)]),
];

// ---- bounds: each primitive as balls [centre, radius] in its piece's frame
const balls = (p) => {
  if (p.grin) return [...balls({ ...p, grin: 0 }), ...balls({ ...p, ...p.grin, grin: 0 })];
  const b = p.t === "E" ? [[p.c, Math.max(...p.r)]] : p.t === "B" ? [[p.c, Math.hypot(...p.h)]] : p.t === "Y" ? [[p.c, Math.hypot(Math.max(p.rt, p.rb), p.hh)]] : p.t === "R" ? [[p.a, p.r0], [p.b, p.r1]] : p.t === "F" ? p.balls : [];
  return p.x2 ? [...b, ...b.map(([c, r]) => [[-c[0], c[1], c[2]], r])] : b;
};
const hull = (bs) => {
  const lo = [0, 1, 2].map((i) => Math.min(...bs.map(([c, r]) => c[i] - r))), hi = [0, 1, 2].map((i) => Math.max(...bs.map(([c, r]) => c[i] + r))), c = lo.map((x, i) => (x + hi[i]) / 2);
  return { c, r: Math.max(...bs.map(([q, r]) => Math.hypot(q[0] - c[0], q[1] - c[1], q[2] - c[2]) + r)) };
};
// a part's true reach along axis i, from its shape: the balls round it overshoot (a walrus lay 40 cm above the ground on them, user 03/12 « en lévitation »)
const reach = (p, i) => {
  const e = (j, r) => app(p.M, [0, 1, 2].map((k) => (k === j ? r : 0)))[i], up = p.M && e(1, 1);
  const h = p.grin || !p.M ? null : p.t === "E" ? Math.hypot(...p.r.map((r, j) => e(j, r))) : p.t === "B" ? p.h.reduce((t, r, j) => t + Math.abs(e(j, r)), 0) : p.t === "Y" ? Math.max(p.rt, p.rb) * Math.sqrt(Math.max(0, 1 - up * up)) + p.hh * Math.abs(up) : null;
  if (h === null) { const bs = balls(p); return [Math.min(...bs.map(([c, r]) => c[i] - r)), Math.max(...bs.map(([c, r]) => c[i] + r))]; }
  return [p.c[i] - h, p.c[i] + h];
};
const moved = (bs, M, t) => bs.map(([c, r]) => [add(app(M, c), t), r]);
const mirror = (bs) => bs.map(([c, r]) => [[-c[0], c[1], c[2]], r]);
const around = (bs) => Math.max(...bs.map(([c, r]) => Math.hypot(...c) + r)); // a ball round the pivot holding the piece however it turns

// ---- GLSL writing
const f = (x) => (+x).toFixed(4);
const v3 = (a) => `vec3(${a.map(f).join(", ")})`;
const isI = (M) => M.every((r, i) => r.every((x, j) => Math.abs(x - (i === j ? 1 : 0)) < 1e-6));
const m3 = (R) => `mat3(${R.flat().map(f).join(", ")})`; // R's transpose (GLSL fills columns): from the piece's frame to the primitive's
const local = (p, Q) => (isI(p.M) ? `(${Q} - ${v3(p.c)})` : `(${m3(p.M)} * (${Q} - ${v3(p.c)}))`);
const stmt = (p, cols) => {
  if (p.grin) return `\n#if GRIN\n  ${stmt({ ...p, ...p.grin, grin: 0 }, cols)}\n#else\n  ${stmt({ ...p, grin: 0 }, cols)}\n#endif\n`; // grin: the primitive moved in the leer's program only
  const Q = p.x2 ? "qs" : "q", m = `${cols[p.m]}.0`, k = `K * ${f(p.k ?? 0)}`;
  if (p.t === "N") return `{ vec3 L = ${local(p, Q)}; d = max(a.x - ${f(p.th)}, abs(L.y) - ${f(p.hw)});${p.front ? ` d = max(d, ${f(p.front)} * abs(L.x) - L.z);` : ""} } a = S(a, d, ${m}, 0.0);`;
  if (p.t === "F") return `a = S2(a, ${p.fn}(roll(rx(${Q} - ${v3(p.at)}, tw), ${f(p.tilt)})), ${k});`;
  const e = p.t === "E" ? `sdEll(${local(p, Q)}, ${v3(p.r)})`
    : p.t === "B" ? `sdRBox(${local(p, Q)}, ${v3(p.h)}, ${f(p.rd)})`
    : p.t === "Y" ? `sdCCone(${local(p, Q)}${p.sz !== 1 ? ` * vec3(1.0, 1.0, ${f(1 / p.sz)})` : ""}, ${f(p.hh)}, ${f(p.rb)}, ${f(p.rt)}) - 0.006`
    : p.flat ? `max(sdRC(${Q}, ${v3(p.a)}, ${v3(p.b)}, ${f(p.r0)}, ${f(p.r1)}), abs(${Q}.z - ${f(p.fz ?? 0)}) - ${f(p.flat)}) - 0.006`
    : `sdRC(${Q}, ${v3(p.a)}, ${v3(p.b)}, ${f(p.r0)}, ${f(p.r1)})`;
  if (p.eye) { // dead, the eye is an X (in the eye's own plane, or across x for the varan's slit)
    const L = local(p, Q), xs = p.xs ?? Math.max(...(p.t === "E" ? p.r : p.h).slice(0, 2)) * 1.1;
    return `if (XE) { d = sdX(${p.xf === "x" ? `(${L}).zyx` : L}, ${f(xs)}) + XG; a = S(a, d, ${GM.XEYE}.0, 0.0); } else { d = EYEUP(${e}, ${f(xs * 0.3)}); a = S(a, d, ${m}, ${k}); }`;
  }
  return `d = ${e}; a = S(a, d, ${m}, ${k});`;
};
// a piece: its bounding ball first (only what is more than 25 cm off is skipped: 5 cm, measured 01/12, is no faster), then its primitives melted in turn
const piece = (name, prims, cols, pre = "", post = "") => {
  const b = hull(prims.flatMap(balls));
  return `vec2 ${name}(vec3 q) {
  float bd = length(q - ${v3(b.c)}); if (bd > ${f(b.r + 0.25)}) return vec2(bd - ${f(b.r)}, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;${pre}
  ${prims.map((p) => stmt(p, cols)).join("\n  ")}${post}
  return a;
}`;
};

// the row of heroes: an arc facing the camera, the pieces of the cut ones lying before their feet, pointing at the camera
// eye: the left eyeball in the hero's frame (x, y, z, radius), for the deaths that leave the eyes behind
const eyeOf = (sp) => { const e = sp.headP.find((p) => p.m === "eye" && p.x2); return [e.c[0], sp.hip + sp.head[1] + e.c[1], sp.head[2] + e.c[2], Math.max(...e.r)]; };
// the fire of each species' home region (vignette.js's FIRE): its body burns away in it into an essence
const HOME = { morse: "#38A8FF", manchot: "#38A8FF", fennec: "#FF7418", varan: "#FF7418", bouquetin: "#FFC21E", chouette: "#FFC21E", grenouille: "#5CFF5A", lapin: "#5CFF5A" };
const DSP = 0.8, DSPK = { 9: 1, 11: 1 }; // the deaths play at this pace against how they were written (their clock: dT). 1.5 till 03/12, then ×1, then ×0.8 (user 03/12: « les animations sont trop rapides »; not slow motion); the squash and the blast stay snappy
const dsp = (dk) => DSPK[dk] ?? DSP;
const MORT = 6.5; // every death lasts this long, its burning included, then its owner comes back (no wait besides; user 03/12: « une punition attendue et raisonnable »): the longest (fall 3.75 + impact 0.3 + burn 0.8, or stun 1.5 + 2) fits
const STUN = 0.8; // a death with a stun holds at least this long (s): its realisation beat, head down 0.3 s, the surprise growing 0.3 s, held 0.2 s, then the fall (1.2 till user 03/12: « plus court »). Flattened: the stone's way down
const IMP = { 1: 0.8, 2: 0.4, 3: 0.9, 5: 0.65, 6: 0.75, 9: 0.12, 10: 1.05 }, FREEZE = 0.3; // the falls' first body contact (as written), and the stop there (s): the weight of the impact
const deathT = (dk, r) => { const s = r * dsp(dk), I = IMP[dk]; return I === undefined || s <= I ? s : Math.max(I, s - FREEZE * dsp(dk)); }; // s since the fall started → the death's clock
const deathR = (dk, s) => s / dsp(dk) + (IMP[dk] !== undefined && s > IMP[dk] ? FREEZE : 0); // and back: when a moment of it is played
const EDUR = 0.8, EREADY = EDUR; // dead and still: the body burns away in EDUR s while its essence grows out of it, to pick up as soon as the body is gone (quick: the death already took its time)
// when each death has stopped moving (s after it starts to fall): the POC bakes its body there (it burns later, at MORT − EDUR)
const STILL = { 1: 1.1, 2: 0.9, 3: 1.3, 4: 2.0, 5: 1.7, 6: 1.0, 7: 2.6, 8: 2.3, 9: 1.4, 10: 1.3, 11: 2.2, 12: 3.0, 13: 2.6 };
// the leer of the feats' cards (user 2026-11-30, the old models' smirk, rebuilt on the smooth heads 01/12), only in a program built with GRIN 1: the eye on +x that the lids close on
// ([centre], [radii]: the visible one, the penguin's white patch, the owl's iris, the frog's ball), the mouth [x, y, width] where the face is the front-most, the lids' colour, the brows'; high: brows lower (on the frog's bulbs)
const GRIN = {
  morse: { eye: [[0.12, 0.22, 0.2], [0.03, 0.04, 0.035]], mouth: [0, 0.0, 0.26], lid: "skin", brow: "#3A2420", big: 1.6 }, // big: brows 1.6× (user 01/12: the leer unread at card size)
  manchot: { eye: [[0.08, 0.15, 0.155], [0.06, 0.06, 0.04]], mouth: [0, 0.06, 0.26], lid: "black", brow: "#E8E4DC", dark: "MOUTHR" },
  fennec: { eye: [[0.085, 0.2, 0.15], [0.0405, 0.0585, 0.035]], mouth: [0, 0.068, 0.21], lid: "fur", brow: "#5A3418" },
  varan: { eye: [[0.1, 0.145, 0.1], [0.035, 0.035, 0.035]], mouth: [0, 0.08, 0.16], lid: "scale", brow: "#22261A" },
  bouquetin: { eye: [[0.085, 0.2, 0.15], [0.026, 0.034, 0.03]], mouth: [0, 0.065, 0.16], lid: "fur", brow: "#4A3828" },
  chouette: { eye: [[0.085, 0.2, 0.235], [0.07, 0.07, 0.035]], mouth: [0, 0.035, 0.26], lid: "face", brow: "#4A3628" },
  grenouille: { eye: [[0.15, 0.19, 0.1], [0.07, 0.07, 0.07]], mouth: [0, 0.035, 0.5], lid: "skin", brow: "#2E5020", high: 0.55 },
  lapin: { eye: [[0.08, 0.19, 0.13], [0.036, 0.052, 0.032]], mouth: [0, 0.05, 0.13], lid: "fur", brow: "#7A6A5C" },
};
// the leer's GLSL, at the end of the head piece: the mouth dug in the skin, then the lids and the brows over it. The viewer's left eye (-x) wide under a raised arched brow,
// the right one squinting (half shut, a lower lid pushed up) under a low brow frowning toward the nose
const grinCode = (sp) => {
  const g = GRIN[sp.key], c = sp.cols, [[cx, cy, cz], [rx, ry, rz]] = g.eye, z0 = g.z0 ?? 0.02, hi = g.high ?? 1, B = g.big ?? 1, T = ry * 0.5 * B, lm = `${c[g.lid]}.0`, bm = `${c.brow}.0`;
  const R = v3([rx * 1.15 + 0.006, ry * 1.15 + 0.006, rz * 1.15 + 0.008]);
  const eyes = [[-cx, 0], [cx, 1]].map(([x, k]) => {
    const side = Math.sign(x), C = v3([x, cy, cz]);
    return `a = lid(q, a, ${C}, ${R}, ${f(side * (k ? 0.4 : 0.15))}, ${f(k ? 0 : 0.59)}, ${lm});${k ? ` a = lidLo(q, a, ${C}, ${R}, ${f(-side * 0.1)}, 0.6, ${lm});` : ""}
  a = brow(q, a, h0.x, vec2(${f(x + side * rx * (k ? 0.1 : -0.1))}, ${f(cy + ry * (k ? 1.1 : 1.5) * hi)}), ${f(rx * 1.4 * B)}, ${f(T * 0.5)}, ${f(T * (k ? 0.25 : 0.6))}, ${f(side * (k ? 0.45 : 0.12))}, ${f(side)}, ${f(z0)}, ${bm});`;
  });
  const om = Math.min(Math.max(g.mouth[2] * 0.5, g.eye[1][1] * 1.8, 0.05), 0.1); // the « o »: wider than an eye, readable from the death cam
  return `
#if DEAD
  if (SUR > 0.0) { vec2 p = (q.xy - vec2(${f(g.mouth[0])}, ${f(g.mouth[1] - om * 0.4)})) / vec2(0.8, 1.0); float m2 = max(length(p) - ${f(om)} * SUR, ${f(z0)} - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, ${g.dark ?? "SNARL"}); } // the « o »: dug in the skin, as the leer's mouth
#endif
#if GRIN
  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2(${f(g.mouth[0])}, ${f(g.mouth[1])}), ${f(g.mouth[2])}, ${f(z0)}, ${g.dark ?? "SNARL"});
  ${eyes.join("\n  ")}
#endif`;
};
const species = SPECIES.map((sp, i) => ({ ...sp, ph: i * 1.7, s: sp.scale ?? 1, cols: palette({ ...sp.cols, brow: [GRIN[sp.key].brow, 0, 0.5] }), eye: eyeOf(sp) }));
// a hero's pieces, by number: 0 torso (tail and gourd with it), 1 head, 2 right arm (weapon), 3 left arm, 4 right leg, 5 left leg. lost: 3 bits a piece (1 cut, 2 shattered, 3 melted, 4 burnt)
const glslWho = (sp, I) => {
  const k = sp.key, hip = sp.hip, HP = sp.head, A0 = [-sp.arm[0], sp.arm[1], sp.arm[2]], A1 = sp.arm, L0 = [-sp.leg[0], hip, sp.leg[1]], L1 = [sp.leg[0], hip, sp.leg[1]];
  const [wx, wy, wz, rx, ry, rz] = sp.weapon, WP = [-wx, wy, wz], WR = mul(mul(rot("x", rx), rot("y", -ry)), rot("z", -rz)), onTorso = sp.weaponOn === "torso", lift = onTorso ? 0 : sp.lift ?? 0.15;
  let code = "";
  // the head, with its ears on their own pivots
  const head = [...sp.headP];
  if (sp.earP) {
    const [ex, ey, ez, tilt] = sp.ear, Rz = rot("z", -tilt);
    code += piece(`${k}_ear`, sp.earP, sp.cols) + "\n";
    head.push({ t: "F", fn: `${k}_ear`, at: [ex, ey, ez], tilt, x2: 1, k: 0.02, balls: moved(sp.earP.flatMap(balls), Rz, [ex, ey, ez]) });
  }
  code += piece(`${k}_head`, head, sp.cols, sp.earP ? "\n  float tw = max(0.0, sin(UT * 1.3) - 0.85) * 2.0;" : "", grinCode(sp)) + "\n";
  code += piece(`${k}_torso`, sp.torso, sp.cols) + "\n" + piece(`${k}_arm`, sp.armP, sp.cols) + "\n" + piece(`${k}_leg`, sp.legP, sp.cols) + "\n" + piece(`${k}_weapon`, sp.weaponP, sp.cols) + "\n";
  if (sp.tailP) code += piece(`${k}_tail`, sp.tailP, sp.cols) + "\n";
  const fist = sp.grip && !onTorso ? grip(sp.grip, WR, WP) : null;
  // the frog's gourd, carried on the torso, comes into the paw in the eye, the paw cupped under its belly, the fingers curled up round it (user 04/12: « faudrait qu'elle tienne bien son arme »); the gourd's up between the arm's +z and its fingers (tilt), standing up in the eye
  const FG = onTorso && sp.fpGrip, GR = rot("x", FG?.tilt ?? 0), GP = FG && add(FG.c, sc(app(GR, FG.at), -1)), fpFist = FG ? grip(FG, GR, GP) : null;
  if (fist || fpFist) code += piece(`${k}_armg`, sp.armP.filter((p) => !p.dig && !p.hand), sp.cols) + "\n" + piece(`${k}_fist`, fist ?? fpFist, sp.cols) + "\n";
  // in the eye (FPV) the weapon shrinks round its grip (WS, the old paws' fp.wk), and a weapon carried on the torso (the frog's gourd) comes into the paw, at the hand, standing up in the eye
  code += `vec2 ${k}_arm0(vec3 l) { vec2 a = ${fist ? `S2(${k}_armg(vec3(-l.x, l.y, l.z)), ${k}_fist(l), K * 0.02)` : `${k}_arm(vec3(-l.x, l.y, l.z))`};${FG ? ` if (FPV) { vec3 g = (l - ${v3(FG.c)}) / WS; vec2 h = ${k}_fist(g + ${v3(FG.c)}); a = S2(${k}_armg(vec3(-l.x, l.y, l.z)), vec2(h.x * WS, h.y), K * 0.02); vec2 w = ${k}_weapon(${m3(GR)} * g + ${v3(FG.at)}); a = S2(a, vec2(w.x * WS, w.y), 0.0); }` : onTorso ? "" : ` vec2 w = ${k}_weapon(${m3(WR)} * (l - ${v3(WP)}) / WS); a = S2(a, vec2(w.x * WS, w.y), 0.0);`} return a; }\n`;
  // balls in each piece's own frame, for the bounds and for laying the cut pieces on the ground
  const bHead = head.flatMap(balls), bArm = sp.armP.flatMap(balls), bArm0 = [...mirror(bArm), ...(fist ? fist.flatMap(balls) : []), ...(onTorso ? [] : moved(sp.weaponP.flatMap(balls), WR, WP))], bLeg = sp.legP.flatMap(balls);
  // the cut pieces lie before the body, the head first, then the four limbs in a row: a limb on its back pointing at the camera (frame = (x, -z, y)), the head on its left cheek, crown to the right (frame = (-y, x, z))
  const bTorso = sp.torso.flatMap(balls), front = Math.max(...bTorso.map(([c, r]) => c[2] + r), ...bLeg.map(([c, r]) => c[2] + r + sp.leg[1])) + 0.06; // beyond the belly and the toes
  const lo = (bs, i) => Math.min(...bs.map(([c, r]) => c[i] - r)), hi = (bs, i) => Math.max(...bs.map(([c, r]) => c[i] + r));
  const limbs = [[2, bArm0], [4, mirror(bLeg)], [5, bLeg], [3, bArm]];
  const wide = limbs.reduce((t, [, bs]) => t + hi(bs, 0) - lo(bs, 0) + 0.05, -0.05), front2 = front + hi(bHead, 2) - lo(bHead, 2) + 0.05;
  const O = [[0, 0, 0], [-(lo(bHead, 1) + hi(bHead, 1)) / 2, hi(bHead, 0), front - lo(bHead, 2)]];
  let x = -wide / 2;
  limbs.forEach(([pc, bs]) => { O[pc] = [x - lo(bs, 0), -lo(bs, 2), front2 + hi(bs, 1)]; x += hi(bs, 0) - lo(bs, 0) + 0.05; });
  const bOf = [bTorso, bHead, bArm0, bArm, mirror(bLeg), bLeg], WRr = [0, sp.wr[0], sp.wr[1], sp.wr[1], sp.wr[2], sp.wr[2]];
  sp.tall = (hip + HP[1] + hi(bHead, 1)) * sp.s;
  sp.room = Math.max(wide, hi(bHead, 1) - lo(bHead, 1)) * sp.s; // the space this hero needs between its neighbours
  const drop = -lo(bTorso, 1) + 0.01; // with no leg left, the torso sits on the ground
  // what a death needs, in the hero's own units: height, back and front of the torso, the height to cut in two, the half width, a third of the torso
  const TALL = hip + HP[1] + hi(bHead, 1), ZB = -Math.min(...sp.torso.map((p) => reach(p, 2)[0])), ZF = Math.max(...sp.torso.map((p) => reach(p, 2)[1])), YC = hip + (lo(bTorso, 1) + hi(bTorso, 1)) / 2, XW = Math.max(hi(bTorso, 0), A1[0] + hi(bArm, 0)), XC = hi(bTorso, 0) / 3;
  const body = [...bTorso, [HP, around(bHead) + 0.02], [A0, around(bArm0)], [A1, around(bArm)], ...(sp.tailP ? [[sp.tail, around(sp.tailP.flatMap(balls))]] : []), ...(onTorso ? moved(sp.weaponP.flatMap(balls), WR, WP) : [])];
  const standing = [...moved(body, I3, [0, hip, 0]), ...moved(body, I3, [0, drop, 0]), [L0, around(bLeg)], [L1, around(bLeg)]], laidB = [1, 2, 3, 4, 5].map((pc) => [O[pc], around(bOf[pc])]);
  const B = hull([...standing, ...laidB]), BS = hull(standing), BL = hull(laidB); // all, the body alone (what a death moves), the pieces laid before it
  const RD = Math.hypot(...B.c) + TALL + Math.max(ZB, ZF, XW) + 1.6; // dead, it falls, rolls, a stone drops on it
  sp.rig = { I, HP, A0, A1, L0, L1, hip, drop, lift, TALL, ZB, ZF, YC, XW, XC, O, torsoW: hi(bTorso, 0), HZ: [lo(bHead, 2), hi(bHead, 2), hi(bHead, 1)], AL: -lo(bArm, 1), AW: (hi(bArm, 0) - lo(bArm, 0)) / 2, LR: (hi(bLeg, 0) - lo(bLeg, 0)) / 2 }; // HZ…LR: how far the head, arms and legs reach, for laying them limp on the ground (heros.js flop)
  // the numbers the shared body code reads for this hero, in tables
  const bTrunk = [...bTorso, ...(sp.tailP ? [[sp.tail, around(sp.tailP.flatMap(balls))]] : []), ...(onTorso ? moved(sp.weaponP.flatMap(balls), WR, WP) : [])];
  const AR = [around(bTrunk), around(bHead) + 0.02, around(bArm0), around(bArm), around(bLeg), around(bLeg)]; // a ball round each piece's pivot, holding it however it turns
  const PB = { 2: FG ? [...bArm0, ...fpFist.flatMap(balls), ...moved(sp.weaponP.flatMap(balls), GR, GP)] : bArm0, 3: bArm }; // the paws in the eye: their balls, those in sight bounded each frame (heros.js)
  sp.consts = { PH: { 2: hull(PB[2]), 3: hull(PB[3]) }, PB, G: [TALL, ZB, ZF, YC], G2: [XW, XC], rig: [hip, drop, lift, sp.ph], O, ST: [[0, 0, 0], HP, A0, A1, [L0[0], 0, L0[2]], [L1[0], 0, L1[2]]], B, BS, BL, RD, AR, CUT: [[bArm, 0.6, sp.wr[1]], [bLeg, 0.58, sp.wr[2]]].map(([bs, f, r]) => { const lb = bs.reduce((m, b) => (b[0][1] - b[1] < m[0][1] - m[1] ? b : m))[0]; return [lb.map((v) => v * f), r, lb.map((v) => v * (1 - f))]; }) }; // CUT: a lost arm (left) and leg leave a long stub (user 05/12: exaggerated, seen from afar): the cut point, the radius, the way on to the hand or foot
  code += `vec2 ${k}_trunk(vec3 l, float u) { vec2 b = ${k}_torso(l);${sp.tailP ? ` b = S2(b, ${k}_tail(yaw(l - ${v3(sp.tail)}, sin(u * 1.6) * 0.3)), K * 0.02);` : ""}${onTorso ? ` b = S2(b, ${k}_weapon(${m3(WR)} * (l - ${v3(WP)})), 0.0);` : ""} return b; }\n`;
  // the usual case, whole and unhurt, written out straight for this hero: much faster than the shared code with its tables
  const P = (pc, call, kk) => `a = S2(a, ${call} + vec2(0.0, ${1000 * (pc + 1)}.0), ${kk});`;
  code += `vec2 ${k}_alive(vec3 q, float u) {
  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)
  vec2 a = ${k}_trunk(Q * F[${I * 6}], u) + vec2(0.0, 1000.0);
  ${P(1, `${k}_head(Q * F[${I * 6 + 1}])`, "K * 0.03")}
  ${P(2, `${k}_arm0(Q * F[${I * 6 + 2}])`, "K * 0.02")}
  ${P(3, `${k}_arm(Q * F[${I * 6 + 3}])`, "K * 0.02")}
  ${P(4, `${k}_leg(Q * F[${I * 6 + 4}])`, "K * 0.02")}
  ${P(5, `${k}_leg(Q * F[${I * 6 + 5}])`, "K * 0.02")}
  return a;
}
`;
  return code;
};

// the code first (it measures each row of pieces), then the heroes side by side on an arc facing the camera, each given the room its pieces need
const WHO = species.map(glslWho).join("\n");
let SPAN;
{
  let x = 0;
  species.forEach((sp, i) => { if (i) x += (species[i - 1].room + sp.room) / 2 + 0.1; sp.x = x; });
  SPAN = x + (species[0].room + species[7].room) / 2;
  species.forEach((sp) => { sp.x -= x / 2; sp.z = -0.04 * sp.x * sp.x; sp.face = Math.atan2(-sp.x, 9 - sp.z); });
}
// the hits' kinds; each hit is 3 texels in its hero's row: (point, piece + 8·kind), (direction in, time), (a side axis, size), in its piece's frame
const HIT = { SHARD: 0, QUILL: 1, SLIT: 2, BURN: 3, DENT: 4, PIT: 5, FROST: 6, SPEAR: 7, GAPE: 8, HOLE: 9, PIN: 10, BITE: 11, DENTIER: 12, TATOU: 13 }, MAXHIT = 32, NPUD = 12;
const FS = /* glsl */ `#version 300 es
#ifndef GAME
#define GAME 0
#endif
#ifndef GRIN
#define GRIN 0
#endif
#ifndef SP
#define SP -1
#endif
precision highp float;
uniform vec2 R, OFF; uniform vec3 eye; uniform mat3 cam; uniform float T, K, fov;
uniform int LIVE; // which heroes are alive (a bit each): the living program draws them, the dying one the others (DEAD)
uniform vec3 LO, LX, LY; uniform float LT; uniform highp sampler2D SM; // the sun's view (smPass): its origin, its half box across, its texel in m (0: nothing in it)
uniform float SK; // the stumps' size, 1 in the world (unset, 0, reads as 1), bigger on the HUD doll to be seen
uniform int lost[8], hN[8], npud, pickMode, ZERO; uniform vec4 die[8], pud[${NPUD}], pq[${NPUD}]; uniform float ua[8]; uniform vec3 pro, prd; uniform highp sampler2D HT;
uniform int hR[48]; uniform vec4 HS[48]; // per hero and piece: its hits' range in the row (start | end << 8), and a ball round what sticks out of them
uniform vec4 CB[8], CE[8]; uniform highp sampler3D SDF; uniform int bakeI, bakeZ; // the settled dead, measured once: per hero the grid's centre and half size in its frame, and the margin to take off (0: no grid)
uniform vec3 KD[8]; // per dying hero: toward its killer, in its frame (0: none; the eyes left behind stare at it)
uniform vec4 KB[8], FL[8], BT[48]; uniform int pk[${NPUD}]; // per hero: its lean (direction x z, angle), its flash (colour, strength), where a blast throws each piece (x y z, height); per puddle: 1 blood
uniform vec4 EC[8], FH[8], FW[8]; // per hero: its region colour (display), its fire's middle (world) and seed, its fire's width, height, strength and beam's height
uniform mat3x4 F[48], HM[8]; // per hero and piece: from the hero's frame (its units) to the piece's, rows [M | t] (its pose); per hero: from the world to its frame (metres)
uniform vec4 HB[32]; // the heroes' balls in the world, four a hero (its parts, as they fall), radius 0 if unused
out vec4 o;
#if GAME
uniform float FPW; // the weapon's scale in the paws in the eye (0, unset, reads as 1)
uniform int fly[8]; // the cut pieces flying off, thrown by the game where it likes (a bit a piece, 1..5; their frames in F); 64: the player's paws in the first person, nothing else
uniform vec3 SUN; uniform vec3 FOGC; uniform vec2 FOGR; uniform float CN, CF; // in the game (maquettes/heros.js): its sun, its fog (colour, near, far), its camera's near and far
vec3 tone(vec3 c); // and its film curve, written by the game
#else
const vec3 SUN = normalize(vec3(-0.45, 0.75, 0.55));
#endif
const vec3 PAL[${PAL.length}] = vec3[](${PAL.map(v3).join(", ")});
const vec3 PROP[${PROP.length}] = vec3[](${PROP.map(v3).join(", ")});
${Object.entries({ WOUND, BONE, ...GM }).map(([n, v]) => `const float ${n} = ${v}.0;`).join("\n")}
// ZERO stays 0: a loop bounded by it is not unrolled, so map is written once per caller
bool FPV = false; float WS = 1.0; // drawing the player's paws in the eye, and their weapon's scale there (flung)
int HI, HN; float UT; bool XE = false; float XG = 0.0; // the hero being drawn: its row of hits, its clock, dead or not; XG: 1e3 once its eyes have popped out (no X left on the face)
#if DEAD
float SUR = 0.0; // the surprise at the end of the stun (user 03/12: underreaction, then it understands): its eyes 30 % bigger, an « o » mouth, kept as it falls
#define EYEUP(d, x) ((d) - SUR * (x))
#else
#define EYEUP(d, x) (d)
#endif
// which heroes map looks at: only those whose balls the ray (or the point) comes near, the others cannot change what it sees
uint MASK = 255u;
const float CT = 0.03; // under this distance (world), the grid is not trusted: the body is measured. Above every hit test
// pen: how wide round a ball still counts, along the ray (a soft shadow's penumbra)
#if SP >= 0
const int HB0 = SP * 4, HBN = 4; // one species a program (heros.js): its own four balls alone
#else
const int HB0 = 0, HBN = 32;
#endif
uint sel(uint m) {
#if SP >= 0
  m &= 1u << uint(SP);
#endif
#if DEAD
  return m & ~uint(LIVE) & 255u;
#else
  return m & uint(LIVE);
#endif
}
uint rayMask(vec3 ro, vec3 rd, float far, float pen) {
  uint m = 0u;
  for (int k = HB0 + ZERO; k < HB0 + HBN; k++) { vec4 b = HB[k]; if (b.w <= 0.0) continue; vec3 oc = b.xyz - ro; float tc = clamp(dot(oc, rd), 0.0, far); if (length(oc - rd * tc) < b.w + (tc + b.w) * pen) m |= 1u << uint(k >> 2); }
  return sel(m);
}
uint pointMask(vec3 p, float r) { uint m = 0u; for (int k = HB0 + ZERO; k < HB0 + HBN; k++) { vec4 b = HB[k]; if (b.w > 0.0 && length(p - b.xyz) < b.w + r) m |= 1u << uint(k >> 2); } return sel(m); }

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vnoise(vec2 p) { vec2 i = floor(p), f = fract(p), u = f * f * (3.0 - 2.0 * f); return mix(mix(hash(i), hash(i + vec2(1, 0)), u.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), u.x), u.y); }
float smin(float a, float b, float k) { if (k <= 0.0) return min(a, b); float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }
float smax(float a, float b, float k) { return -smin(-a, -b, k); }
float sq(float x) { return x * x; }
vec2 S(vec2 a, float d, float m, float k) { return vec2(smin(a.x, d, k), d < a.x ? m : a.y); }
vec2 S2(vec2 a, vec2 b, float k) { return vec2(smin(a.x, b.x, k), b.x < a.x ? b.y : a.y); }
float sdEll(vec3 p, vec3 r) { float k0 = length(p / r), k1 = length(p / (r * r)); return k0 * (k0 - 1.0) / k1; }
float sdRBox(vec3 p, vec3 b, float r) { vec3 q = abs(p) - b + r; return length(max(q, 0.0)) + min(max(q.x, max(q.y, q.z)), 0.0) - r; }
float sdRC(vec3 p, vec3 a, vec3 b, float r1, float r2) {
  vec3 ba = b - a; float l2 = dot(ba, ba), rr = r1 - r2, a2 = l2 - rr * rr, il2 = 1.0 / l2;
  vec3 pa = p - a; float y = dot(pa, ba), z = y - l2; vec3 xv = pa * l2 - ba * y;
  float x2 = dot(xv, xv), y2 = y * y * l2, z2 = z * z * l2, k = sign(rr) * rr * rr * x2;
  if (sign(z) * a2 * z2 > k) return sqrt(x2 + z2) * il2 - r2;
  if (sign(y) * a2 * y2 < k) return sqrt(x2 + y2) * il2 - r1;
  return (sqrt(x2 * a2 * il2) + y * rr) * il2 - r1;
}
// a cylinder or a cone frustum, half height h, radius r1 at the bottom and r2 at the top (Inigo Quilez's)
float sdCCone(vec3 p, float h, float r1, float r2) {
  vec2 q = vec2(length(p.xz), p.y), k1 = vec2(r2, h), k2 = vec2(r2 - r1, 2.0 * h);
  vec2 ca = vec2(q.x - min(q.x, (q.y < 0.0) ? r1 : r2), abs(q.y) - h), cb = q - k1 + k2 * clamp(dot(k1 - q, k2) / dot(k2, k2), 0.0, 1.0);
  float s = (cb.x < 0.0 && ca.y < 0.0) ? -1.0 : 1.0;
  return s * sqrt(min(dot(ca, ca), dot(cb, cb)));
}
#if GRIN
// the feats' leer (grinCode): v turned by -a
vec2 rot2(vec2 v, float a) { float c = cos(a), s = sin(a); return vec2(c * v.x + s * v.y, -s * v.x + c * v.y); }
// a lid: the cap of the ellipsoid (centre c, radii r) round the eye above the line at k·r.y, in the eye turned by tilt; lidLo: below -k·r.y
vec2 lid(vec3 q, vec2 a, vec3 c, vec3 r, float tilt, float k, float m) { vec3 e = q - c; return S(a, max(sdEll(e, r), k * r.y - rot2(e.xy, tilt).y), m, 0.012); }
vec2 lidLo(vec3 q, vec2 a, vec3 c, vec3 r, float tilt, float k, float m) { vec3 e = q - c; return S(a, max(sdEll(e, r), rot2(e.xy, tilt).y + k * r.y), m, 0.012); }
// a brow 12 mm proud of the skin (hx: the head there, z0: only on its front): middle c, half length l, half thickness th at its thick end (toward the nose), arch A, turned by tilt
vec2 brow(vec3 q, vec2 a, float hx, vec2 c, float l, float th, float A, float tilt, float side, float z0, float m) {
  vec2 p = rot2(q.xy - c, tilt); float s = clamp(side * p.x / l, -1.0, 1.0);
  float d2 = max(abs(p.y - A * (1.0 - s * s)) - th * mix(1.0, 0.15, s * 0.5 + 0.5), abs(p.x) - l) * 0.7;
  return S(a, max(d2, max(hx - 0.012, z0 - q.z)), m, 0.0);
}
// the mouth's edges across it (s: -1 left corner, 1 right corner, the right one higher)
float gU(float s, float h, float up) { float t = s * 0.5 + 0.5; return -0.3 * t * (1.0 - t) * h + t * t * up; }
float gL(float s, float h, float up) { float t = s * 0.5 + 0.5; return t * t * up - 0.85 * h * (1.0 - s * s) * (1.0 + 0.2 * s); }
// a wide lopsided mouth dug 3 cm into the skin (in its normal's way, so it follows the face), uneven white teeth hanging from its upper edge flush with the lips, a tongue low in it
vec2 grinMouth(vec3 q, vec2 a, float hx, vec2 M, float W, float z0, float dark) {
  float h = min(W * 0.34, 0.075), up = h * 0.53, D = 0.03; vec2 p = q.xy - M; float s = clamp(p.x / (W * 0.5), -1.0, 1.0), front = z0 - q.z;
  float m2 = max(max(max(gL(s, h, up) - p.y, p.y - gU(s, h, up)) * 0.6, abs(p.x) - W * 0.5), front);
  float cut = min(-m2, hx + D); if (cut > a.x) a = vec2(cut, dark);
  float n = max(8.0, floor(W / 0.026 + 0.5)), sp = 0.8 * W / n, i = clamp(floor(((s * 0.5 + 0.5) - 0.1) / 0.8 * n), 0.0, n - 1.0); // one tooth every ~2.6 cm
  float sc = (0.1 + 0.8 * (i + 0.5) / n) * 2.0 - 1.0, top = gU(sc, h, up), th = min(sp * (1.25 + 0.3 * sin(i * 2.7)), (top - gL(sc, h, up)) * 0.7); // never hanging out of a thin corner
  vec2 b = abs(p - vec2(sc * W * 0.5, top - th * 0.5 + 0.002)) - vec2(sp * 0.45, th * 0.5) + 0.003;
  a = S(a, max(max(length(max(b, 0.0)) + min(max(b.x, b.y), 0.0) - 0.003, hx + 0.003), front), TEETH, 0.0);
  vec2 g = (p - vec2(W * 0.06, -h * 0.52)) / vec2(W * 0.15, h * 0.2);
  return S(a, max(max((length(g) - 1.0) * min(W * 0.15, h * 0.2), hx + D * 0.6), front), TONGUE, 0.0);
}
#endif
// a dead eye: two crossed bars in the xy plane
float sdX(vec3 p, float s) { vec2 r = vec2(p.x + p.y, p.x - p.y) * 0.7071; vec3 h = vec3(s, s * 0.24, s * 0.4); return min(sdRBox(vec3(r, p.z), h, s * 0.18), sdRBox(vec3(r.y, r.x, p.z), h, s * 0.18)); }
vec3 yaw(vec3 q, float a) { float c = cos(a), s = sin(a); return vec3(c * q.x - s * q.z, q.y, s * q.x + c * q.z); }
vec3 roll(vec3 q, float a) { float c = cos(a), s = sin(a); return vec3(c * q.x - s * q.y, s * q.x + c * q.y, q.z); }
vec3 rx(vec3 q, float a) { float c = cos(a), s = sin(a); return vec3(q.x, c * q.y - s * q.z, s * q.y + c * q.z); }
float plinth(vec3 p) { vec2 d = vec2(length(p.xz * vec2(${f(5.6 / (SPAN / 2 + 1.3))}, 1.6)) - 5.6, abs(p.y + 0.18) - 0.06); return (min(max(d.x, d.y), 0.0) + length(max(d, 0.0)) - 0.12) * 0.6; }
// a cartoon bone sticking out of a cut: a shaft from inside the flesh along d, ending in two knobs
float boneOut(vec3 l, vec3 d, float r) {
  vec3 tip = d * r, s = normalize(cross(d, abs(d.y) > 0.9 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0))) * r * 0.24;
  return min(sdRC(l, -d * r * 0.4, tip, r * 0.25, r * 0.21), min(length(l - tip - s), length(l - tip + s)) - r * 0.21);
}
// the flesh round it: a round cushion bulging out of the cut
float fleshOut(vec3 l, vec3 d, float r) { return sdRC(l, -d * r * 0.3, d * r * 0.15, r * 0.62, r * 0.5); }
float stump(int c, bool core) { return c == 1 ? (core ? BONE : WOUND) : c == 2 ? (core ? BONE : ICE) : c == 3 ? (core ? BONE : ACIDB) : (core ? EMBER : CHAR); }

// the wounds on one piece, l in that piece's frame. Holes and cuts carve, things stuck add, burns and frost paint.
// Long things stuck in (quills, shards, harpoons) are always measured exactly: a rough bound round them darkened the ground in rings, through the shadows.
// Small ones (blisters, crystals) only shorten the step by their reach when far.
// the owl's tattoo quill (user 05/12): a pictogram per piece, in a 2-unit box, strokes as 2D distances
float sg(vec2 p, vec2 a, vec2 b) { vec2 pa = p - a, ba = b - a; return length(pa - ba * clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0)); }
float eo(vec2 p, vec2 r) { return abs((length(p / r) - 1.0) * min(r.x, r.y)); } // an ellipse's outline
float picto(int pc, vec2 p) {
  if (pc == 1) { vec2 m = vec2(abs(p.x), p.y); // the head: a handlebar moustache and one brow across both eyes
    float d = min(min(sg(m, vec2(0.0, -0.3), vec2(0.42, -0.44)), sg(m, vec2(0.42, -0.44), vec2(0.76, -0.36))), min(sg(m, vec2(0.76, -0.36), vec2(0.9, -0.1)), sg(m, vec2(0.9, -0.1), vec2(0.76, 0.0))));
    d -= 0.06 * max(0.0, 1.0 - m.x * 2.5); // fat in its middle
    return min(d, max(abs(p.y - 0.95 - 0.08 * sin(p.x * 7.0) + 0.1 * p.x * p.x) - 0.05, abs(p.x) - 0.82)); }
  if (pc == 0) { float r = length(p); return min(min(abs(r - 0.85), abs(r - 0.5)), max(r - 0.18, 0.0)); } // the torso: a target
  if (pc == 3) return min(min(eo(p - vec2(0.0, -0.58), vec2(0.66, 0.22)), eo(p - vec2(0.04, -0.24), vec2(0.46, 0.18))), min(min(eo(p - vec2(0.08, 0.04), vec2(0.28, 0.15)), sg(p, vec2(0.18, 0.16), vec2(0.06, 0.34))), // the left arm: a heap of dung, steaming
    min(max(abs(p.x + 0.3 - 0.07 * sin(p.y * 13.0)), abs(p.y - 0.7) - 0.22), max(abs(p.x - 0.42 - 0.07 * sin(p.y * 13.0 + 2.0)), abs(p.y - 0.66) - 0.2))));
  if (pc == 2) { float r = length(p - vec2(0.18, 0.08)); // the right arm: a snail, its shell rolled up, its feelers out
    float d = min(min(abs(r - 0.5), abs(r - 0.26)), max(r - 0.07, 0.0));
    d = min(d, min(sg(p, vec2(-0.82, -0.45), vec2(0.8, -0.45)), sg(p, vec2(-0.82, -0.45), vec2(-0.72, -0.12))));
    return min(d, min(min(sg(p, vec2(-0.72, -0.12), vec2(-0.9, 0.24)), sg(p, vec2(-0.72, -0.12), vec2(-0.56, 0.26))), min(length(p - vec2(-0.9, 0.24)), length(p - vec2(-0.56, 0.26))) - 0.05)); }
  if (pc == 5) { vec2 b = abs(p - vec2(0.06, 0.28)) - vec2(0.38, 0.3); // the left leg: a thumb down
    float d = abs(length(max(b, 0.0)) + min(max(b.x, b.y), 0.0) - 0.08);
    d = min(d, abs(sg(p, vec2(-0.2, -0.05), vec2(-0.2, -0.78)) - 0.13));
    return min(d, min(sg(p, vec2(0.02, 0.4), vec2(0.4, 0.4)), sg(p, vec2(0.02, 0.18), vec2(0.4, 0.18)))); }
  vec2 m = vec2(abs(p.x), p.y) - vec2(0.36, 0.12); m = vec2(m.x * 0.97 - m.y * 0.24, m.x * 0.24 + m.y * 0.97); // the right leg: a dunce's donkey ears
  return min(min(eo(m, vec2(0.22, 0.72)), eo(m + vec2(0.0, 0.08), vec2(0.08, 0.44))), sg(p, vec2(-0.62, -0.72), vec2(0.62, -0.72)));
}
vec2 hurt(vec2 a, vec3 l, int pc, float off) {
  int rg = hR[HI * 6 + pc];
  for (int s = rg & 255; s < (rg >> 8); s++) { // the row is sorted by piece; i, the hit's rank among all, seeds its noise
    vec4 A = texelFetch(HT, ivec2(s * 3, HI), 0);
    int code = int(A.w + 0.5), kind = (code / 8) % 16, i = code / 128;
    vec4 B = texelFetch(HT, ivec2(s * 3 + 1, HI), 0), C3 = texelFetch(HT, ivec2(s * 3 + 2, HI), 0);
    vec3 P = A.xyz, D = B.xyz, U = C3.xyz, W = cross(D, U), r = l - P;
    float age = T - B.w, sz = C3.w, e = length(r), al = dot(r, D), pd = length(r - D * al);
    if (kind == 0 || kind == 8 || kind == 9) { // a hole right through, along the shot
      float rad = kind == 0 ? 0.022 : kind == 9 ? 0.03 : sz;
      if (pd < rad + 0.05) { a.x = max(a.x, rad - pd); if (pd < rad * 1.5 + 0.006) a.y = off + (kind == 8 ? FROST : WOUND);
        if (kind == 8 && pc == 0 && pd < rad) { vec3 Wr = normalize(cross(D, vec3(0.0, 1.0, 0.0)) + 1e-4), Ur = cross(Wr, D); // the ribs across the gape, level, just under the skin, broken off at its rim
          for (int k = 0; k < 4; k++) { float v = (float(k) - 1.5) * rad * 0.46, hw = sqrt(max(rad * rad - v * v, 0.0)) * (k == 1 ? 0.55 : 1.0); vec3 c = P + Ur * v + D * 0.035;
            a = S(a, sdRC(l, c - Wr * hw, c + Wr * (k == 2 ? hw * 0.4 : hw), 0.012, 0.01), off + BONE, 0.004); } } }
      if (kind == 0) { float rr = 0.025 * clamp(1.0 - age / 5.0, 0.0, 1.0); // the shard, stuck, melting away
        if (rr > 0.002) a = S(a, sdRC(l, P - D * 0.09, P + D * 0.04, rr, rr * 0.15), off + ICE, 0.0); }
      if (kind == 8) { // the harpoon through the gape, its ice head out the back
        a = S(a, sdRC(l, P - D * 0.9, P + D * 0.85, 0.025, 0.025), off + WOODC, 0.0); a = S(a, sdRC(l, P + D * 0.82, P + D * 1.1, 0.06, 0.006), off + ICE, 0.0); }
    } else if (kind == 1) { // a quill stuck in, a ring of blood round it
      if (e < 0.028) a.y = off + WOUND; a = S(a, sdRC(l, P - D * 0.3, P + D * 0.03, 0.02, 0.003), off + QUILLC, 0.0); // as thick as the shot itself (0.012 went under a pixel on the HUD doll, audit 03/12)
    } else if (kind == 2) { // a slit, across the side axis
      if (e < 0.1 * sz + 0.03) { float h = sdEll(vec3(dot(r, U), dot(r, W), al), vec3(0.09, 0.014, 0.04) * sz); a.x = max(a.x, -h); if (h < 0.012) a.y = off + (al > 0.022 * sz && (pc != 0 || fract(l.y * 18.0) < 0.45) ? BONE : WOUND); } // at its bottom, the bone (on the chest, ribs)
    } else if (kind == 3) { // a burn spreading, embers glowing in it a while
      float rb = (0.05 + 0.1 * clamp(age / 1.5, 0.0, 1.0)) * sz;
      if (e < rb * 1.3) { float n = vnoise(l.xy * 30.0 + l.z * 11.0 + float(i)); if (e < rb * (0.75 + 0.5 * n)) a.y = off + (n > 0.7 && age < 8.0 ? EMBER : CHAR); }
    } else if (kind == 4) { // a dent, bruised
      float Rr = 0.06 * sz;
      if (e < Rr * 1.6) { a.x = smax(a.x, -(length(r + D * Rr * 0.55) - Rr), 0.015); if (e < Rr * 1.3) a.y = off + BRUISE; }
    } else if (kind == 5) { // acid digging a pit down to the bone, blisters bubbling round
      float rp = mix(0.03, 0.06, clamp(age, 0.0, 1.0)) * sz;
      if (e < rp + 0.06) {
        a.x = max(a.x, rp - e); if (e < rp + 0.015) a.y = off + (al > rp * 0.45 ? BONE : ACIDB);
        for (int k = 0; k < 3; k++) { float an = float(k) * 2.094 + float(i); a = S(a, length(l - P - (U * cos(an) + W * sin(an)) * (rp + 0.022) + D * 0.004) - 0.012 * (1.0 + 0.3 * sin(T * 6.0 + an * 3.0)), off + ACID, 0.01); }
      } else a.x = min(a.x, e - rp - 0.04);
    } else if (kind == 6) { // frost spreading, three ice crystals out of the wound
      float rf = 0.22 * clamp(age / 0.8, 0.0, 1.0) * sz;
      if (e < rf * 1.2 && e < rf * (0.8 + 0.4 * vnoise(l.xy * 18.0 + l.z * 7.0))) a.y = off + FROST; // paint only: no bound needed
      if (e < 0.14) for (int k = 0; k < 3; k++) { float an = float(k) * 2.094; vec3 s = U * cos(an) + W * sin(an), c = P + s * 0.03; a = S(a, sdRC(l, c + D * 0.01, c + normalize(s * 0.8 - D) * 0.08 * min(age / 0.3 + 0.2, 1.0), 0.018, 0.002), off + ICE, 0.0); }
      else a.x = min(a.x, e - 0.12);
    } else if (kind == 10) { // the voodoo doll's pin (user 05/12): a third of it in the body, a round head, a ring of blood round it, a drop running down
      float ring = 0.026 + 0.012 * vnoise(vec2(dot(r, U), dot(r, W)) / max(e, 1e-4) * 1.7 + float(i) * 3.1), run = 0.075 * clamp(age / 2.5, 0.0, 1.0);
      vec3 dn = normalize(vec3(0.0, -1.0, 0.0) + D * D.y + 1e-4); float dl = dot(r, dn), dw = length(r - dn * dl - D * al);
      if (e < ring) a.y = off + (e < 0.016 ? BLOODP : WOUND);
      if (abs(al) < 0.03 && ((dl > 0.0 && dl < run && dw < 0.007 * (1.0 - 0.4 * dl / 0.075)) || (run > 0.01 && length(r - dn * run - D * al) < 0.0095))) a.y = off + WOUND;
      a = S(a, sdRC(l, P - D * 0.107, P + D * 0.053, 0.0055, 0.0035), off + PINSTEEL, 0.0); a = S(a, length(l - P + D * 0.117) - 0.019, off + PINHEAD, 0.0);
    } else if (kind == 11) { // the rabid squirrel's bite (user 05/12): a chunk of flesh torn out, the teeth's scallops round its rim, raw meat inside, blood round it and running
      if (e < 0.11) {
        vec3 q = vec3(dot(r, U), dot(r, W), al);
        float h = sdEll(q - vec3(0.0, 0.0, 0.008), vec3(0.04, 0.028, 0.026));
        for (int k = 0; k < 6; k++) { float an = float(k) * 1.0472 + float(i) * 0.7; h = min(h, length(q - vec3(cos(an) * 0.037, sin(an) * 0.027, 0.002)) - 0.0085 - 0.003 * hash(vec2(float(k), float(i)))); } // the tooth marks, uneven
        a.x = max(a.x, -h);
        float n = vnoise(vec2(dot(r, U), dot(r, W)) / max(e, 1e-4) * 1.9 + float(i) * 2.3), run = 0.09 * clamp(age / 3.0, 0.0, 1.0);
        vec3 dn = normalize(vec3(0.0, -1.0, 0.0) + D * D.y + 1e-4); float dl = dot(r, dn), dw = length(r - dn * dl - D * al);
        if (h < 0.004) a.y = off + (al > 0.02 ? BLOODP : al > 0.009 ? WOUND : GUTS); // the meat, darker deep in
        else if (h < 0.01 + 0.012 * n) a.y = off + BLOODP; // a smear round the rim
        if (abs(al) < 0.03 && h > 0.0 && ((dl > 0.0 && dl < run && dw < 0.009 * (1.0 - 0.4 * dl / 0.09)) || (run > 0.012 && length(r - dn * run - D * al) < 0.011))) a.y = off + WOUND;
      }
    } else if (kind == 12) { // the walrus' wind-up dentures (user 05/12): its two tusks' deep holes side by side, the small teeth's arc under them, bruised round, blood running from each hole
      if (e < 0.11) {
        vec2 s2 = vec2(dot(r, U), dot(r, W)); float n = vnoise(s2 / max(e, 1e-4) * 1.6 + float(i) * 1.9), h = 1e3;
        for (int k = 0; k < 2; k++) h = min(h, max(length(s2 - vec2(k == 0 ? -0.026 : 0.024, 0.014)) - 0.011, al - 0.06)); // the tusks, 6 cm in
        for (int k = 0; k < 5; k++) { float an = (float(k) - 2.0) * 0.36; h = min(h, length(vec3(s2 - vec2(sin(an) * 0.05, 0.036 - cos(an) * 0.05), al)) - 0.0075); } // the little teeth
        a.x = max(a.x, -h);
        if (h < 0.003) a.y = off + (al > 0.012 ? BLOODP : WOUND); else if (h < 0.009) a.y = off + WOUND; else if (e < 0.05 + 0.015 * n) a.y = off + BRUISE;
        vec3 dn = normalize(vec3(0.0, -1.0, 0.0) + D * D.y + 1e-4); float run = 0.08 * clamp(age / 2.5, 0.0, 1.0);
        for (int k = 0; k < 2; k++) { vec3 r2 = r - U * (k == 0 ? -0.026 : 0.024) - W * 0.014; float dl = dot(r2, dn), dw = length(r2 - dn * dl - D * dot(r2, D));
          if (abs(al) < 0.03 && ((dl > 0.0 && dl < run && dw < 0.006) || (run > 0.01 && length(r2 - dn * run - D * dot(r2, D)) < 0.008))) a.y = off + WOUND; }
      }
    } else if (kind == 13) { // the owl's tattoo (user 05/12): a pictogram for an insult, its own per piece, cut as a red groove with dark lips, drawn left to right in half a second, a drop running
      float g = 0.05 * (pc == 0 ? 2.0 : pc == 1 ? 1.4 : FPV ? 0.65 : 1.05), w = FPV ? 0.14 : 0.11; // in the eye smaller and bolder, wrapping round the edges: Glagla's flippers are thin (user 05/12) // big enough to read across the arena (face shots 05/12)
      vec3 up = normalize(vec3(0.0, 1.0, 0.0) - D * D.y + 1e-4) * (FPV ? -1.0 : 1.0), rt = cross(D, up); vec2 p2 = vec2(dot(r, rt), dot(r, up)) / g; // in the eye the forearm points away, its shoulder down the screen: a half turn, or the snail and the dung read upside down (user 05/12)
      if (al > (FPV ? -0.05 : -0.02) && al < (FPV ? 0.1 : 0.045) && max(abs(p2.x), abs(p2.y)) < 1.4 && p2.x < age * 4.4 - 1.1) {
        float d = picto(pc, p2);
        if (d < w * 2.2 && d >= w) a.y = off + TRAW; // raw skin round the lines, bleeding (user 05/12: the outline red for the blood, not a white canvas)
        if (d < w) { a.x = max(a.x, -max((d - w) * g, al - 0.0025)); a.y = off + (d < w * 0.7 ? (pc == 1 ? TMOUST : pc == 0 ? TTARGET : pc == 3 ? TDUNG : pc == 2 ? TSNAIL : pc == 5 ? TTHUMB : TEARS) : BLOODP); } // each drawing in its own colour, its groove's lips dark blood
      }
      vec3 dn = -up, r2 = r + up * g * 0.85; float dl = dot(r2, dn), dw = length(r2 - dn * dl - D * dot(r2, D)), run = 0.06 * clamp((age - 0.5) / 2.5, 0.0, 1.0);
      if (abs(al) < 0.03 && ((dl > 0.0 && dl < run && dw < 0.005) || (run > 0.01 && length(r2 - dn * run - D * dot(r2, D)) < 0.0075))) a.y = off + WOUND;
    } else if (kind == 7) { // the harpoon's shaft, stuck
      a = S(a, sdRC(l, P + D * 0.04, P - D * 0.85, 0.02, 0.02), off + WOODC, 0.0);
    }
  }
  return a;
}

// ---- deaths. A dead body in up to three parts: each part is the body seen through a move (falling, rolling, squashed), kept to its side of a cut.
// G = (height, back, front, the height to cut in two), G2 = (half width, a third of the torso)
float squash(int dk, float t) { return dk == 8 ? 1.0 - 0.88 * smoothstep(0.0, 2.0, t) : dk == 9 ? 1.0 - 0.9 * clamp(t / 0.12, 0.0, 1.0) : 1.0; }
// falling on its back (dir 1) or face (-1) round a pivot on the ground at z
vec3 fallq(vec3 q, float t, float dir, float z, float delay, float dur) { vec3 P = vec3(0.0, 0.0, z); return rx(q - P, dir * 1.5708 * sq(clamp((t - delay) / dur, 0.0, 1.0))) + P; }
vec3 dpart(vec3 q, int dk, float t, int j, vec4 G, vec2 G2, out float clip, out float ks) {
  clip = -1e3; ks = 1.0;
  if (dk == 1) return fallq(q, t, -1.0, G.z, 0.1, 0.7);
  if (dk == 2) return fallq(q, t, 1.0, -G.y, 0.05, 0.35);
  if (dk == 3 || dk == 10) return fallq(q, t, 1.0, -G.y, dk == 3 ? 0.2 : 0.35, 0.7);
  if (dk == 5) { // in two at the waist: the legs topple forward, the top folds back and drops
    if (j == 0) { vec3 r = fallq(q, t, -1.0, G.z, 0.9, 0.6); clip = r.y - G.w; return r; }
    vec3 P = vec3(0.0, G.w, -G.y), r = rx(q + vec3(0.0, G.w * sq(clamp((t - 0.3) / 0.35, 0.0, 1.0)), 0.0) - P, 1.5 * smoothstep(0.05, 0.5, t)) + P;
    clip = G.w - r.y; return r;
  }
  if (dk == 6) { // in three slices: the middle falls back, the sides roll away
    if (j == 1) { vec3 r = fallq(q, t, 1.0, -G.y, 0.15, 0.6); clip = abs(r.x) - G2.y; return r; }
    float sg = j == 0 ? 1.0 : -1.0; vec3 P = vec3(sg * G2.x, 0.0, 0.0), r = roll(q - P, sg * 1.55 * sq(clamp((t - 0.05) / 0.55, 0.0, 1.0))) + P;
    clip = G2.y - sg * r.x; return r;
  }
  if (dk == 8 || dk == 9) { // melting or flattened: shorter, wider, wobbling while it melts
    float kk = squash(dk, t), w = 1.0 + (1.0 - kk) * (dk == 8 ? 0.9 : 0.6); ks = kk * (dk == 8 ? 0.8 : 1.0);
    vec3 r = vec3(q.x / w, q.y / kk, q.z / w); if (dk == 8) r.x += sin(q.y * 9.0 + t * 5.0) * 0.03 * (1.0 - kk); return r;
  }
  return q;
}
vec2 dpaint(vec2 b, vec3 qj, float clip, int dk, float t, vec4 G, vec2 G2) {
  if (clip > b.x) b = vec2(clip, vnoise(qj.xy * 17.0 + qj.z * 13.0) > 0.62 ? GUTS : WOUND); // the cut face (its bones: cutBones)
  if (dk == 4) { // ice climbs up, then cracks
    float n = vnoise(qj.xy * 7.0 + qj.z * 3.0);
    if (qj.y < G.x * 1.15 * smoothstep(0.0, 0.5, t) + (n - 0.5) * 0.1) { b = vec2(b.x - 0.012, ICE); if (t > 1.0 && abs(vnoise(qj.xy * 13.0 + qj.z * 5.0 + 3.0) - 0.5) < 0.035 * smoothstep(1.0, 1.6, t)) b.y = CRACK; }
  }
  if (dk == 7) { // charred from the feet up, then crumbling from the top
    float n = vnoise(qj.xy * 16.0 + qj.z * 7.0), top = G.x * 1.1 * (1.0 - smoothstep(1.3, 2.6, t)) + (vnoise(qj.xz * 9.0) - 0.5) * 0.15;
    if (qj.y < G.x * 1.15 * smoothstep(0.0, 0.6, t)) b.y = n > 0.7 ? EMBER : CHAR;
    if (qj.y - top > b.x) b = vec2(qj.y - top, n > 0.5 ? EMBER : CHAR);
  }
  if (dk == 8 && vnoise(qj.xy * 9.0 + qj.z * 4.0) < smoothstep(0.0, 1.6, t) * 0.9) b.y = GOO;
  return b;
}
// what a melted hero leaves: a skull, two crossed bones, two eyes, the scarf, rising out of the puddle
vec2 remains(vec3 q, float t) {
  vec3 r = q - vec3(0.0, mix(-0.25, 0.0, smoothstep(1.0, 2.2, t)), 0.0);
  float bd = length(r) - 0.42; if (bd > 0.1) return vec2(bd, 0.0);
  vec3 s = r - vec3(0.02, 0.08, 0.02), se = vec3(abs(s.x) - 0.038, s.y - 0.005, s.z - 0.085);
  float d = smin(sdEll(s, vec3(0.1, 0.085, 0.11)), sdRBox(s - vec3(0.0, -0.06, 0.06), vec3(0.055, 0.03, 0.04), 0.02), 0.03);
  d = max(d, 0.026 - length(se));
  vec2 a = vec2(d, length(se) < 0.034 ? XEYE : BONE);
  for (int k = 0; k < 2; k++) { vec3 ax = vec3(sin(k == 0 ? 0.7 : -0.7), 0.0, cos(0.7)) * 0.15, c = vec3(0.0, 0.03, -0.1); // two crossed bones behind
    a = S(a, min(sdRC(r, c - ax, c + ax, 0.017, 0.017), min(length(r - c - ax) - 0.028, length(r - c + ax) - 0.028)), BONE, 0.015); }
  for (int k = 0; k < 2; k++) { vec3 c = k == 0 ? vec3(0.2, 0.035, 0.12) : vec3(-0.16, 0.035, 0.17), e = r - c; // the eyes, rolled away, looking up
    a = S(a, length(e) - 0.035, length(e.xz) < 0.016 && e.y > 0.0 ? XEYE : EYEWHITE, 0.0); }
  a = S(a, sdEll(r - vec3(-0.15, 0.012, -0.12), vec3(0.13, 0.018, 0.08)), SCARF, 0.0);
  return a;
}
// thrown h over its start, landing on P1 and bouncing twice; s: the share of the way done (heroBalls has the same)
vec3 toss(vec3 P0, vec3 P1, float h, float t, out float s) {
  t = max(t, 0.0); float vy = sqrt(19.6 * h), t1 = (vy + sqrt(vy * vy + 19.6 * max(P0.y - P1.y, 0.0))) / 9.8, y;
  if (t < t1) { y = P0.y + vy * t - 4.9 * t * t; s = 0.8 * t / t1; }
  else if (t < t1 + 0.35) { float k = (t - t1) / 0.35; y = P1.y + 0.6 * k * (1.0 - k); s = 0.8 + 0.15 * k; }
  else if (t < t1 + 0.52) { float k = (t - t1 - 0.35) / 0.17; y = P1.y + 0.14 * k * (1.0 - k); s = 0.95 + 0.05 * k; }
  else { y = P1.y; s = 1.0; }
  return vec3(mix(P0.x, P1.x, s), y, mix(P0.z, P1.z, s));
}
// two eyeballs left alone, ex apart from c, the pupils looking along dir; open: how far the lids are open (they blink by flattening)
vec2 eyePair(vec3 q, vec3 c, float ex, float r, vec3 dir, float open) {
  vec2 a = vec2(1e3, 0.0); float o = max(open, 0.08);
  for (int k = 0; k < 2; k++) { vec3 e = q - c - vec3(k == 0 ? ex : -ex, 0.0, 0.0); a = S(a, (length(e / vec3(1.0, o, 1.0)) - r) * o, dot(normalize(e), dir) > 0.8 ? XEYE : EYEWHITE, 0.0); }
  return a;
}
// popped out (user 03/12 « les deux yeux sautent ») : squashed, they squirt out sideways from under the stone; blown up, they fly high and land further,
// each its own way, bouncing twice; the pupils on dir. poc/joueurs.js popEyesV has the same (the POC's balls round them)
vec2 popEyes(int i, vec4 e, vec3 q, float t, int dk, vec4 G, vec2 G2, vec3 dir) { // e: its EYE (declared after)
  vec2 a = vec2(1e3, 0.0); float r = max(e.w * 1.6, 0.05); // bigger out of the head, to be seen on the ground
  for (int k = 0; k < 2; k++) {
    float sg = k == 0 ? 1.0 : -1.0, hz = fract(float(i * 2 + k) * 0.618034 + 0.3) - 0.5, sv; // shortcut: the same throw for a species every time, a per-death seed if it shows
    vec3 c = dk == 9 ? toss(vec3(sg * e.x * 1.54, e.y * 0.1 + r, e.z * 1.54), vec3(sg * (G2.x * 1.15 + G.x * (0.3 + 0.15 * hz)), r, e.z + G.x * 0.5 * hz), G.x * 0.35, t - 0.12, sv)
      : toss(e.xyz * vec3(sg, 1.0, 1.0), vec3(sg * G.x * (0.6 + 0.5 * hz), r, e.z + G.x * (0.2 + 0.9 * hz)), G.x * 0.9, t, sv);
    vec3 d = q - c; a = S(a, length(d) - r, dot(normalize(d), dir) > 0.8 ? XEYE : EYEWHITE, 0.0);
  }
  return a;
}
// vanished: the body burns white from the edges in and is gone in 0.4 s
vec2 vanish(vec2 b, vec3 q, float t) {
  float off = b.y - mod(b.y, 1000.0), n = vnoise(q.xy * 14.0 + q.z * 9.0) * 0.7 + vnoise(q.zy * 31.0) * 0.3, thr = smoothstep(0.05, 0.4, t) * 1.05;
  b.x = max(b.x, (thr - n) * 0.03);
  if (t < 0.07 || n - thr < 0.12) b.y = off + VANISH;
  return b;
}
// the stone that flattens: it drops in 0.12 s and stays
vec2 stone(vec3 q, float t, vec4 G, vec2 G2) {
  float y0 = G.x + 0.2, H0 = G.x + 1.7; // its bottom on the head, and where it hangs at first
  float y = (t < 0.0 ? H0 - (H0 - y0) * sq(clamp(t / ${f(STUN)} + 1.0, 0.0, 1.0)) : mix(y0, G.x * 0.1 + 0.2, clamp(t / 0.12, 0.0, 1.0))) + sq(max(t - 1.2, 0.0)) * 9.0; // user 03/12 « beaucoup trop rapide »: it falls the whole stun (the victim looking up at it), crushes in 0.12 s, stays, then flies off: the pancake shows
  return vec2(sdRBox(q - vec3(0.0, y, (G.z - G.y) * 0.5), vec3(G2.x * 1.15, 0.2, (G.y + G.z) * 0.65), 0.07), STONEC);
}

${WHO}

// ---- one body code for all eight, reading each hero's numbers from these tables: the shader stays small enough to run fast
${(() => { const C = (fn) => species.map(fn).join(", "), cs = (sp) => sp.consts; return [
  `const vec4 GD[8] = vec4[](${C((sp) => `vec4(${cs(sp).G.map(f).join(", ")})`)});`,
  `const vec2 GD2[8] = vec2[](${C((sp) => `vec2(${cs(sp).G2.map(f).join(", ")})`)});`,
  `const vec4 RIG[8] = vec4[](${C((sp) => `vec4(${cs(sp).rig.map(f).join(", ")})`)});`,
  `const vec4 BND[8] = vec4[](${C((sp) => `vec4(${[...cs(sp).B.c, cs(sp).B.r].map(f).join(", ")})`)});`,
  `const vec4 BS[8] = vec4[](${C((sp) => `vec4(${[...cs(sp).BS.c, cs(sp).BS.r].map(f).join(", ")})`)});`,
  `const vec4 BL[8] = vec4[](${C((sp) => `vec4(${[...cs(sp).BL.c, cs(sp).BL.r].map(f).join(", ")})`)});`,
  `const vec2 SC[8] = vec2[](${C((sp) => `vec2(${f(sp.s)}, ${f(cs(sp).RD)})`)});`,
  `const vec3 WRv[8] = vec3[](${C((sp) => v3(sp.wr))});`,
  `const vec3 OFS[48] = vec3[](${C((sp) => cs(sp).O.map(v3).join(", "))});`,
  `const vec3 STC[48] = vec3[](${C((sp) => cs(sp).ST.map(v3).join(", "))});`,
  `const float AR[48] = float[](${C((sp) => cs(sp).AR.map(f).join(", "))});`,
  `const vec4 CUT[16] = vec4[](${C((sp) => cs(sp).CUT.map(([P, r]) => `vec4(${[...P, r].map(f).join(", ")})`).join(", "))});`,
  `const vec3 CUTD[16] = vec3[](${C((sp) => cs(sp).CUT.map(([, , D]) => v3(D)).join(", "))});`,
  `const vec4 EYE[8] = vec4[](${C((sp) => `vec4(${sp.eye.map(f).join(", ")})`)});`,
].join("\n"); })()}
vec2 alive(int si, vec3 q, float u) {
${species.map((sp, i) => `#if SP < 0 || SP == ${i}\n  if (si == ${i}) return ${sp.key}_alive(q, u);\n#endif`).join("\n")}
  return vec2(1e3, 0.0);
}
// if, not ?: : a GPU may work out both sides of a ?:, here five pieces for one
vec2 pieceOf(int si, int pc, vec3 l, float u) {
${species.map((sp, i) => `#if SP < 0 || SP == ${i}\n  if (si == ${i}) { if (pc == 0) return ${sp.key}_trunk(l, u); if (pc == 1) return ${sp.key}_head(l); if (pc == 2) return ${sp.key}_arm0(l); if (pc == 3) return ${sp.key}_arm(l); return ${sp.key}_leg(l); }\n#endif`).join("\n")}
  return vec2(1e3, 0.0);
}
// a lost arm or leg: its upper half still on, the cut face by how it was lost (flesh and bone, ice, acid, char), a cushion and the bone out of it (user 05/12: stumps seen from afar, and in the eye);
// the right arm as the left one mirrored (its own carries the weapon); sh slides it on toward the hand (in the eye, the cut where the paw was)
// body() reads the arm's (or leg's) own piece at moiAt, b, then moignon cuts it (one pieceOf a body: each copy of it cost the weak GPUs' compilers seconds)
vec3 moiAt(int si, int pc, vec3 l, float sh) { return (pc == 2 ? vec3(-l.x, l.y, l.z) : l) + CUTD[si * 2 + (pc < 4 ? 0 : 1)] * sh; }
vec2 moignon(vec2 b, int si, int pc, vec3 lm, int c, float off) {
  int k = si * 2 + (pc < 4 ? 0 : 1); vec4 P = CUT[k]; vec3 n = normalize(CUTD[k]), e = lm - P.xyz; float r = P.w, h = dot(e, n);
  if (h > b.x) b = vec2(h, off + (length(e - n * h) < r * 0.32 ? (c == 4 ? EMBER : BONE) : stump(c, false)));
  if (length(e) - r * 2.6 > b.x) return b;
  b = S(b, sdRC(e, -n * r * 0.2, n * r * 0.5, r * 1.12, r * 0.92), off + stump(c, false), 0.03);
  if (c != 4) b = S(b, boneOut(e + n * r * 0.3, n, r * 1.75), off + BONE, 0.006);
  return b;
}
// the frame of standing piece pc: its pose
vec3 frameOf(int si, int pc, vec3 q) { return vec4(q, 1.0) * F[si * 6 + pc]; }
// standing whole but hit: the living body written out straight, each piece's wounds carved on it (the shared code below is 6 times slower)
// pivots: the arm and leg ones are the stump centres, ST (legs measured at the hip's height)
bool FAST = false; // all its limbs on, in one piece: body() takes the living body written out straight (alive()), then only its wounds piece by piece
float TB = -1.0; // blown up (dk 11): its time; body() then throws each piece still on by toss, tumbling, the torso on its back
vec2 body(int si, vec3 q, int L, float u, bool laid) {
  vec4 rg = RIG[si]; vec3 wr = WRv[si];
  vec3 qt = frameOf(si, 0, q), l; // the torso's frame (with no leg left, it sits lower: the pose says)
  vec2 a = vec2(1e3, 0.0), b;
#if GAME
  // in the game the pieces off the body are the ones it throws (fly: a bit a piece, their frames in F; 64: the player's paws in the eye, whole, no cut face), not the POC's lying ones
  int FY = fly[si]; bool fpv = FY >= 64; if (laid) { FPV = fpv; WS = fpv && FPW > 0.0 ? FPW : 1.0; }
#else
  const int FY = 0; const bool fpv = false;
#endif
#if DEAD
  bool bl = TB >= 0.0;
#else
  const bool bl = false;
#endif
  if (FAST) { a = alive(si, q, u); if (HN == 0) return a; }
  // standing pieces (0..5), or the cut ones lying on the ground (6..10; in the game, flung)
  for (int j = laid ? 6 : 0; j < (laid ? 11 : 6); j++) {
    int pc = j < 6 ? j : j - 5, c = pc == 0 ? 0 : (L >> (3 * (pc - 1))) & 7;
    bool mo = j < 6 && pc > 1 && c != 0 && c != 7 && !bl, fl = GAME == 1 && j >= 6; // a lost arm or leg: its stump
    if (fl) { if (((FY >> pc) & 1) == 0) continue; mo = ((FY >> (8 + pc)) & 1) != 0; c = 1; } // in the eye, a lost arm: its stump where the paw was
    else if (!mo && (j < 6 ? c != 0 : c != 1)) continue;
    if (FAST) { int hr = hR[si * 6 + pc]; if ((hr & 255) >= (hr >> 8)) continue; } // no wound on that piece
    // far from the ball round this piece's pivot (and from what sticks out of its wounds): that distance is enough, no need to turn it
    float s = 1.0; vec4 bt = BT[si * 6 + pc];
    vec3 pv = bl ? q - toss(STC[si * 6 + pc] + vec3(0.0, rg.x, 0.0), bt.xyz, bt.w, TB, s) : fl ? frameOf(si, pc, q) : j >= 6 ? q - OFS[si * 6 + pc] : pc < 4 ? qt - STC[si * 6 + pc] : q - STC[si * 6 + pc] - vec3(0.0, rg.x, 0.0);
    float pr = AR[si * 6 + pc]; if (HN > 0 && !fl) { vec4 hs = HS[si * 6 + pc]; if (hs.w > 0.0) pr = max(pr, length(hs.xyz) + hs.w); }
    float pb = length(pv) - pr; if (pb > 0.3) { if (!FAST) a.x = min(a.x, pb); continue; }
    float kk = K * 0.02;
    if (bl) { float sp = (1.0 - s) * (7.0 + float(pc) * 1.3); l = rx(roll(pv, sp), sp * 0.7); l = pc == 0 ? rx(l, 1.5) : pc == 1 ? vec3(-l.y, l.x, l.z) : vec3(l.x, -l.z, l.y); if (pc == 4) l.x = -l.x; kk = 0.0; }
    else if (fl) { l = pv; kk = 0.0; }
    else if (j >= 6) { l = q - OFS[si * 6 + pc]; l = pc == 1 ? vec3(-l.y, l.x, l.z) : vec3(l.x, -l.z, l.y); if (pc == 4) l.x = -l.x; kk = 0.0; }
    else { l = frameOf(si, pc, q); if (pc < 2) kk = pc == 0 ? 0.0 : K * 0.03; }
    float off = j < 6 || fl ? float(1000 * (pc + 1)) : 7000.0, r = pc == 1 ? wr.x : pc < 4 ? wr.y : wr.z;
    // a stump reads its arm's or leg's lower half: at its joint, hanging (its F is the cut piece's now, lying on the ground), or in the eye slid on to where the paw was
    vec3 lm = mo ? moiAt(si, pc, fl ? l : pc == 4 ? vec3(-pv.x, pv.yz) : pv, fl ? 0.45 : 0.0) : l;
    if (FAST) b = a; else { b = pieceOf(si, mo ? (pc < 4 ? 3 : 5) : pc, lm, u); b.y += off; }
    if (mo) { a = S2(a, moignon(b, si, pc, lm, c, off), kk); continue; }
    // far from the piece (holes, cuts and paint cannot matter) and from what sticks out of its wounds: nothing to do
    if (HN > 0) { vec4 hs = HS[si * 6 + pc]; if (b.x < 0.15 || length(l - hs.xyz) - hs.w < b.x) b = hurt(b, l, pc, off); }
    if (bl) for (int k = pc == 0 ? 1 : 0; k <= (pc == 0 ? 5 : 0); k++) { // the torn joints: the limb's root, or the torso's five
      int cc = pc == 0 ? k : pc; float w = length(l - (pc == 0 ? STC[si * 6 + k] : vec3(0.0))), rr = cc == 1 ? wr.x : cc < 4 ? wr.y : wr.z;
      if (w < rr) b.y = off + (w < rr * 0.22 ? BONE : vnoise(l.xy * 31.0 + l.z * 17.0) > 0.55 ? GUTS : WOUND);
    }
    if (j >= 6 && !fpv) { float w = length(l); if (w < r) b.y = off + (w < r * 0.35 ? BONE : WOUND); if (w - r * 1.3 < b.x) { vec3 d = vec3(0.0, pc == 1 ? -1.0 : 1.0, 0.0); b = S(b, fleshOut(l, d, r), off + WOUND, 0.02); b = S(b, boneOut(l, d, r), off + BONE, 0.006); } }
    a = FAST ? b : S2(a, b, kk);
  }
  // the stumps, by how the piece was lost: red flesh and bone, ice, acid burn, char
  if (!laid && !bl && L != 0) for (int pc = 1; pc <= 1; pc++) { // the neck: the limbs have their stumps (moignon)
    int c = (L >> (3 * (pc - 1))) & 7; float w = length(qt - STC[si * 6 + pc]), r = (pc == 1 ? wr.x : pc < 4 ? wr.y : wr.z) * max(SK, 1.0);
    if (c == 0 || c == 7) continue; // 7: hidden (the HUD doll draws each piece apart), no stump
    if (w < r) a.y = 1000.0 + stump(c, w < r * 0.35);
    if (w - r * 1.3 < a.x) { // the cushion and the bone stay within 1.3 r of the joint
      vec3 P = STC[si * 6 + pc], d = pc == 1 ? vec3(0.0, 1.0, 0.0) : pc < 4 ? normalize(vec3(sign(P.x), -0.7, 0.0)) : vec3(0.0, -1.0, 0.0);
      a = S(a, fleshOut(qt - P, d, r), 1000.0 + stump(c, false), 0.02);
      if (c != 4) a = S(a, boneOut(qt - P, d, r), 1000.0 + BONE, 0.006); // burnt off: no bone left
    }
  }
  FPV = false; WS = 1.0;
  return a;
}
// electrocuted: flickering into an x-ray (a cage of glowing rings round the bones), a black silhouette, then ash crumbling from the top
vec2 xray(vec2 b, vec3 q, float t, int i) {
  float off = b.y - mod(b.y, 1000.0);
  if (t < 1.3 && (t > 0.85 || fract(t * 8.0) < 0.6)) {
    float y0 = RIG[i].x, y1 = y0 + STC[i * 6 + 1].y, ring = max(abs(b.x) - 0.003, abs(fract(q.y * 13.0) - 0.5) / 13.0 - 0.0035);
    // the bones, from the rig: the head worn down to a skull, hollow ribs in slices, the pelvis, the spine, a rod down each limb from its pivot
    float core = b.x + 0.04, bone = max(core, y1 - q.y);
    bone = min(bone, max(max(max(core, -(b.x + 0.075)), abs(fract(q.y * 16.0) - 0.5) / 16.0 - 0.012), max(max(y0 + 0.04 - q.y, q.y - y1 + 0.04), abs(q.x) - GD2[i].y * 2.6)));
    bone = min(bone, max(core, abs(q.y - y0) - 0.05));
    bone = min(bone, sdRC(q, vec3(0.0, y0 - 0.05, -GD[i].y * 0.35), vec3(0.0, y1, -GD[i].y * 0.2), 0.03, 0.025));
    for (int pc = 2; pc < 6; pc++) { vec3 P = STC[i * 6 + pc] + vec3(0.0, y0, 0.0); bone = min(bone, max(min(max(length(q.xz - P.xz) - 0.026, q.y - P.y), length(q - P) - 0.045), b.x + 0.012)); }
    return S(vec2(ring, off + XRAY), bone, off + BONEX, 0.0);
  }
  if (t < 1.3) return b;
  float top = GD[i].x * 1.1 * (1.0 - smoothstep(1.8, 2.6, t)) + (vnoise(q.xz * 9.0) - 0.5) * 0.15, n = vnoise(q.xy * 16.0 + q.z * 7.0);
  b.y = off + (n > 0.8 && t < 1.8 ? XRAY : CHAR);
  if (q.y - top > b.x) b = vec2(q.y - top, off + (n > 0.5 ? ASH : CHAR));
  return b;
}
// the bones on a cut face, by the piece cut and how deep under its skin (b: the body there, before the cut): the skull a shell, the torso's ribs in a dashed
// band under the skin and its pelvis at the hip, a limb's bone at its core, the spine in a cut across the waist
float cutBones(int i, vec3 qj, vec2 b, int dk, vec4 G, float m) {
  float dep = -b.x, h = qj.y - RIG[i].x, y1 = STC[i * 6 + 1].y; int pc = int(b.y / 1000.0) - 1;
  if (pc == 1) return dep > 0.012 && dep < 0.04 ? BONE : m;
  if (pc >= 2) return dep > (pc < 4 ? WRv[i].y : WRv[i].z) * 0.55 ? BONE : m;
  if (pc != 0) return m;
  if (dk == 5 && length(qj.xz - vec2(0.0, -G.y * 0.5)) < 0.045) return BONE;
  if (abs(h) < 0.05 && dep > 0.015 && dep < 0.05) return BONE; // the pelvis
  float dash = dk == 5 ? fract(atan(qj.x, qj.z + G.y * 0.5) * 1.3) : fract(h * 10.0); // across, eight ribs go round; along, they stack up 10 cm apart
  return h > 0.35 * y1 && h < 0.9 * y1 && dep > 0.02 && dep < 0.05 && dash < 0.4 ? BONE : m; // thick and few: thin ones read as stitches
}
// burning away (ce s since it started): cut from the top down to the ground in EDUR s, from die.w (the body's top, at most 0.7 of its height: a harpoon sticking up goes at once, in the flame's start), a glowing rim in its region's colour, charred and smouldering under it
float burnTop(int i, vec3 q, float ce) { return mix(die[i].w + 0.05, -0.08, smoothstep(0.0, ${f(EDUR)}, ce)) + (vnoise(q.xz * 9.0 + ce * 0.7) - 0.5) * 0.08; }
vec2 burnAway(vec2 a, vec3 q, int i, float ce) {
  float top = burnTop(i, q, ce), d = (q.y - top) * 0.8; // its noisy edge: shorter steps
  float n = vnoise(q.xz * 14.0 + q.y * 9.0 - ce * 1.5);
  if (d > a.x) return vec2(d, 7000.0 + (n > 0.42 ? ESS : CHAR)); // the eaten face: glowing veins in the char
  float dep = top - q.y;
  if (dep < 0.02) a.y = 7000.0 + ESS; else if (dep < 0.22) a.y = 7000.0 + (n > 0.55 + dep * 1.5 ? ESS : CHAR);
  return a;
}
// a dying hero's body as it stood (CB.w 1), measured once in its own frame as it starts to fall: each moving part of a cut body reads it there, far from its skin
// (not the one-part deaths: the read in their fast path cost the living more than it saved).
// Less 1.5 cm: what the deaths add on (the ice coat, the x-ray's rings) and the crossed eyes. -1e3: none, or out of its box
float poseGrid(int i, vec3 qj) {
  if (CB[i].w < 0.5 || CE[i].w <= 0.0) return -1e3;
  vec3 g = (qj - CB[i].xyz) / CE[i].xyz; if (max(abs(g.x), max(abs(g.y), abs(g.z))) >= 1.0) return -1e3;
  vec3 c = (g * 0.5 + 0.5) * (63.0 / 64.0) + 0.5 / 64.0; return texture(SDF, vec3(c.xy, (c.z + float(i)) / 8.0)).r - CE[i].w - 0.015;
}
// leaning by k.z toward the direction k.xy (x, z), round the feet
vec3 lean(vec3 q, vec4 k) { float al = dot(q.xz, k.xy), c = cos(k.z), s = sin(k.z), d = al * c - q.y * s - al; return vec3(q.x + k.x * d, al * s + q.y * c, q.z + k.y * d); }
vec2 who(int i, vec3 p) {
  float s = SC[i].x; vec3 q = p / s;
#if DEAD
  vec4 D = die[i]; int dk = int(D.x + 0.5); float t = D.y, ce = D.z; // ce: s since it began to burn away (< 0: not yet)
  bool pose = pickMode == 2 && CB[i].w > 0.5; if (pose) { dk = 0; ce = -1.0; } // measuring the body as it stood, before the death moves it (poseGrid)
  if (ce > ${f(EDUR)}) return vec2(1e3, 0.0); // burnt away: only its essence is left
  // a settled dead hero's grid: the distances at its corners, less half the cell's diagonal, cannot be more than the true one
  if (CE[i].w > 0.0 && CB[i].w < 0.5) { vec3 g = (q - CB[i].xyz) / CE[i].xyz; if (max(abs(g.x), max(abs(g.y), abs(g.z))) < 1.0) { vec3 c = (g * 0.5 + 0.5) * (63.0 / 64.0) + 0.5 / 64.0; float d = (texture(SDF, vec3(c.xy, (c.z + float(i)) / 8.0)).r - CE[i].w) * s; if (ce >= 0.0) d = max(d, (q.y - burnTop(i, q, ce)) * 0.8 * s); if (d > CT) return vec2(d, 0.0); } }
#else
  const int dk = 0; const float t = 0.0, ce = -1.0; const bool pose = false; // the living: no death code built at all
#endif
  if (KB[i].z != 0.0 && !pose) q = lean(q, KB[i]); // hit, it reels back; about to fall, it rears up
  // alive, one ball holds it all; dead, each part has its own ball, moved with it (one big ball round where they could fall gave too short steps: rings and facets in the shadows)
  float bb = length(q - BND[i].xyz);
#if GAME
  // far from its body, its flung pieces still (body()'s last pass); the player's own paws in the first person: those alone
  int FY = fly[i]; bool alone = FY >= 64 || (dk == 0 && bb > BND[i].w + 0.3);
  if (alone && FY == 0) return vec2((bb - BND[i].w) * s, 0.0);
#else
  const int FY = 0; const bool alone = false;
  if (dk == 0 && bb > BND[i].w + 0.3) return vec2((bb - BND[i].w) * s, 0.0);
#endif
  int L = lost[i]; HI = i; HN = hN[i]; UT = ua[i]; XE = (dk != 0 || pose) && t > 0.0; // the eyes cross when it starts to fall, not while it stands stunned
#if DEAD
  XG = (dk == 9 && t > 0.12) || (dk == 11 && t > 0.0) ? 1e3 : 0.0;
  SUR = dk != 0 ? smoothstep(${f(-0.5 * DSP)}, ${f(-0.25 * DSP)}, t) : 0.0; // a stun (t < 0) stays blank, then the penny drops; no stun: at once
  vec3 kd = dot(KD[i], KD[i]) > 0.0 ? normalize(KD[i] + vec3(0.0, 0.25, 0.0)) : normalize(vec3(0.0, 0.6, 1.0)); // the eyes left behind look at the killer, a little up
#else
  vec3 kd = normalize(vec3(0.0, 0.6, 1.0));
#endif
  float u = UT + RIG[i].w;
  vec4 G = GD[i]; vec2 G2 = GD2[i];
  vec2 a = vec2(1e3, 0.0);
  int n = dk == 5 ? 2 : dk == 6 ? 3 : 1; // blown up: part 0 is the pieces thrown (body() by TB)
  if ((dk == 4 && t > 1.8) || (dk == 8 && t > 2.2) || (dk == 12 && t > 2.7) || (dk == 13 && t > 0.4)) n = 0;
  // all its limbs on and in one part (alive, or dying by a fall, a squash, a paint): the death only moves the point, then the living body written out straight (body() by FAST: 6 times faster than piece by piece)
  bool fast = !alone && L == 0 && n == 1 && dk != 11;
  if (alone) { if (FY < 64) a.x = bb - BND[i].w; n = 0; }
  bool laidAny = GAME == 1 ? FY != 0 : ((L & 7) == 1 || ((L >> 3) & 7) == 1 || ((L >> 6) & 7) == 1 || ((L >> 9) & 7) == 1 || ((L >> 12) & 7) == 1);
  // the body, in one to three parts as the death cuts it, then the pieces lying on the ground
  for (int j = 0; j <= n; j++) {
    bool laid = j == n;
    if (laid && (!laidAny || pose)) continue;
    float clip = -1e3, ks = 1.0; vec3 qj = q;
    bool bl = !laid && dk == 11;
    if (!laid && !bl) qj = dpart(q, dk, t, j, G, G2, clip, ks);
    // each part keeps the living body's ball round it: far from it, the ball's distance is enough (the moves keep lengths, a squash scales them by ks)
    // squashed flat (melted, crushed), the ball becomes a low wide drum; a cut part also stays its side of the cut
    float kk = squash(dk, t), w = 1.0 + (1.0 - kk) * (dk == 8 ? 0.9 : 0.6);
    float bj = laid ? (GAME == 1 ? -1e3 : length(q - BL[i].xyz) - BL[i].w) : dk == 8 || dk == 9 ? max(q.y - G.x * kk * 1.05, length(q.xz - BS[i].xz * w) - BS[i].w * w) : max(length(qj - BS[i].xyz) - BS[i].w, clip);
    if (bl) bj = -1e3; // its pieces fly far from the ball: each has its own (body())
    if (bj > 0.3) { a.x = min(a.x, bj); continue; }
#if DEAD
    float gd = laid || bl || ks <= 0.5 ? -1e3 : max(poseGrid(i, qj) * ks, clip); if (gd > CT / s) { a.x = min(a.x, gd); continue; }
#endif
#if DEAD
    TB = bl ? t : -1.0;
#endif
    FAST = fast && !laid;
    vec2 b = body(i, qj, L, u, laid);
    if (!laid && !bl) { b.x *= ks; if (dk == 12) b = xray(b, qj, t, i); if (dk == 13) b = vanish(b, qj, t); vec2 b0 = b; b = dpaint(b, qj, clip, dk, t, G, G2); if (clip > b0.x && (dk == 5 || dk == 6)) b.y = cutBones(i, qj, b0, dk, G, b.y); }
    a = S2(a, b, 0.0);
  }
  if (dk == 8) a = S2(a, remains(q, t), 0.0);
  if (dk == 9) a = S2(a, stone(q, t, G, G2), 0.0);
  vec4 e = EYE[i];
#if DEAD
  if (XG > 0.0) a = S2(a, popEyes(i, e, q, t, dk, G, G2, kd), 0.0);
#endif
  if (dk == 12 && t > 2.0) a = S2(a, eyePair(q, vec3(0.0, mix(0.04, 0.15 + e.w * 0.4 + min(e.w, 0.045) * 0.75, smoothstep(2.2, 3.8, t)), 0.1), min(e.x, 0.08), min(e.w, 0.045), kd,
    pickMode == 2 ? 1.0 : 1.0 - 0.92 * step(0.93, fract(T * 0.45 + float(i) * 0.31))), 0.0); // on the ash, the eyes still blink (measured open: the grid must not be bigger than them)
  if (dk == 12 && t > 1.7) { // what the thunder leaves (user 03/12): a little cone of ash where it stood, growing as the body crumbles; the eyes come up out of it and sit on top, whole (user 03/12: « remonte-les … faudrait les voir en entier »)
    float R = clamp(GD2[i].x * 0.9, 0.2, 0.4), ye = 0.15 + e.w * 0.4, H = (ye - 0.3 * e.w) / max(1.0 - e.x / R, 0.3), g = smoothstep(1.7, 2.7, t);
    R *= g; H *= g; vec3 c = q - vec3(0.0, 0.0, 0.1); vec2 w = vec2(length(c.xz), c.y);
    float d = max((w.x * H + w.y * R - R * H) / length(vec2(H, R)), -c.y - 0.01) + (vnoise(c.xz * 14.0 + c.y * 9.0) - 0.5) * 0.025 * g;
    float n = vnoise(c.xz * 95.0 + c.y * 70.0), m = vnoise(c.xz * 11.0 + 4.0); // mostly black char, fine grey ash flecks thickening to a dusted top, a few embers at first (big patches read as cow spots)
    a = S2(a, vec2(d * 0.8, 1000.0 + (n > 0.8 && m > 0.6 && t < 3.4 ? EMBER : n > 0.72 - 0.5 * smoothstep(0.55, 0.95, c.y / max(H, 0.01)) ? ASH : CHAR)), 0.0);
  }
  if (dk == 13) { float sv; vec3 c = toss(vec3(0.0, e.yz), vec3(0.0, e.w, e.z + 0.12), 0.0, t - 0.9, sv); // the eyes hang there a moment, then drop
    a = S2(a, eyePair(q, c, e.x * (1.0 + 0.7 * sv), e.w, normalize(mix(vec3(0.0, 0.0, 1.0), kd, sv)), 1.0), 0.0); }
  if (ce >= 0.0) a = burnAway(a, q, i, ce);
  return vec2(a.x * s, a.y);
}

vec2 map(vec3 p) {
#if DEAD || GAME
  vec2 res = vec2(1e3, 0.0), b; // the dying alone: the stage and the puddles are in the living's picture, the depth test sorts them
#else
  vec2 res = vec2(p.y + 0.45, 1.0), b;
  float pl = plinth(p); if (pl < res.x) res = vec2(pl, 2.0);
#endif
#if SP >= 0
  if (MASK != 0u) { b = who(SP, vec4(p, 1.0) * HM[SP]); if (b.x < res.x) res = vec2(b.x, b.y + float(SP) * 10000.0); } // one species a program: its hero alone
#else
  for (int i = ZERO; i < 8; i++) { if (((MASK >> uint(i)) & 1u) == 0u) continue; b = who(i, vec4(p, 1.0) * HM[i]); if (b.x < res.x) res = vec2(b.x, b.y + float(i) * 10000.0); }
#endif
#if !DEAD && !GAME
  // puddles: goo flat (radius > 0), ash in a mound (< 0), growing for 2 s. After the heroes: one farther than the nearest thing so far is skipped
  for (int i = 0; i < npud; i++) {
    vec4 P = pud[i]; vec3 d3 = p - vec3(P.x, 0.0, P.y);
    if (0.56 * (length(d3) - abs(P.z) * 1.2 - 0.01) > res.x) continue; // under the true distance of any of them (blood is a squat cylinder scaled 0.8)
    if (pk[i] == 1) { // blood: spreading out from under the body, fast then slower, with a wavy rim
      float r = P.z * max(1.0 - exp(-2.5 * (T - P.w)), 0.02), an = atan(d3.z, d3.x), d = max(length(d3.xz) - r * (1.0 + 0.1 * sin(an * 5.0 + P.x * 7.0) + 0.05 * sin(an * 9.0 + P.y * 5.0)), abs(d3.y) - 0.007) * 0.8;
      if (d < res.x) res = vec2(d, BLOODP); continue;
    }
    float r = abs(P.z) * max(smoothstep(0.0, ${f(2 / DSP)}, T - P.w), 0.02); // goo and ash come only from deaths: at their pace
    float d = P.z > 0.0 ? sdEll(d3, vec3(r, 0.02, r)) : sdEll(d3, vec3(r, r * 0.4, r)); if (d < res.x) res = vec2(d, P.z > 0.0 ? GOO : ASH);
  }
#endif
#if GAME && DEAD
  // the blood of the dying (heros.js pools): wet and flat on the ground's slope, a wavy rim and a few splashes round it.
  // A liquid has no relief (user 03/12): every stain merges into ONE outline in the ground's plane, then ONE thin sheet over it, so a stain never lies on another
  float E = 1e3, H = 0.0;
  for (int i = 0; i < npud; i++) {
    vec4 P = pud[i], Q = pq[i]; vec3 d3 = p - P.xyz; d3.y -= Q.y * d3.x + Q.z * d3.z;
    if (P.w <= 0.0 || 0.8 * (length(d3) - P.w * 1.5 - 0.03) > res.x) continue;
    float an = atan(d3.z, d3.x), e = length(d3.xz) / (1.0 + 0.13 * sin(an * 3.0 + Q.x * 6.3) + 0.07 * sin(an * 7.0 + Q.x * 2.1) + 0.04 * sin(an * 13.0 + Q.x)) - P.w;
    for (int k = 0; k < 4; k++) { // the splashes, growing with it
      float fk = float(k), a = Q.x * 7.0 + fk * 1.9 + hash(vec2(Q.x, fk)) * 1.2, at = P.w * (1.05 + 0.4 * hash(vec2(Q.x + 3.0, fk)));
      e = smin(e, length(d3.xz - vec2(cos(a), sin(a)) * at) - P.w * (0.06 + 0.1 * hash(vec2(fk, Q.x))), 0.05);
    }
    H = mix(H, d3.y, clamp(0.5 + 0.5 * (E - e) / 0.06, 0.0, 1.0)); E = smin(E, e, 0.06); // the sheet's height follows the nearest stain (one death's stains share a plane)
  }
  float bd = E < 1e2 ? 0.85 * (length(vec2(max(E + 0.01, 0.0), H)) - 0.01) : 1e3;
  if (bd < res.x) res = vec2(bd, BLOODP);
#endif
  return res;
}

// one map() call in the whole shader: the normal's four taps run on in trace's loop once it hits (each copy of map cost the weak GPUs' compilers tens of seconds)
vec3 NRM = vec3(0.0, 1.0, 0.0); bool WANTN = true; // the normal at the last hit; the picks need none
vec3 tetra(int i) { return 0.5773 * (2.0 * vec3(float(((i + 3) >> 1) & 1), float((i >> 1) & 1), float(i & 1)) - 1.0); }
vec2 trace(vec3 ro, vec3 rd, float far) {
  MASK = rayMask(ro, rd, far, 0.0); float t = 0.05; vec2 hit = vec2(-1.0, 0.0); vec3 hp = ro, n = vec3(0.0); int j = -1;
  for (int k = ZERO; k < 204; k++) {
    if (j < 0 && k >= 200) break;
    vec2 h = map(j < 0 ? ro + rd * t : hp + tetra(j) * 0.0012);
    if (j >= 0) { n += tetra(j) * h.x; if (++j == 4) { NRM = normalize(n); break; } continue; }
    if (h.x < 0.0005 * t) { hit = vec2(t, h.y); if (!WANTN) break; hp = ro + rd * t; MASK = pointMask(hp, 0.01); j = 0; continue; }
    t += h.x; if (t > far) break;
  }
  return hit;
}
vec3 normal(vec3 p) { return NRM; } // at trace's last hit
// the shadows: the sun's view of the heroes, traced once a frame (smPass, pickMode 3), read here: lit where nothing is nearer the sun than the point.
// Soft as the sun's own blur, wider the farther the blocker (the old traced shadows' 12 h / t), each tap read between its 4 texels (no stairs)
float smLit(vec2 st, float tp) {
  st -= 0.5; vec2 f = fract(st); ivec2 i = ivec2(floor(st)), mx = textureSize(SM, 0) - 1;
  vec4 b = vec4(texelFetch(SM, clamp(i, ivec2(0), mx), 0).r, texelFetch(SM, clamp(i + ivec2(1, 0), ivec2(0), mx), 0).r, texelFetch(SM, clamp(i + ivec2(0, 1), ivec2(0), mx), 0).r, texelFetch(SM, clamp(i + ivec2(1, 1), ivec2(0), mx), 0).r);
  vec4 l = step(vec4(tp), b);
  return mix(mix(l.x, l.y, f.x), mix(l.z, l.w, f.x), f.y);
}
float shadow(vec3 p, vec3 n) {
  if (LT <= 0.0) return 1.0;
  p += n * LT * (1.0 + 2.0 * (1.0 - abs(dot(n, SUN)))); // off the surface by a texel or so, more where the sun grazes it
  vec3 d = p - LO; vec2 g = vec2(dot(d, LX) / dot(LX, LX), dot(d, LY) / dot(LY, LY));
  vec2 sz = vec2(textureSize(SM, 0)), st = (g * 0.5 + 0.5) * sz; float tp = dot(d, -SUN) - LT * 1.5, tb = 0.0, nb = 0.0;
  if (any(lessThan(st, vec2(8.0))) || any(greaterThan(st, sz - 8.0))) return 1.0; // its rim: the box hugs the balls, nothing casts there
  // the blockers, searched as wide as the widest blur (else the blur stops short of them: saw teeth)
  for (int k = ZERO; k < 16; k++) { float b = texelFetch(SM, ivec2(st + (vec2(float(k % 4), float(k / 4)) - 1.5) * 4.0), 0).r; if (b < tp) { tb += b; nb += 1.0; } }
  if (nb == 0.0) return 1.0;
  float pen = clamp((tp - tb / nb) / 12.0 / LT, 1.5, 8.0), s = 0.0; // the blur's width in texels, ±4 at most: inside the search
  for (int k = ZERO; k < 16; k++) s += smLit(st + (vec2(float(k % 4), float(k / 4)) - 1.5) * pen * 0.33, tp);
  return s / 16.0;
}

vec3 sky(vec3 d) { vec3 c = mix(vec3(0.85, 0.9, 0.86), vec3(0.22, 0.5, 0.88), sqrt(max(d.y, 0.0))); return c + vec3(1.0, 0.9, 0.7) * pow(max(dot(d, SUN), 0.0), 8.0) * 0.25; }
vec3 C(float r, float g, float b) { return pow(vec3(r, g, b) / 255.0, vec3(2.2)); }
vec3 albedo(int k, vec3 p) {
  float n = vnoise(p.xz * 3.0) * 0.6 + vnoise(p.xz * 11.0) * 0.4;
  if (k == 1) return mix(C(48.0, 82.0, 30.0), C(80.0, 112.0, 40.0), n);
  if (k == 2) return p.y > -0.05 ? mix(C(90.0, 128.0, 50.0), C(120.0, 150.0, 62.0), n) : mix(C(120.0, 112.0, 104.0), C(150.0, 140.0, 128.0), vnoise(p.xy * 6.0 + p.z));
  if (k == int(EMBER)) return PAL[k] * (0.4 + 1.2 * vnoise(p.xy * 40.0 + vec2(T * 3.0, p.z * 30.0)));
  return PAL[k];
}
float AMB = 0.0;
vec3 shade(vec3 p, vec3 rd, float m) {
  int k = int(m + 0.5) % 1000; // above 1000: which hero and which piece, for aiming
  vec3 n = normal(p), a = albedo(k, p), pr = PROP[k];
  if (k == int(ESS)) a = pow(EC[int(m) / 10000].rgb, vec3(2.2)) * (0.25 + 0.9 * vnoise(p.xy * 40.0 + vec2(T * 4.0, p.z * 30.0)));
  float nl = dot(n, SUN), dif = mix(max(nl, 0.0), clamp((nl + 0.35) / 1.35, 0.0, 1.0), pr.y); // fur lets light wrap round a little
  float sh = dif > 0.0 ? shadow(p, n) : 1.0;
  // the sky's light and the rim: what the occlusion darkens, later, on the screen (AMB: their share of the colour)
  float rim = pow(1.0 - max(dot(n, -rd), 0.0), 3.0);
  vec3 amb = a * (vec3(0.45, 0.6, 0.85) * (0.55 + 0.45 * n.y) * 0.95 + vec3(0.3, 0.35, 0.15) * max(-n.y, 0.0) * 0.4) + mix(vec3(0.5, 0.6, 0.7), a * 0.9 + 0.15, pr.y) * rim * 0.3; // rim: a fuzz on fur
  if (m == 2.0) amb *= 0.69; // the stage keeps the shade it always had: the old occlusion read its distance (× 0.6) as 31 % shut
  vec3 c = a * vec3(1.0, 0.92, 0.8) * 2.3 * dif * sh + amb;
  if (pr.x > 0.0) c += vec3(1.0) * pow(max(dot(reflect(rd, n), SUN), 0.0), 30.0 + 50.0 * pr.x) * sh * pr.x * 1.4;
  if (m >= 1000.0) { vec4 fl = FL[int(m) / 10000]; c += fl.rgb * fl.w; } // just hit: the damage's colour flashes on the whole body
  c += a * pr.z * 3.0; // fire, ice and acid glow
  AMB = clamp(dot(amb, vec3(0.3, 0.6, 0.1)) / max(dot(c, vec3(0.3, 0.6, 0.1)), 1e-4), 0.0, 1.0);
  return c;
}

// the fires: the fire walls' halo (voxelfx.js HALO), standing up and turned to the eye, laid over the picture where nothing nearer hides it
float FT = 1e9; // the nearest fire laid on the picture (its plane's distance along the ray): the game writes its depth there
float fbm(vec2 p) { return 0.55 * vnoise(p) + 0.3 * vnoise(p * 2.1 + 3.7) + 0.15 * vnoise(p * 4.3 + 9.1); }
vec4 fires(vec3 ro, vec3 rd, float hit) {
  vec4 acc = vec4(0.0); vec3 nz = normalize(vec3(cam[2].x, 0.0, cam[2].z) + vec3(1e-5, 0.0, 0.0)), rx = vec3(nz.z, 0.0, -nz.x);
  for (int i = SP < 0 ? ZERO : SP + ZERO; i < (SP < 0 ? 8 : SP + 1); i++) {
    vec4 F = FH[i], W = FW[i]; float dn = dot(rd, nz); if (W.z <= 0.0 || abs(dn) < 1e-3) continue;
    float tb = dot(F.xyz + nz * W.x * 0.3 - ro, nz) / dn; // its plane a little before the body: burning on it, not behind it
    if (tb < 0.0 || (hit > 0.0 && hit < tb)) continue;
    float a0 = acc.a;
    vec3 P = ro + rd * tb - F.xyz; vec2 p = vec2(dot(P, rx) / (W.x * 0.5), P.y / (W.y * 0.5));
    // its beam, to the sky, up to W.w over it: the dead on its way to the beyond, seen from afar; a thread beside its flame (user 03/12: the beam dwarfed it), a pixel or two far off
    float bw = max(0.03, tb * 0.0018), bx = dot(P, rx) / bw, by = P.y - W.y * 0.15;
    if (abs(bx) < 4.0 && by > 0.0 && by < W.w) {
      float sn = fbm(vec2(bx * 0.8 + F.w * 9.0, by * 0.35 - T * 2.4)), core = exp(-bx * bx * 2.0), gl = exp(-abs(bx) * 1.2);
      float ba = (core * 0.85 + gl * 0.3) * (0.55 + 0.6 * sn) * smoothstep(0.0, W.y * 0.4, by) * smoothstep(W.w, W.w * 0.7, by) * W.z;
      ba = min(ba, 0.7);
      acc += vec4(mix(EC[i].rgb, vec3(1.0, 0.96, 0.88), 0.85 * core) * ba, ba) * (1.0 - acc.a);
    }
    if (acc.a > a0) FT = min(FT, tb);
    if (max(abs(p.x), abs(p.y)) > 1.0) continue;
    float y = p.y * 0.5 + 0.5, sd = F.w, n = fbm(vec2(p.x * 2.5 + sd * 17.0, p.y * 2.0 - T * 1.2 + sd * 5.0)), m = fbm(vec2(p.x * 5.0 + sd * 3.0, p.y * 4.0 - T * 2.2));
    float x = (p.x + (n - 0.5) * 0.35 * y) / mix(0.95, 0.3, pow(y, 0.9)); // a plump will-o'-the-wisp (user 03/12: rounder, like the world), narrowing, licking sideways higher up
    float d = length(vec2(x, max(0.0, 0.15 - y) * 6.0)) + (m - 0.5) * 0.2; // smooth as the world, licking gently
    float flame = smoothstep(1.0, 0.35, d) * smoothstep(1.0, 0.7, y + (n - 0.5) * 0.35), core = smoothstep(0.5, 0.0, d) * (1.0 - y);
    float ob = smoothstep(0.13, 0.08, length(vec2(p.x * W.x, (p.y + 0.45) * W.y) * 0.5)); flame = max(flame, ob); core = max(core, ob); // the essence itself: a round light at its foot, the flame its wisp
    float glow = exp(-2.6 * length(vec2(p.x, (p.y + 0.25) * 0.75))) * smoothstep(1.0, 0.75, max(abs(p.x), abs(p.y)));
    float a = min(flame * 0.9 + glow * 0.45, 0.95) * W.z;
    vec3 soul = mix(vec3(1.0, 0.9, 0.74), vec3(1.0, 0.99, 0.95), core), c = mix(EC[i].rgb * (0.7 + 0.4 * m), soul, smoothstep(0.85, 0.4, d) * flame); // a soul's cream for all, its region's colour on its rim (user 03/12)
    acc += vec4(c * a, a) * (1.0 - acc.a);
    if (acc.a > a0) FT = min(FT, tb);
  }
  return acc;
}

void main() {
#if !GAME
  WANTN = pickMode == 0;
  if (pickMode == 1) { vec2 h = trace(pro, prd, 60.0); if (DEAD == 1 && h.x < 0.0) discard; o = h.x > 0.0 ? vec4(pro + prd * h.x, h.y) : vec4(0.0, 0.0, 0.0, -1.0); gl_FragDepth = h.x > 0.0 ? h.x / 60.0 : 1.0; return; } // one ray, for aiming
  if (pickMode == 2) { vec3 g = vec3(ivec2(gl_FragCoord.xy), bakeZ) / 63.0 * 2.0 - 1.0; float s = SC[bakeI].x; o = vec4(who(bakeI, (CB[bakeI].xyz + g * CE[bakeI].xyz) * s).x / s, 0.0, 0.0, 1.0); return; } // one layer of a hero's grid
  if (pickMode == 3) { vec2 g = gl_FragCoord.xy / R * 2.0 - 1.0; vec3 so = LO + LX * g.x + LY * g.y; vec2 h = rayMask(so, -SUN, 30.0, 0.0) == 0u ? vec2(-1.0) : trace(so, -SUN, 30.0); if (DEAD == 1 && h.x < 0.0) discard; o = vec4(h.x > 0.0 ? h.x : 1e3, 0.0, 0.0, 1.0); gl_FragDepth = h.x > 0.0 ? h.x / 30.0 : 1.0; return; } // the sun's view: only the heroes cast (the ground and the stage, left out, are most of it)
#endif
  vec2 uv = ((gl_FragCoord.xy + OFF) * 2.0 - R) / R.y; // OFF: baking a piece of the screen into its own picture (the paws, 06/12)
  vec3 rd = normalize(cam * vec3(uv * fov, -1.0)), ro = eye;
  vec2 h = trace(ro, rd, 60.0);
#if GAME
  // in the game: only the heroes, over the world three.js drew (the depth test hides them behind it), in its fog and its film curve
  vec4 fg = vec4(0.0);
#if DEAD
  fg = fires(ro, rd, h.x); // the dead's essences: their fire and their beam, blended over the world (and over their body)
#endif
  if (h.x < 0.0 && fg.a <= 0.0) discard;
  float zg = (h.x > 0.0 ? h.x : FT) * -dot(rd, cam[2]);
  o = h.x > 0.0 ? vec4(tone(mix(shade(ro + rd * h.x, rd, h.y), FOGC, smoothstep(FOGR.x, FOGR.y, zg))) * (1.0 - fg.a) + fg.rgb, 1.0) : fg;
  gl_FragDepth = h.x > 0.0 && h.y != BLOODP && fly[int(h.y) / 10000] >= 64 ? 0.0 : clamp(((CF + CN) / (CF - CN) - 2.0 * CF * CN / (CF - CN) / zg) * 0.5 + 0.5, 0.0, 1.0); // the paws in the eye: in front of all, even a wall at arm's length (drawn k× farther, they went behind it)
  return;
#endif
  if (DEAD == 1 && h.x < 0.0) discard;
  float fog = 1.0 - exp(-h.x * h.x * 0.0006);
  vec3 c = h.x > 0.0 ? mix(shade(ro + rd * h.x, rd, h.y), sky(normalize(vec3(rd.x, 0.02, rd.z))), fog) : sky(rd);
  c *= 0.7;
  c = c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14); // ACES's fit
  o = vec4(pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2)), 1.0);
  vec4 fl = fires(ro, rd, h.x); o.rgb = o.rgb * (1.0 - fl.a) + fl.rgb;
  o.a = (h.x > 0.0 ? floor(min(h.x, 59.0) * 1000.0) : 60000.0) + min(AMB * (1.0 - fog) * (1.0 - fl.a), 0.999); // for the occlusion pass: the distance in mm, and the share it darkens
  float z = h.x * -dot(rd, cam[2]); // the depth, as a camera would write it, so the flying bits hide behind bodies
  gl_FragDepth = h.x > 0.0 ? clamp((${f((FAR + NEAR) / (FAR - NEAR))} - ${f((2 * FAR * NEAR) / (FAR - NEAR))} / z) * 0.5 + 0.5, 0.0, 1.0) : 1.0;
}`;

// two programs from one text: the living without any death code (it cost them even unused), the dying drawn over them

export { MORT, STUN, IMP, deathT, deathR, rot, mul, app, add, I3, mv, RX, RY, RZ, place, tf, ellZ, E, S0, Bx, Y, Rc, N, chain, cone, digits, lin, PAL, PROP, WOUND, BONE, palette, BLACK, VIOLET, CREAM, WOOD, STONE, GM, SPECIES, balls, hull, moved, mirror, around, f, v3, isI, m3, local, stmt, piece, eyeOf, HOME, DSP, DSPK, dsp, EDUR, EREADY, STILL, species, glslWho, WHO, SPAN, HIT, MAXHIT, NPUD, FS };
