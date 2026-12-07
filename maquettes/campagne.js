// The countryside at the final level of detail, joined in monde.html (vignette.js with the body's data-zone).
// carte.js's cells, each at its level (3 m): olive meadows in terraces, brown clods along their edges, cliffs of violet rock banded brown up top between the levels;
// woods of round firs and white birches, the brook and the pond, the torrent and its plank bridges, its fall into the gorge onto a beach, the sea round it and its stacks; the road's flagstone stairs;
// the hamlet: thatched stone cottages round a well, a vegetable patch in its fence; a ring of standing stones, pink boulders; the giant tree seen from the town.
import * as THREE from "three";
import { HALF, ITEMS, K, STOREY, WADE, WADING, at, cellAt, cells, hash, noise, shade, shoreline, spill } from "./carte.js";
import * as kit from "./kit.js";
import { fallTexture, seaTexture, waterTexture } from "./montagne.js";
import { waterMaterial } from "./voxelfx.js";

const CLIFF = ["#4A4262", "#544A6C", "#5E5274"], LIP = [new THREE.Color("#8A9A3C"), new THREE.Color("#8A9A3C"), new THREE.Color("#7E8C3C"), new THREE.Color("#66722F"), new THREE.Color("#525C28")], DEEP = new THREE.Color("#2A2640"), STAIR = "#C4C0A2", PLANK = "#8A5A34";
const QUAD = [[-1, -1], [-1, 1], [1, 1], [-1, -1], [1, 1], [1, -1]];
const WATER = new Set(["torrent", "falls", "shallow", "pond"]), SINK = 0.9; // the water under its banks
const DROP = 24, SEA = 14, SAND = new THREE.Color("#F2DCA8"), WETSAND = new THREE.Color("#B89C72"); // the gorge: its walls DROP down under its rim, the sea SEA under the lowest rim
const COTTAGES = [[9, 61, 0.1], [21, 58.5, -0.15], [11, 76, Math.PI / 2 + 0.1], [24, 72, -Math.PI / 2 + 0.12]], HOUSE = [6, 5, 4.2]; // x, z, turn: the hamlet round its well, east of the road at its foot; each cottage w, d and its eaves' height
const WELL = [16, 67.5], PATCH = { x0: 2.5, z0: 64, x1: 8, z1: 70 }; // the well amid the cottages, the vegetable patch by the road
const GIANT = { x: -14, z: 132, h: 36, r: 15 }; // the landmark seen from the town: a tree 36 m high, its crown under the low clouds, in the clearing by the pond, off the south road as the snowman is off the north one
const MENHIRS = { x: 58, z: 70, r: 5, n: 7 }; // a ring of standing stones on the meadow east of the hamlet
const OPEN = -1.2, GRANITE = ["#C8927A", "#D6A68A", "#BE8A78"], LICHEN = ["#B4AC9E", "#C2B8A8"], WET = "#5A4640"; // the open sea, just under the beyond's plane; the coast's pink granite, grey with lichen on top, dark at the waterline
const BAY = kit.canvasTexture(512, 512, (g, w) => { // the coast's sea: a deep muted teal, soft swells, a few flecks of foam (darker after the user's reference, 2026-11-30)
  g.fillStyle = "#24707C";
  g.fillRect(0, 0, w, w);
  for (let k = 0; k < 120; k++) { g.fillStyle = k % 2 ? "#2E8088" : "#1E6070"; g.beginPath(); g.ellipse(hash(k, 13) * w, hash(k, 14) * w, 20 + hash(k, 15) * 60, 3 + hash(k, 16) * 5, 0, 0, 7); g.fill(); }
  for (let k = 0; k < 25; k++) { g.fillStyle = "#CFE4E0"; g.beginPath(); g.ellipse(hash(k, 17) * w, hash(k, 18) * w, 2 + hash(k, 19) * 5, 1 + hash(k, 20) * 1.2, 0, 0, 7); g.fill(); }
});
const shoreZ = (x) => shoreline(x / K) * K, PATH = [3.2, 5.6], FENCE = 2.8; // the coast's line in metres; the coastal path that far in from it, the rope fence along the cliff's edge
export const campagne = (scene, x0, z0, x1, z1) => {
  const inside = (c) => c && c.zone === "campagne" && c.x > x0 && c.x < x1 && c.z > z0 && c.z < z1, box = cells.filter(inside);
  const parts = { props: [], stones: [], blocks: [], solids: [], keep: [] };
  const wet = (c) => WATER.has(c?.type), low = (c) => c?.type === "void", ocean = (c) => c?.type === "sea", road = (c) => c?.type === "path" || c?.type === "stairs" || c?.type === "passage", woody = (c) => c?.type === "wood";
  const cols = []; // the road's stairs: a column of stair cells per flight, from its low level to its high one, down to the centre's street where the road leaves it; a stair cell lies at its flight's foot
  for (const c of box.filter((c) => c.type === "stairs").sort((a, b) => a.i - b.i || a.j - b.j)) { const col = cols.at(-1), p = col?.at(-1); if (p?.i === c.i && p.j === c.j - 1) col.push(c); else cols.push([c]); } // shortcut: flights along z only, the south road
  const flights = cols.map((col) => {
    const run = [at(col[0].i, col[0].j - 1), ...col, at(col[0].i, col.at(-1).j + 1)].filter((n) => col.includes(n) || n?.zone === "centre");
    const lo = Math.min(...run.map((c) => c.level)), hi = Math.max(...run.map((c) => c.level)), up = run.find((c) => c.level === hi).z > run.find((c) => c.level === lo).z ? 1 : -1;
    return { col, lo, hi, up };
  }), flightFoot = new Map(flights.flatMap((f) => f.col.map((c) => [c, f.lo])));
  const seaY = Math.min(...box.filter(low).map((c) => c.level)) * STOREY - SEA, off = (c) => !c && z1 >= HALF; // off: past the world's south edge, the open sea
  const top = (c) => (off(c) || ocean(c) ? OPEN : !inside(c) ? 0 : wet(c) ? c.level * STOREY - SINK - (WADE.has(c.type) ? WADING : 0) : low(c) ? c.level * STOREY - DROP : (c.type === "stairs" ? flightFoot.get(c) : c.level) * STOREY);
  const spans = [], deckY = new Map(); // the bridges, a deck per span at its lowest bank
  for (const c of box) if (c.type === "bridge" && !deckY.has(c)) { const run = new Set([c]); for (const b of run) for (const [a, e] of kit.DIRS) { const n = at(b.i + a, b.j + e); if (inside(n) && n.type === "bridge") run.add(n); } const y = Math.min(...[...run].map((n) => n.level)) * STOREY; run.forEach((n) => deckY.set(n, y)); spans.push([...run]); }
  const floor = (x, z) => { const c = cellAt(x, z); return deckY.get(c) ?? top(c); };
  const { shift, cut, roll, lips } = kit.rims(inside, top, floor); // the rims rounded, a lip of turf rolled over them
  const rect = (out, xa, za, xb, zb, y, uvs) => { for (const [x, z] of [[xa, za], [xa, zb], [xb, zb], [xa, za], [xb, zb], [xb, za]]) { out.push(x, y, z); uvs?.push(x / 6, z / 6); } };

  // the ground: a quad per cell at its level, drawn by the kit's shader; the kinds' edges made wavy
  const kind = (x, z) => { const c = cellAt(x + (noise(x, z, 3) - 0.5) * 2.4, z + (noise(z + 40, x, 3) - 0.5) * 2.4); const d = shoreZ(x) - z; return road(c) || (d > PATH[0] && d < PATH[1] && ["ground", "path", "stairs"].includes(c?.type)) ? "flagstones" : spill(x, z) ?? "meadow"; };
  const ground = [], cliff = [], colours = [], hang = [], breakers = [], shore = [], water = {}, uv = {};
  const flowOf = (c) => (c.type === "falls" || c.type === "bridge" ? "torrent" : c.type);
  for (const c of box) if (!wet(c) && !low(c) && !ocean(c) && c.type !== "bridge") for (const [dx, dz] of QUAD) ground.push(...shift(c.x + dx, top(c), c.z + dz, top(c)));
  // the cliffs: a wall wherever a cell stands over its neighbour, in kit.crag violet rock (ledges, buttresses, cracks), wide tones, lighter up top; down the gorge in rows of 3 m, darker deeper; over a meadow's or a wood's, a lip of turf rolled over the edge; a row of brown clods along a terrace's edge
  for (const c of box) kit.DIRS.forEach(([a, b], k) => {
    const n = at(c.i + a, c.j + b), y1 = top(c), y0 = top(n);
    if (y1 - y0 < 0.05 || (low(c) && low(n)) || (wet(c) && wet(n)) || c.type === "bridge") return;
    const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a], s = c.i * 4 + k + c.j * 7919, t = 0.3 + hash(s, 1) * 0.4, coast = ocean(n) || off(n), gap = low(n) || coast;
    const yb = coast ? OPEN - 1.5 : y0; // the coast down under the waves
    const turf = ["ground", "wood", "ridge"].includes(c.type) && n?.type !== "stairs", L = turf ? Math.min(0.55, (y1 - y0) * 0.45) : 0, ys = kit.cliffRows(yb, y1, L), last = ys.length - 1;
    ys[last] -= L * 0.8; // the rock tucked under the lip
    const tame = n?.type === "stairs" ? 0 : 1, st = (e) => { const m = at(c.i + px * e, c.j + pz * e), mn = m && at(m.i + a, m.j + b); return !!mn && Math.abs(top(m) - y1) < 0.05 && Math.abs(top(mn) - top(n)) < 0.05; }, ends = [st(-1), st(1)];
    const v = (u, r) => { // kit.crag's rock, none at a corner where the wall turns, nor into the steps; the corners rounded
      const w = u * 2 - 1, X = ex + px * w, Z = ez + pz * w, o = (u === 0 && !ends[0]) || (u === 1 && !ends[1]) ? 0 : kit.cragged(X, ys[r], Z, a, b, y1, kit.ROCK.campagne) * tame, p = shift(X, ys[r], Z, y1);
      return [p[0] + a * o, p[1], p[2] + b * o];
    };
    const big = hash(Math.floor((ex + 300) / 7), Math.floor((ez + 300) / 7) + 3); // the rock's tone over 7 m, wide facets rather than a patchwork
    for (let r = 0; r + 1 < ys.length; r++) for (const [u0, u1] of kit.CSPANS) {
      const q = [v(u0, r), v(u1, r), v(u1, r + 1), v(u0, r + 1)], h = hash(s + r, u0 * 2 + 5);
      const col = new THREE.Color(!coast ? CLIFF[Math.min(2, Math.floor(big * 2.4 + h * 0.8))] : ys[r + 1] < OPEN + 0.4 ? WET : r === ys.length - 2 ? LICHEN[Math.floor(h * 2)] : GRANITE[Math.floor(h * 3)]);
      if (!coast) col.offsetHSL(0, 0, r === ys.length - 2 ? 0.035 : -0.012 * (ys.length - 2 - r));
      if (low(n)) col.lerp(DEEP, Math.min(1, (y1 - ys[r + 1]) / 14)); // darker deeper down the gorge, not down the sea cliff
      kit.cragTone(col, q, a, b, kit.ROCK.campagne);
      for (const m of [0, 2, 1, 0, 3, 2]) { cliff.push(...q[m]); colours.push(col.r, col.g, col.b); }
    }
    const rim = (u) => { const q = v(u, last); q[1] = y1; return q; };
    if (!wet(c)) for (const [u0, u1] of kit.CSPANS) kit.upward(ground, [ex, y1, ez], rim(u0), rim(u1)); // the rock's top, ground over it
    if (L) roll(rim, ex, ez, a, b, px, pz, y1, L, LIP);
    const lo = Math.min(ex - px - a, ex + px), hi = Math.max(ex - px - a, ex + px), lz = Math.min(ez - pz - b, ez + pz), hz = Math.max(ez - pz - b, ez + pz); // a metre in under this cell, at the lower side's height
    if (inside(n) && wet(n)) rect((water[flowOf(n)] ??= []), lo, lz, hi, hz, n.level * STOREY - SINK, (uv[flowOf(n)] ??= []));
    else if (inside(n) && !low(n) && !ocean(n) && n.type !== "bridge" && n.type !== "stairs") rect(ground, lo, lz, hi, hz, y0);
    if (coast && !wet(c)) { // the coast's foot: rounded blocks heaped half in the sea, foam round them, now and then a tor jutting out of the cliff and a wave breaking
      const w = (hash(s, 24) - 0.5) * 1.2;
      if (hash(s, 20) < 0.6) hang.push(["foam", ex + a * 0.7 + px * w, OPEN, ez + b * 0.7 + pz * w, 1.2 + hash(s, 25) * 0.8, hash(s, 26) * 6.28]);
      if (hash(s, 21) < 0.5) hang.push(["boulders", ex + a * (1.4 + hash(s, 27) * 1.6) + px * w, OPEN - 0.5, ez + b * (1.4 + hash(s, 27) * 1.6) + pz * w, 0.8 + hash(s, 28) * 0.7, hash(s, 29) * 6.28]);
      if (hash(s, 22) < 0.09) hang.push(["granite", ex + a, y1 - 4.2, ez + b, 0.8 + hash(s, 30) * 0.4, hash(s, 31) * 6.28]);
      if (hash(s, 23) < 0.05) breakers.push([ex + a * 2.5, ez + b * 2.5, a, b]);
      shore.push([ex + a * 0.6, ez + b * 0.6, a, b, y1]);
    }
    if (c.type === "ground" || c.type === "wood") if (!road(n) && !coast && y1 - y0 > 1 && hash(s, 9) < 0.7) for (let q = 0, m = 1 + Math.floor(hash(s, 10) * 3); q < m; q++) { const w = ((q + 0.5) / m) * 2 - 1 + (hash(s, q + 11) - 0.5) * 0.4; hang.push(["clod", ex - a * 0.35 + px * w, y1, ez - b * 0.35 + pz * w, 0.7 + hash(s, q + 14) * 0.6, hash(s, q + 17) * 6.28]); } // the edge lined with clods, as LBA's terraces
  });
  const mesh = (pos, material, extra) => {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    if (extra) g.setAttribute(...extra);
    g.computeVertexNormals();
    const m = new THREE.Mesh(g, material);
    m.castShadow = m.receiveShadow = true;
    scene.add(m);
    return m;
  };
  mesh(ground, kit.groundMaterial(kind, x0 - 1, z0 - 1, x1 + 1, z1 + 1));
  mesh(cliff, kit.paint(0xffffff, { vertexColors: true }), ["color", new THREE.Float32BufferAttribute(colours, 3)]).userData.rock = true; // smoothWorld rounds it and blends its colours
  lips(scene);


  // the torrent: teal water, flecked with foam, a step of water down between two of its levels; where it meets the gorge, a fall down to the beach, foam on its lip and at its foot
  const fall = [], fallUV = [], feet = [];
  const FLOW = { torrent: [0, 0.5], shallow: [0, -0.15], pond: [0.012, 0.008] }; // uv a second, 6 m to one: the torrent north to its fall at 3 m/s, the brook south into the pond, the pond barely drifting
  for (const c of box) if (wet(c) || c.type === "bridge") for (const [dx, dz] of QUAD) { (water[flowOf(c)] ??= []).push(c.x + dx, c.level * STOREY - SINK, c.z + dz); (uv[flowOf(c)] ??= []).push((c.x + dx) / 6, (c.z + dz) / 6); }
  for (const c of box) if (wet(c)) kit.DIRS.forEach(([a, b], k) => {
    const n = at(c.i + a, c.j + b), y1 = c.level * STOREY - SINK, ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a];
    if (low(n)) {
      const q = [[ex - px, seaY - 2, ez - pz], [ex + px, seaY - 2, ez + pz], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]];
      for (const m of [0, 2, 1, 0, 3, 2]) { fall.push(q[m][0] + a * 0.15, q[m][1], q[m][2] + b * 0.15); fallUV.push((q[m][0] + q[m][2]) / 4, q[m][1] / 12); }
      for (let f = 0; f < 3; f++) hang.push(["foam", ex + px * (f - 1) * 0.7, y1 - 0.1, ez + pz * (f - 1) * 0.7, 0.8 + hash(c.i + f, k) * 0.5, f], ["foam", ex + a * 0.6 + px * (f - 1) * 0.8, seaY, ez + b * 0.6 + pz * (f - 1) * 0.8, 1.2 + hash(c.j + f, k) * 0.6, f]);
      feet.push([ex, ez, a, b]);
    } else if (wet(n) && n.level < c.level) { const y0 = n.level * STOREY - SINK, q = [[ex - px, y0, ez - pz], [ex + px, y0, ez + pz], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]]; for (const m of [0, 2, 1, 0, 3, 2]) { fall.push(...q[m]); fallUV.push((q[m][0] + q[m][2]) / 4, q[m][1] / 12); } }
  });
  const waters = []; // the voxel page's water (2026-12-01)
  for (const k in water) waters.push(mesh(water[k], waterMaterial(kit.flowing(waterTexture, ...FLOW[k])), ["uv", new THREE.Float32BufferAttribute(uv[k], 2)]));
  if (fall.length) mesh(fall, kit.paint(0xffffff, { map: kit.flowing(fallTexture, 0, 0.7), emissive: 0x335a58, roughness: 0.3, side: THREE.DoubleSide }), ["uv", new THREE.Float32BufferAttribute(fallUV, 2)]).castShadow = false;
  if (feet.length) kit.spray(scene, feet, seaY);
  // no rainbow (user 02/12: « l'arc en ciel aussi », enlevé)
  const sea = [], seaUV = [], bay = [], bayUV = []; // the sea, deep blue in the gorge, turquoise along the coast as in the photos: falling in is the end
  for (const c of box) if (low(c) || ocean(c)) for (const [dx, dz] of QUAD) { const [v, uv] = low(c) ? [sea, seaUV] : [bay, bayUV]; v.push(c.x + dx * 1.4, low(c) ? seaY : OPEN, c.z + dz * 1.4); uv.push((c.x + dx) / 24, (c.z + dz) / 24); }
  if (z1 >= HALF) for (const [dx, dz] of QUAD) { const x = dx * 395, z = dz > 0 ? 395 : HALF; bay.push(x, OPEN, z); bayUV.push(x / 24, z / 24); } // the open sea past the coast, out to the fog
  for (const [v, uv, map] of [[sea, seaUV, seaTexture], [bay, bayUV, BAY]]) if (v.length) waters.push(mesh(v, waterMaterial(kit.flowing(map, 0.004, 0.006)), ["uv", new THREE.Float32BufferAttribute(uv, 2)]));
  // the beach the fall lands on: a low hump of sand out from the cliff's foot, wavy at its edge, wet where the sea laps it; a pool of foam where the water hits
  const hump = (x, z) => Math.max(-1, ...feet.map(([fx, fz, a, b]) => 1.3 * (1 - Math.hypot(x - fx - a * 3, z - fz - b * 3) / (6.5 + noise(x, z, 2.5) * 3)))) - 1.8 * Math.max(0, ...feet.map(([fx, fz, a, b]) => 1 - Math.hypot(x - fx - a * 0.8, z - fz - b * 0.8) / 2.4));
  const sand = [], sandColours = [], S = 4, col = new THREE.Color();
  for (const c of box) if (low(c) && feet.length) for (let i = 0; i < S; i++) for (let j = 0; j < S; j++) {
    const q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].map(([u, w]) => { const x = c.x - 1 + (u * 2) / S, z = c.z - 1 + (w * 2) / S; return [x, seaY + hump(x, z), z]; });
    if (q.every((p) => p[1] < seaY - 0.2)) continue;
    for (const m of [0, 2, 1, 0, 3, 2]) { sand.push(...q[m]); col.copy(WETSAND).lerp(SAND, Math.max(0, Math.min(1, (q[m][1] - seaY) / 0.5))); sandColours.push(col.r, col.g, col.b); }
  }
  if (sand.length) mesh(sand, kit.paint(0xffffff, { vertexColors: true, emissive: 0x5a4626 }), ["color", new THREE.Float32BufferAttribute(sandColours, 3)]);

  // the bridges over the torrent: a deck of planks at its banks' level, rope rails on posts along the water; each span its own parts, for the vignette to build apart (a disc cuts it down)
  const bridges = spans.map((span) => ({ cells: span, deck: deckY.get(span[0]), blocks: [], stones: [], props: [], solids: [] }));
  for (const b of bridges) for (const c of b.cells) {
    kit.tread(b.blocks, c.x, b.deck - 0.4, b.deck, c.z, 2, 2, b.cells.every((e) => e.i === c.i), PLANK, c.i * 53 + c.j, 5 + Math.floor(hash(c.i, c.j + 7) * 3)); // boards across the way, laid by hand
    b.solids.push({ x0: c.x - 1, z0: c.z - 1, x1: c.x + 1, z1: c.z + 1, y: b.deck });
    kit.DIRS.forEach(([a, e], k) => {
      if (!wet(at(c.i + a, c.j + e))) return;
      const ex = c.x + a, ez = c.z + e, [px, pz] = [-e, a];
      kit.edging(b.stones, [ex - px, ez - pz], [ex + px, ez + pz], { y: b.deck, h: 0.9, w: 0.14, out: [-a * 0.1, -e * 0.1], colour: kit.WOOD, seed: c.i * 31 + k });
    });
  }
  parts.solids.push(...bridges.flatMap((b) => b.solids));

  // the road's stairs: a flight of pale flagstone steps per column of stair cells
  for (const { col, lo, hi, up } of flights) {
    const za = Math.min(...col.map((c) => c.z)) - 1, len = col.length * 2, n = (hi - lo) * 8, d = len / n, x = col[0].x;
    parts.keep.push(up > 0 ? { x0: x - 1, z0: za - 3, x1: x + 1, z1: za } : { x0: x - 1, z0: za + len, x1: x + 1, z1: za + len + 3 }); // its foot clear
    for (let k = 0; k < n; k++) {
      const z = up > 0 ? za + (k + 0.5) * d : za + len - (k + 0.5) * d, y = lo * STOREY + ((k + 1) * (hi - lo) * STOREY) / n;
      kit.tread(parts.blocks, x, lo * STOREY, y, z, d + 0.02, 2, false, STAIR, k * 131 + col[0].i);
      parts.solids.push({ x0: x - 1.01, z0: up > 0 ? z - d / 2 : za, x1: x + 1.01, z1: up > 0 ? za + len : z + d / 2, y }); // each step runs on under the higher ones
    }
  }

  // the hamlet: thatched stone cottages round the well; each one solid up to its eaves, its door's step and its garden clear; the patch's fence of stakes and planks
  for (const [x, z, ry] of COTTAGES) if (inside(cellAt(x, z))) {
    const [w, d, h] = Math.abs(Math.sin(ry)) > 0.7 ? [HOUSE[1], HOUSE[0], HOUSE[2]] : HOUSE; // shortcut: the solid square to the grid, the cottages turn less than 0.15
    parts.props.push(["cottage", x, 0, z, 1, ry]);
    parts.solids.push({ x0: x - w / 2, z0: z - d / 2, x1: x + w / 2, z1: z + d / 2, y: floor(x, z) + h });
    parts.keep.push({ x0: x - w / 2 - 1.5, z0: z - d / 2 - 1.5, x1: x + w / 2 + 1.5, z1: z + d / 2 + 1.5 });
  }
  if (inside(cellAt(...WELL))) { parts.props.push(["well", WELL[0], 0, WELL[1], 1, 0.3]); parts.keep.push({ x0: WELL[0] - 2, z0: WELL[1] - 2, x1: WELL[0] + 2, z1: WELL[1] + 2 }); }
  if (inside(cellAt(PATCH.x0, PATCH.z0))) {
    const { x0: a, z0: b, x1: c, z1: e } = PATCH, y = floor(a, b);
    parts.props.push(["patch", (a + c) / 2, 0, (b + e) / 2, 1, 0]);
    for (const [p, q] of [[[a, b], [c, b]], [[c, b], [c, e - 1.6]], [[c, e], [a, e]], [[a, e], [a, b]]]) kit.edging(parts.stones, p, q, { y, h: 0.8, w: 0.12, out: [0, 0], colour: kit.WOOD, seed: p[0] * 7 + p[1] }); // a gap for its gate, towards the cottages
    parts.keep.push({ x0: a - 0.5, z0: b - 0.5, x1: c + 0.5, z1: e + 0.5 });
  }
  // the standing stones, in a ring on the meadow, one fallen
  if (inside(cellAt(MENHIRS.x, MENHIRS.z))) parts.keep.push({ x0: MENHIRS.x - MENHIRS.r - 2, z0: MENHIRS.z - MENHIRS.r - 2, x1: MENHIRS.x + MENHIRS.r + 2, z1: MENHIRS.z + MENHIRS.r + 2 }); // the ring kept clear
  if (inside(cellAt(MENHIRS.x, MENHIRS.z))) for (let k = 0; k < MENHIRS.n; k++) {
    const a = (k / MENHIRS.n) * 6.283 + hash(k, 120) * 0.3, x = MENHIRS.x + Math.cos(a) * MENHIRS.r, z = MENHIRS.z + Math.sin(a) * MENHIRS.r;
    parts.props.push([k === 3 ? "menhirdown" : "menhir", x, 0, z, 0.9 + hash(k, 121) * 0.5, a]);
    parts.solids.push({ x0: x - 0.5, z0: z - 0.5, x1: x + 0.5, z1: z + 0.5, y: floor(x, z) + (k === 3 ? 0.8 : 3) });
  }
  // the giant tree: a trunk 5 m thick, its crown 30 m across; solid to its fork
  if (inside(cellAt(GIANT.x, GIANT.z))) {
    const { x, z, h, r } = GIANT, y = floor(x, z);
    hang.push(["giant", x, y - 0.3, z, h / 44, 0.6]);
    parts.solids.push({ x0: x - 3.2, z0: z - 3.2, x1: x + 3.2, z1: z + 3.2, y: y + h * 0.5 }); // its strands, not its roots
    parts.keep.push({ x0: x - 4, z0: z - 4, x1: x + 4, z1: z + 4 });
  }
  // the sea's stacks, round the beach: brown pillars of rock standing out of the water
  for (const c of box) if (low(c) && hash(c.i + 130, c.j) < 0.05 && (!feet.length || hump(c.x, c.z) < -0.6)) hang.push(["seastack", c.x + (hash(c.i, c.j + 131) - 0.5), seaY - 1, c.z + (hash(c.i + 131, c.j) - 0.5), 1 + hash(c.i, c.j + 132) * 1.2, hash(c.j, c.i) * 6.28]);

  // past the world's corners the coast goes on: a granite headland out to the fog in front of the plane's straight edge, high by the rampart, lower further out; its top heath and lichen
  const cape = [], capeColours = [], quad = (q, colour) => { const col = new THREE.Color(colour); for (const m of [0, 1, 2, 0, 2, 3]) { cape.push(...q[m]); capeColours.push(col.r, col.g, col.b); } };
  const front = (X, s) => Math.max(HALF + 1.5, HALF + 4 + (noise(X, s + 160, 14) - 0.5) * 10 + 3 * Math.sin(X / 9 + s)), rise = (X, s) => Math.min(14.5, 4 + 10 * Math.exp(-(X - HALF) / 110) + noise(X, s + 161, 20) * 5), BACK = HALF - 34; // its top under the rampart's 15 m by the corner
  if (z1 >= HALF) for (const s of [-1, 1]) for (let X = HALF, k = 0; X < 395; X += 4, k++) {
    const [za, zb, ha, hb, xa, xb] = [front(X, s), front(X + 4, s), rise(X, s), rise(X + 4, s), s * X, s * (X + 4)];
    const ya = Array.from({ length: Math.ceil((ha - OPEN + 1.5) / 2.2) + 1 }, (_, r) => Math.min(ha, OPEN - 1.5 + r * 2.2)), yb = (r) => Math.min(hb, OPEN - 1.5 + r * 2.2);
    for (let r = 0; r + 1 < ya.length; r++) quad([[xa, ya[r], za], [xb, yb(r), zb], [xb, yb(r + 1), zb], [xa, ya[r + 1], za]], r === 0 ? WET : r === ya.length - 2 ? LICHEN[Math.floor(hash(X, r + 163) * 2)] : GRANITE[Math.floor(hash(X + r, s + 164) * 3)]); // its face to the sea, in rows of blocks
    const F = [0, 0.12, 0.35, 0.6, 1], pt = (X, f) => { const z = front(X, s), y = rise(X, s) + (f > 0 && f < 1 ? noise(X, s + 162 + f * 9, 8) * 3 : 0); return [s * X, y, z + (BACK - z) * f]; }; // its top in patches: heath, lichen grey where it is bare
    for (let r = 0; r + 1 < F.length; r++) quad([pt(X, F[r]), pt(X + 4, F[r]), pt(X + 4, F[r + 1]), pt(X, F[r + 1])], hash(X + r * 7, s + 165) < 0.22 ? LICHEN[r % 2] : ["#7E8C46", "#86964A", "#76863F"][Math.floor(hash(X, s + r + 166) * 3)]);
    quad([[xa, ha, BACK], [xb, hb, BACK], [xb, 0, BACK], [xa, 0, BACK]], GRANITE[1]);
    if (X === HALF) { quad([[xa, OPEN - 1.5, za], [xa, ha, za], [xa, ha, BACK], [xa, OPEN - 1.5, BACK]], GRANITE[0]); } // its end by the world's corner
    if (hash(X, s + 167) < 0.5) hang.push(["boulders", xa + s * 2, OPEN - 0.5, za + 1.5 + hash(X, s + 168) * 2, 1 + hash(X, s + 169) * 1.2, hash(X, s + 170) * 6.28]);
    if (hash(X, s + 171) < 0.2) hang.push(["granite", xa, ha - 3.5, za - 1, 1 + hash(X, s + 172) * 0.6, hash(X, s + 173) * 6.28]);
    if (k % 6 === (s > 0 ? 1 : 4)) shore.push([xa, za + 0.8, 0, 1, ha]);
  }
  if (cape.length) mesh(cape, kit.paint(0xffffff, { vertexColors: true, side: THREE.DoubleSide }), ["color", new THREE.Float32BufferAttribute(capeColours, 3)]).userData.rock = true; // smoothWorld rounds it and blends its colours
  // off the coast: granite islets out to the horizon, heaps of blocks awash between them; a few in the sea's cells too, clear of the cliff
  if (z1 >= HALF) for (let k = 0; k < 44; k++) { const far = hash(k, 134), big = k < 14; hang.push([big ? "granitestack" : "boulders", (hash(k, 133) - 0.5) * 380, OPEN - 0.6, HALF + 8 + far * far * 170, big ? 0.6 + hash(k, 135) * 0.9 : 1.4 + hash(k, 135) * 2.2, hash(k, 136) * 6.28]); }
  for (const c of box) if (ocean(c) && hash(c.i + 150, c.j) < 0.025 && kit.DIRS.every(([a, b]) => [1, 2].every((r) => !at(c.i + a * r, c.j + b * r) || ocean(at(c.i + a * r, c.j + b * r))))) hang.push(["granitestack", c.x, OPEN - 0.6, c.z, 0.5 + hash(c.i, c.j + 151) * 0.4, hash(c.j, c.i + 151) * 6.28]);
  if (breakers.length) kit.spray(scene, breakers, OPEN);
  // walls of water breaking on the cliffs: spots along the coast at least 90 m apart
  const surf = shore.filter((p, k) => hash(k, 174) < 0.5).reduce((kept, p) => (kept.every((q) => Math.hypot(p[0] - q[0], p[1] - q[1]) > 90) ? [...kept, p] : kept), []);
  const waves = surf.length ? kit.surf(scene, surf, OPEN) : null;
  // the torrent springs out of a granite tor at its head
  const head = box.filter((c) => c.type === "torrent").sort((p, q) => q.z - p.z)[0];
  if (head) hang.push(["granite", head.x, top(head) - 2, head.z + 2.5, 0.8, 0.4]);
  // the coastal path's rope fence along the cliff's edge, on posts; one run per height of ground
  const runs = new Map(), edgeAt = (x) => { const z = shoreZ(x) - FENCE, c = cellAt(x, z); return inside(c) && ["ground", "path", "stairs"].includes(c.type) && kit.DIRS.every(([a, b]) => !ocean(at(c.i + a, c.j + b)) || shoreZ(x) - z > 2.4) ? [x, z, floor(x, z)] : null; };
  for (let x = x0; x < x1 - 2.4; x += 2.4) { const p = edgeAt(x), q = edgeAt(x + 2.4); if (p && q && Math.abs(p[2] - q[2]) < 0.05) (runs.get(p[2]) ?? runs.set(p[2], []).get(p[2])).push([[p[0], p[1]], [q[0], q[1]]]); }
  for (const [y, segments] of runs) kit.fence(scene, hang, segments, y);
  // the props: on the meadows, tufts, flowers, shrubs, a birch or a fir now and then, pink boulders; in the woods, round firs and birches close together; pebbles on the road
  const soil = (x, z) => { const c = cellAt(x, z), d = shoreZ(x) - z; return !inside(c) || wet(c) || low(c) || ocean(c) || ["bridge", "ridge", "rampart", "passage"].includes(c.type) ? null : road(c) || (d > PATH[0] - 0.4 && d < PATH[1] + 0.4) ? "path" : d < 16 ? "heath" : woody(c) ? "wood" : "grass"; };
  kit.scatter(parts.props, soil, {
    grass: { dry: 0.05, flowers: 0.012, shrub: [0.004, 1], pine: [0.0025, 1.2], birch: [0.0015, 1.2], pinkrock: [0.002, 1.3], clod: [0.004, 0.8] },
    wood: { pine: [0.06, 1.3], birch: [0.025, 1.2], shrub: [0.02, 1], dry: 0.03, clod: [0.01, 0.8] },
    path: { pebble: 0.01, dry: 0.004 },
    heath: { dry: 0.05, bracken: [0.03, 0.6], rush: [0.012, 0.8], flowers: 0.004, shrub: [0.004, 1], ivyrock: [0.0012, 2.4], pinkrock: [0.002, 1.3] }, // the coast's heath, from the photos: rusty bracken, rushes, gorse, a rock drowned in ivy
  }, x0, z0, x1, z1);
  const out = (name, x, z) => parts.keep.some((b) => x > b.x0 && x < b.x1 && z > b.z0 && z < b.z1) || Math.hypot(x - GIANT.x, z - GIANT.z) < (["dry", "flowers", "clod", "pebble"].includes(name) ? 3.5 : GIANT.r * 0.8);
  parts.props = parts.props.filter(([name, x, , z]) => inside(cellAt(x, z)) && (["cottage", "well", "patch", "menhir", "menhirdown"].includes(name) || !out(name, x, z))); // nothing grows in a house, the well, the patch, at a stair's foot; only tufts under the giant's crown
  const climb = kit.climbs(parts, box, (c) => c.type === "ground" || woody(c), top, { earth: "#7A5A3E", wood: "#5A3E2A" }); // the side stairs, clear of what grows
  const clear = (x, z) => climb.clear(x, z) && !ITEMS.some(([a, b]) => Math.hypot(x - a, z - b) < 1.6); // a bonus's spot left bare, the islet's first
  parts.props = parts.props.filter(([, x, , z]) => clear(x, z) && !cut(x, z));
  for (const p of parts.props) p[2] = floor(p[1], p[3]);
  parts.props.push(...hang.filter(([name, x, , z]) => clear(x, z) && (name !== "clod" || !cut(x, z))), ...climb.props);
  for (const m of waters) m.castShadow = m.receiveShadow = false;
  return { parts, floor, bridges, waves, waters, flood: waters[Object.keys(water).indexOf("torrent")]?.material, // flood: the torrent's own water, for its flood (vignette.js)
    shore: (x, z) => (feet.length ? hump(x, z) : -1) }; // shore: the beach's height over the sea, under 0 in the water
};
