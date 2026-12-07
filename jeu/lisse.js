import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { boxed, cuire } from "./lisse-calcul.js";
// The smooth beasts (user 02/12: « les chats / rats / et autres animaux vivants à faire en mode lisse »): each part of a beast a few signed distances melted together,
// as poc/bestioles.js draws them per pixel, baked once into a mesh by surface nets. kit.js's rigs, pivots and walks stay; one draw a part as before; the normals come from the field, so no facet shows.

// ---- the primitives: (x, y, z) => distance, each carrying its box [lo, hi] for the bake's grid
export const ell = (c, r) => boxed((x, y, z) => {
  const px = (x - c[0]) / r[0], py = (y - c[1]) / r[1], pz = (z - c[2]) / r[2], k0 = Math.hypot(px, py, pz), k1 = Math.hypot(px / r[0], py / r[1], pz / r[2]);
  return k1 < 1e-9 ? -Math.min(...r) : (k0 * (k0 - 1)) / k1;
}, c.map((v, i) => v - r[i]), c.map((v, i) => v + r[i]));
export const ball = (c, r) => ell(c, [r, r, r]);
// a cone with a ball at each end, radius r1 at a and r2 at b (Inigo Quilez's exact one)
export const cone = (a, b, r1, r2) => boxed((x, y, z) => {
  const bx = b[0] - a[0], by = b[1] - a[1], bz = b[2] - a[2], l2 = bx * bx + by * by + bz * bz, rr = r1 - r2, a2 = l2 - rr * rr, il2 = 1 / l2;
  const px = x - a[0], py = y - a[1], pz = z - a[2], yy = px * bx + py * by + pz * bz, zz = yy - l2;
  const xx = px * l2 - bx * yy, xy = py * l2 - by * yy, xz = pz * l2 - bz * yy, x2 = xx * xx + xy * xy + xz * xz, y2 = yy * yy * l2, z2 = zz * zz * l2, k = Math.sign(rr) * rr * rr * x2;
  if (Math.sign(zz) * a2 * z2 > k) return Math.sqrt(x2 + z2) * il2 - r2;
  if (Math.sign(yy) * a2 * y2 < k) return Math.sqrt(x2 + y2) * il2 - r1;
  return (Math.sqrt((x2 * a2) * il2) + yy * rr) * il2 - r1;
}, [0, 1, 2].map((i) => Math.min(a[i] - r1, b[i] - r2)), [0, 1, 2].map((i) => Math.max(a[i] + r1, b[i] + r2)));
export { cup, rbox, sphere, xf } from "./lisse-calcul.js"; // a fir's tiers, a trunk's flare (with the monsters' rbox, sphere, xf: what can cross to a worker)
// a tapering chain of cones through the points (tails, necks)
export const chain = (pts, r0, r1) => pts.slice(1).map((q, k) => cone(pts[k], q, r0 + ((r1 - r0) * k) / (pts.length - 1), r0 + ((r1 - r0) * (k + 1)) / (pts.length - 1)));
// mirrored in x: what is written for +x is on both sides
export const x2 = (f) => boxed((x, y, z) => f(Math.abs(x), y, z), [-f.box[1][0], f.box[0][1], f.box[0][2]], [...f.box[1]]);
// squashed to a slab th thick round the plane n·p = o (ears): n a unit vector
export const slab = (f, n, o, th) => boxed((x, y, z) => Math.max(f(x, y, z), Math.abs(x * n[0] + y * n[1] + z * n[2] - o) - th), ...f.box);

// ---- a part: layers in order, each { d, c (colour), k (melt into what is before it, 0 sharp) } or a paint { d, c, paint: true, fade (its edge's width, 8 mm) } that only colours what lies inside it
// baked once into meshes by surface nets (lisse-calcul.js cuire); h the grid step, most about the most triangles
const rgb = (hex) => new THREE.Color(hex).toArray(); // linear, as the vertex colours are read
const layers = (parts) => parts.flat().map((L) => ({ ...L, rgb: rgb(L.c) }));
const geo = ({ pos, nor, col, idx }) => {
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(pos, 3)); g.setAttribute("normal", new THREE.BufferAttribute(nor, 3)); g.setAttribute("color", new THREE.BufferAttribute(col, 3));
  g.setIndex(new THREE.BufferAttribute(idx, 1)); g.computeBoundingSphere();
  return g;
};
const one = (gs) => (gs.length > 1 ? mergeGeometries(gs.map(geo)) : geo(gs[0]));
export const bake = (parts, h, most = 900) => one(cuire(layers(parts), h, most));
// the same on another core (user 05/12): a pool of module workers, each job to the first free one; layers whose d has no spec, no Worker or ?worker=0: baked here as before
const ASKED = typeof location !== "undefined" && new URLSearchParams(location.search).get("worker") === "0";
let pool = null, nid = 0;
const queue = [], free = [], wait = new Map();
const next = () => { while (queue.length && free.length) { const w = free.pop(), j = queue.shift(); w.job = j.msg.id; w.postMessage(j.msg); } };
const hire = () => {
  const w = new Worker(new URL("./lisse-travail.js", import.meta.url), { type: "module" });
  const done = (gs) => { const j = wait.get(w.job); wait.delete(w.job); w.job = null; free.push(w); next(); j?.(gs); };
  w.onmessage = ({ data }) => done(data.gs);
  w.onerror = (ev) => { ev.preventDefault(); console.warn("lisse-travail", ev.message); done(null); }; // its job baked here instead
  return w;
};
export const bakeAsync = (parts, h, most = 900) => {
  const ls = layers(parts);
  if (ASKED || typeof Worker === "undefined" || !ls.every((L) => L.d.spec)) return Promise.resolve(one(cuire(ls, h, most)));
  if (!pool) free.push(...(pool = [...Array(Math.max(1, Math.min(8, (navigator.hardwareConcurrency || 2) - 1)))].map(hire)));
  const id = ++nid, msg = { id, h, most, layers: ls.map(({ d, c, ...L }) => ({ ...L, spec: d.spec, box: d.box })) };
  return new Promise((ok) => { wait.set(id, (gs) => ok(gs ? one(gs) : one(cuire(ls, h, most)))); queue.push({ msg }); next(); });
};
// the one material of every smooth beast: the colours are in the vertices, the shading smooth
export const SMOOTH = new THREE.MeshStandardMaterial({ color: 0xffffff, vertexColors: true, roughness: 0.85 });

