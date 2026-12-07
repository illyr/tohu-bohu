// lisse.js's arithmetic with no import (no three): the page and the workers (lisse-travail.js) both run it. Import maps don't reach workers, so nothing here may import "three".
// A primitive that can cross to a worker carries its spec (plain data) next to its closure: make(spec) builds the same closure there (user 05/12: « faire travailler plusieurs cœurs »)
export const boxed = (f, lo, hi) => Object.assign(f, { box: [lo, hi] });
const tag = (f, spec) => Object.assign(f, { spec });
// a standing cut cone, its foot at c, hh high, radius r1 at the foot and r2 at the top, every edge rounded by rr (Inigo Quilez's capped cone): a fir's tiers, a trunk's flare
export const cup = (c, hh, r1, r2, rr = 0) => tag(boxed((x, y, z) => {
  const a = r1 - rr, b = r2 - rr, h = hh / 2 - rr, qx = Math.hypot(x - c[0], z - c[2]), qy = y - c[1] - hh / 2;
  const cax = qx - Math.min(qx, qy < 0 ? a : b), cay = Math.abs(qy) - h, k2x = b - a, k2y = 2 * h, t = Math.min(1, Math.max(0, ((b - qx) * k2x + (h - qy) * k2y) / (k2x * k2x + k2y * k2y)));
  const cbx = qx - b + k2x * t, cby = qy - h + k2y * t, s = cbx < 0 && cay < 0 ? -1 : 1;
  return s * Math.sqrt(Math.min(cax * cax + cay * cay, cbx * cbx + cby * cby)) - rr;
}, [c[0] - Math.max(r1, r2), c[1], c[2] - Math.max(r1, r2)], [c[0] + Math.max(r1, r2), c[1] + hh, c[2] + Math.max(r1, r2)]), ["cup", c, hh, r1, r2, rr]);
// a box of half sizes q + r, its edges rounded by r; a ball of radius r (both centred, no box: they live inside an xf)
export const rbox = (q, r) => tag((x, y, z) => { const a = Math.abs(x) - q[0], b = Math.abs(y) - q[1], c = Math.abs(z) - q[2]; return Math.hypot(Math.max(a, 0), Math.max(b, 0), Math.max(c, 0)) + Math.min(Math.max(a, b, c), 0) - r; }, ["rbox", q, r]);
export const sphere = (r) => tag((x, y, z) => Math.hypot(x, y, z) - r, ["sphere", r]);
// f seen through e (a mesh's inverse matrix, 16 numbers column-major), its distance scaled by s (the smallest scale)
export const xf = (e, s, f) => tag((x, y, z) => f(e[0] * x + e[4] * y + e[8] * z + e[12], e[1] * x + e[5] * y + e[9] * z + e[13], e[2] * x + e[6] * y + e[10] * z + e[14]) * s, ["xf", e, s, f.spec]);
export const make = ([t, ...a]) => (t === "xf" ? xf(a[0], a[1], make(a[2])) : { cup, rbox, sphere }[t](...a));

// ---- a part: layers in order, each { d, rgb, k (melt into what is before it, 0 sharp) } or a paint { d, rgb, paint: true, fade (its edge's width, 8 mm) } that only colours what lies inside it
export const field = (layers, x, y, z, col) => {
  let d = 1e9;
  for (const L of layers) {
    if (!L.paint && d < 1e8) { const [lo, hi] = L.d.box, gx = Math.max(lo[0] - x, 0, x - hi[0]), gy = Math.max(lo[1] - y, 0, y - hi[1]), gz = Math.max(lo[2] - z, 0, z - hi[2]); const m = d + (L.k ?? 0), g2 = gx * gx + gy * gy + gz * gz; if (g2 > 0 && (m <= 0 || g2 >= m * m)) continue; } // its box farther than what is there: it changes nothing (a tree's sixty layers, 02/12)
    const e = L.d(x, y, z);
    if (L.paint) { const f = L.fade ?? 0.008; if (col && e < f / 2) { const w = Math.min(1, (f / 2 - e) / f); for (let i = 0; i < 3; i++) col[i] += (L.rgb[i] - col[i]) * w; } continue; }
    if (!L.k) { if (e < d) { d = e; if (col) col.splice(0, 3, ...L.rgb); } continue; }
    const h = Math.min(1, Math.max(0, 0.5 + (0.5 * (e - d)) / L.k)); // IQ's smooth min, the colour mixed with it
    d = e + (d - e) * h - L.k * h * (1 - h);
    if (col) for (let i = 0; i < 3; i++) col[i] = L.rgb[i] + (col[i] - L.rgb[i]) * h;
  }
  return d;
};
// the part's meshes as arrays { pos, nor, col, idx } (lisse.js makes them geometries): layers grouped by fine, each group fitted to most triangles
// most: at most about that many triangles, the grid coarsened to fit (the normals stay the field's: only the outline shows it). Measured 02/12: a 1 cm grid gave a cat 55 000
// fine: the small bits (eyes, ears, noses) baked apart on a tight grid and put in the same mesh: coarse, an eye was a blot (02/12); fine: 0.02 gives that bit's grid (a birch's marked trunk under its crown)
export const cuire = (layers, h, most = 900) => {
  const groups = new Map();
  for (const L of layers) { const k = !L.fine ? 0 : L.fine < 0.5 ? L.fine : Math.min(...[h].flat(), 0.0045); (groups.get(k) ?? groups.set(k, []).get(k)).push(L); }
  return [...groups].map(([k, ls]) => (k ? fit(ls, k, ls[0].fine < 0.5 ? most : Math.max(most, 1500)) : fit(ls, h, most)));
};
const fit = (layers, h, most) => { const g = nets(layers, h), n = g.idx.length / 3; return n > most * 1.15 ? nets(layers, [h].flat().map((v) => v * Math.sqrt(n / most))) : g; };
// the field sampled every h metres in its box, a vertex per cell the surface crosses (the mean of its crossings), a quad per crossed grid edge
// h: one step, or [x, y, z] steps: a wing or a tail is a thin sheet, fine across, coarse along (02/12)
const nets = (layers, h0) => {
  const hv = [h0].flat(), H = hv.length === 3 ? hv : [hv[0], hv[0], hv[0]], h = Math.min(...H);
  const solid = layers.filter((L) => !L.paint), pad = 2 * Math.max(...H) + Math.max(0, ...solid.map((L) => L.k ?? 0));
  const lo = [0, 1, 2].map((i) => Math.min(...solid.map((L) => L.d.box[0][i])) - pad), hi = [0, 1, 2].map((i) => Math.max(...solid.map((L) => L.d.box[1][i])) + pad);
  const n = lo.map((v, i) => Math.ceil((hi[i] - v) / H[i]) + 1), [nx, ny] = n, at = (i, j, k) => i + nx * (j + ny * k);
  const val = new Float32Array(n[0] * n[1] * n[2]);
  // along each row, far from the surface the distance only says « still outside » (or inside): it drops by at most a step a step, so the field is only read again once it may be near (a tree's empty box, 02/12)
  const step = 1.5 * H[0];
  for (let k = 0; k < n[2]; k++) for (let j = 0; j < n[1]; j++) for (let i = 0, est = 0, sg = 1; i < n[0]; i++) {
    if (est > 2 * H[0]) { val[at(i, j, k)] = sg * est; est -= step; continue; }
    const v = field(layers, lo[0] + i * H[0], lo[1] + j * H[1], lo[2] + k * H[2]);
    val[at(i, j, k)] = v; sg = v < 0 ? -1 : 1; est = Math.abs(v) - step;
  }
  const vert = new Int32Array(val.length).fill(-1), pos = [], nor = [], colr = [], idx = [], col = [0, 0, 0], e = h * 0.25;
  const C = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0], [0, 0, 1], [1, 0, 1], [0, 1, 1], [1, 1, 1]], E = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
  for (let k = 0; k < n[2] - 1; k++) for (let j = 0; j < n[1] - 1; j++) for (let i = 0; i < n[0] - 1; i++) {
    const v = C.map(([a, b, c]) => val[at(i + a, j + b, k + c)]);
    if (v.every((s) => s < 0) || v.every((s) => s >= 0)) continue;
    let sx = 0, sy = 0, sz = 0, m = 0;
    for (const [a, b] of E) if (v[a] < 0 !== v[b] < 0) { const t = v[a] / (v[a] - v[b]); sx += C[a][0] + (C[b][0] - C[a][0]) * t; sy += C[a][1] + (C[b][1] - C[a][1]) * t; sz += C[a][2] + (C[b][2] - C[a][2]) * t; m++; }
    const x = lo[0] + (i + sx / m) * H[0], y = lo[1] + (j + sy / m) * H[1], z = lo[2] + (k + sz / m) * H[2];
    const g = [field(layers, x + e, y, z) - field(layers, x - e, y, z), field(layers, x, y + e, z) - field(layers, x, y - e, z), field(layers, x, y, z + e) - field(layers, x, y, z - e)], gl = Math.hypot(...g) || 1;
    field(layers, x, y, z, col);
    vert[at(i, j, k)] = pos.length / 3;
    pos.push(x, y, z); nor.push(g[0] / gl, g[1] / gl, g[2] / gl); colr.push(...col);
  }
  // each crossed edge: the four cells round it, turned so the face looks out (from the inside end toward the outside one)
  const quad = (a, b, c, d, out) => { if (out) idx.push(a, b, c, a, c, d); else idx.push(a, c, b, a, d, c); };
  for (let k = 1; k < n[2] - 1; k++) for (let j = 1; j < n[1] - 1; j++) for (let i = 1; i < n[0] - 1; i++) {
    const s = val[at(i, j, k)] < 0;
    if (s !== val[at(i + 1, j, k)] < 0) quad(vert[at(i, j - 1, k - 1)], vert[at(i, j, k - 1)], vert[at(i, j, k)], vert[at(i, j - 1, k)], s);
    if (s !== val[at(i, j + 1, k)] < 0) quad(vert[at(i - 1, j, k - 1)], vert[at(i - 1, j, k)], vert[at(i, j, k)], vert[at(i, j, k - 1)], s);
    if (s !== val[at(i, j, k + 1)] < 0) quad(vert[at(i - 1, j - 1, k)], vert[at(i, j - 1, k)], vert[at(i, j, k)], vert[at(i - 1, j, k)], s);
  }
  return { pos: new Float32Array(pos), nor: new Float32Array(nor), col: new Float32Array(colr), idx: pos.length / 3 > 65535 ? new Uint32Array(idx) : new Uint16Array(idx) }; // the index type three's setIndex(array) picked
};
