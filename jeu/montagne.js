// The mountain at the final level of detail, joined in monde.html (vignette.js with the body's data-zone).
// carte.js's cells, each at its level (3 m): yellow grass plateaus strewn with pale shards and olive moss, cliffs of ochre columns between the levels, glowing crystals set in them;
// the teal torrent sunk between its banks, a wooden bridge over it, its fall into the gorge, a beach far down in the gorge where it lands, the sea round it; the road's stairs; bulb trees in blossom, grey cube boulders, a cracked rune circle;
// the sniper tower of stacked blocks with its winding stair, and the peaks: columns of rock capped with grass, the tallest seen from the town.
import * as THREE from "three";
import { STOREY, WADE, WADING, at, cellAt, cells, hash, noise, shade, spill } from "./carte.js";
import * as kit from "./kit.js";

const LIP = kit.tones(kit.GROUND.grass, "#B4A044", "#94843A", "#76682E"), CLIFF = ["#9A6430", "#A86E34", "#B47A3A", "#C48A42", "#CE9A4E", "#D8AA5C"], DEEP = new THREE.Color("#5A4A5E"), STAIR = "#B8A888", PLANK = "#8A5A34";
const QUAD = [[-1, -1], [-1, 1], [1, 1], [-1, -1], [1, 1], [1, -1]];
const WATER = new Set(["torrent", "falls", "shallow"]), SINK = 0.9; // the torrent under its banks
const TOWER = { x: -146, z: 56, h: 15 }, TOWERSTONE = ["#8A8680", "#9A968E", "#7E7A74", "#A29E96"]; // the sniper tower: a 4 m core of stacked blocks, a stair 2 m wide winding twice round it in a groove of its walls, its top paved
const PEAKS = [[-143, -14, 45, 7.5], [-154, -24, 20, 3.2], [-156, -46, 26, 3.6], [-131, -40, 12, 2.6], [-132, -64, 22, 4.5], [-90, -60, 16, 3.8], [-110, 77, 18, 4]]; // x, z, height, radius: the landmark seen from the town, the rock pillars around it and on the other outcrops, so it reads as nature
const DROP = 24, SEA = 14, OUT = 3, SAND = new THREE.Color("#F8E0A0"), WETSAND = new THREE.Color("#BFA06E"); // the gorge: its walls DROP down under its rim, the sea SEA under the lowest rim; the fall lands OUT from its cliff, room behind it

export const waterTexture = kit.canvasTexture(256, 256, (g, w) => { // the torrents, brooks and ponds of the mountain and the countryside: dark green teal, soft swells, little foam (user's reference, 2026-11-30)
  g.fillStyle = "#2A5E62";
  g.fillRect(0, 0, w, w);
  for (let k = 0; k < 14; k++) { g.fillStyle = k % 2 ? "#306664" : "#265258"; g.beginPath(); g.ellipse(hash(k, 1) * w, hash(k, 2) * w, 30 + hash(k, 3) * 50, 4 + hash(k, 4) * 6, 0, 0, 7); g.fill(); }
  for (let k = 0; k < 5; k++) { g.fillStyle = "#D8EAE4"; g.beginPath(); g.ellipse(hash(k, 5) * w, hash(k, 6) * w, 2 + hash(k, 7) * 4, 1 + hash(k, 8) * 1.5, 0, 0, 7); g.fill(); }
});
export const fallTexture = kit.canvasTexture(128, 256, (g, w, h) => { // the fall: white and pale teal streaks running down
  g.fillStyle = "#BFE6E2";
  g.fillRect(0, 0, w, 256);
  for (let k = 0; k < 50; k++) { g.fillStyle = k % 3 ? "#F4FBFA" : "#7CC8C2"; g.fillRect(hash(k, 9) * w, hash(k, 10) * 256 - 60, 2 + hash(k, 11) * 6, 60 + hash(k, 12) * 160); }
});
export const seaTexture = kit.canvasTexture(512, 512, (g, w) => { // the sea down the gorge: deep blue, paler swells, a few flecks of foam
  g.fillStyle = "#245E92";
  g.fillRect(0, 0, w, w);
  for (let k = 0; k < 120; k++) { g.fillStyle = k % 2 ? "#3478A8" : "#1E5084"; g.beginPath(); g.ellipse(hash(k, 13) * w, hash(k, 14) * w, 20 + hash(k, 15) * 60, 3 + hash(k, 16) * 5, 0, 0, 7); g.fill(); }
  for (let k = 0; k < 60; k++) { g.fillStyle = "#E4F2F4"; g.beginPath(); g.ellipse(hash(k, 17) * w, hash(k, 18) * w, 2 + hash(k, 19) * 7, 1 + hash(k, 20) * 1.5, 0, 0, 7); g.fill(); }
});

export const montagne = (scene, x0, z0, x1, z1) => {
  const inside = (c) => c && c.zone === "montagne" && c.x > x0 && c.x < x1 && c.z > z0 && c.z < z1, box = cells.filter(inside);
  const parts = { props: [], stones: [], blocks: [], solids: [], keep: [] };
  const wet = (c) => WATER.has(c?.type), low = (c) => c?.type === "void", road = (c) => c?.type === "path" || c?.type === "stairs" || c?.type === "passage", stony = (c) => c?.type === "rockm" || c?.type === "rock";
  const rows = []; // the road's stairs, as the desert's: a row of stair cells per flight, down to the centre's street where the road leaves it; a stair cell lies at its flight's foot
  for (const c of box.filter((c) => c.type === "stairs").sort((a, b) => a.j - b.j || a.i - b.i)) { const row = rows.at(-1), p = row?.at(-1); if (p?.j === c.j && p.i === c.i - 1) row.push(c); else rows.push([c]); } // shortcut: flights along x only, the west axis road; the north and south ones run along z
  const flights = rows.map((row) => {
    const run = [at(row[0].i - 1, row[0].j), ...row, at(row.at(-1).i + 1, row.at(-1).j)].filter((n) => row.includes(n) || n?.zone === "centre");
    const lo = Math.min(...run.map((c) => c.level)), hi = Math.max(...run.map((c) => c.level)), up = run.find((c) => c.level === hi).x > run.find((c) => c.level === lo).x ? 1 : -1;
    return { row, lo, hi, up };
  }), flightFoot = new Map(flights.flatMap((f) => f.row.map((c) => [c, f.lo])));
  const top = (c) => (!inside(c) ? 0 : wet(c) ? c.level * STOREY - SINK - (WADE.has(c.type) ? WADING : 0) : low(c) ? c.level * STOREY - DROP : (c.type === "stairs" ? flightFoot.get(c) : c.level) * STOREY);
  const spans = [], deckY = new Map(); // the bridges, a deck per span at its lowest bank
  for (const c of box) if (c.type === "bridge" && !deckY.has(c)) { const run = new Set([c]); for (const b of run) for (const [a, e] of kit.DIRS) { const n = at(b.i + a, b.j + e); if (inside(n) && n.type === "bridge") run.add(n); } const y = Math.min(...[...run].map((n) => n.level)) * STOREY; run.forEach((n) => deckY.set(n, y)); spans.push([...run]); }
  const floor = (x, z) => { const c = cellAt(x, z); return deckY.get(c) ?? (low(c) && inside(c) && feet.length ? seaY + hump(x, z) : top(c)); }; // down the gorge, the beach's sand, or the sea under it
  const { shift, cut, roll, lips } = kit.rims(inside, top, floor); // the rims rounded, a lip of grass rolled over them (user's reference, 2026-11-30)
  const rect = (out, xa, za, xb, zb, y, uvs) => { for (const [x, z] of [[xa, za], [xa, zb], [xb, zb], [xa, za], [xb, zb], [xb, za]]) { out.push(x, y, z); uvs?.push(x / 6, z / 6); } };

  // the ground: a quad per cell at its level, drawn by the kit's shader; the kinds' edges made wavy
  const kind = (x, z) => { const c = cellAt(x + (noise(x, z, 3) - 0.5) * 2.4, z + (noise(z + 40, x, 3) - 0.5) * 2.4); return road(c) || stony(c) ? "path" : spill(x, z) ?? "grass"; };
  const ground = [], cliff = [], colours = [], hang = [], water = {}, uv = {};
  const flowOf = (c) => (c.type === "falls" || c.type === "bridge" ? "torrent" : c.type);
  for (const c of box) if (!wet(c) && !low(c) && c.type !== "bridge") for (const [dx, dz] of QUAD) ground.push(...shift(c.x + dx, top(c), c.z + dz, top(c)));
  // the cliffs: a wall wherever a cell stands over its neighbour, in kit.crag ochre rock (ledges, buttresses, cracks), lighter up top; down the gorge in rows of 3 m, darker deeper; yellow crystals set in the high walls
  for (const c of box) kit.DIRS.forEach(([a, b], k) => {
    const n = at(c.i + a, c.j + b), y1 = top(c), y0 = top(n);
    if (y1 - y0 < 0.05 || (low(c) && low(n)) || (wet(c) && wet(n)) || c.type === "bridge") return;
    const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a], s = c.i * 4 + k + c.j * 7919, t = 0.3 + hash(s, 1) * 0.4, gap = low(n);
    const turf = c.type === "ground" && n?.type !== "stairs", L = turf ? Math.min(0.55, (y1 - y0) * 0.45) : 0, ys = kit.cliffRows(y0, y1, L), last = ys.length - 1;
    ys[last] -= L * 0.8; // the rock tucked under the lip
    const tame = n?.type === "stairs" ? 0 : 1, st = (e) => { const m = at(c.i + px * e, c.j + pz * e), mn = m && at(m.i + a, m.j + b); return !!mn && Math.abs(top(m) - y1) < 0.05 && Math.abs(top(mn) - top(n)) < 0.05; }, ends = [st(-1), st(1)];
    const v = (u, r) => { // kit.crag's rock, none at a corner where the wall turns, nor into the steps; the corners rounded
      const w = u * 2 - 1, X = ex + px * w, Z = ez + pz * w, o = (u === 0 && !ends[0]) || (u === 1 && !ends[1]) ? 0 : kit.cragged(X, ys[r], Z, a, b, y1, kit.ROCK.montagne) * tame, p = shift(X, ys[r], Z, y1);
      return [p[0] + a * o, p[1], p[2] + b * o];
    };
    for (let r = 0; r + 1 < ys.length; r++) for (const [u0, u1] of kit.CSPANS) {
      const q = [v(u0, r), v(u1, r), v(u1, r + 1), v(u0, r + 1)], col = new THREE.Color(CLIFF[Math.floor(hash(s + r, u0 * 2 + 5) * 3) + (r === ys.length - 2 ? 3 : 0)]);
      if (gap) col.lerp(DEEP, Math.min(1, (y1 - ys[r + 1]) / 14));
      kit.cragTone(col, q, a, b, kit.ROCK.montagne);
      for (const m of [0, 2, 1, 0, 3, 2]) { cliff.push(...q[m]); colours.push(col.r, col.g, col.b); }
    }
    const rim = (u) => { const q = v(u, last); q[1] = y1; return q; };
    if (!wet(c)) for (const [u0, u1] of kit.CSPANS) kit.upward(ground, [ex, y1, ez], rim(u0), rim(u1)); // the rock's top, ground over it
    if (L) roll(rim, ex, ez, a, b, px, pz, y1, L, LIP);
    const lo = Math.min(ex - px - a, ex + px), hi = Math.max(ex - px - a, ex + px), lz = Math.min(ez - pz - b, ez + pz), hz = Math.max(ez - pz - b, ez + pz); // a metre in under this cell, at the lower side's height: no slot at a rounded corner's foot
    if (inside(n) && wet(n)) rect((water[flowOf(n)] ??= []), lo, lz, hi, hz, n.level * STOREY - SINK, (uv[flowOf(n)] ??= []));
    else if (inside(n) && !low(n) && n.type !== "bridge" && n.type !== "stairs") rect(ground, lo, lz, hi, hz, y0);
    if (y1 - y0 > 2 && !road(n) && hash(s, 9) < 0.14) hang.push(["crystal", ex + a * 0.25 + px * (hash(s, 10) - 0.5) * 1.2, y1 - 1 - hash(s, 11) * Math.min(4, y1 - y0 - 1.5), ez + b * 0.25 + pz * (hash(s, 10) - 0.5) * 1.2, 0.8 + hash(s, 12) * 0.6, Math.atan2(-a, -b)]); // its outside, -z, out of the wall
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
  const fall = [], fallUV = [], feet = [], seaY = Math.min(...box.filter(low).map((c) => c.level)) * STOREY - SEA;
  const FLOW = { torrent: [-0.5, 0], shallow: [-0.15, 0] }; // uv a second, 6 m to one: the torrent east to its fall at 3 m/s, the brook east down its levels
  for (const c of box) if (wet(c) || c.type === "bridge") for (const [dx, dz] of QUAD) { (water[flowOf(c)] ??= []).push(c.x + dx, c.level * STOREY - SINK, c.z + dz); (uv[flowOf(c)] ??= []).push((c.x + dx) / 6, (c.z + dz) / 6); }
  for (const c of box) if (wet(c)) kit.DIRS.forEach(([a, b], k) => {
    const n = at(c.i + a, c.j + b), y1 = c.level * STOREY - SINK, ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a];
    if (low(n)) {
      const q = [[ex - px + a * OUT, seaY - 2, ez - pz + b * OUT], [ex + px + a * OUT, seaY - 2, ez + pz + b * OUT], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]]; // leaning out as it falls
      for (const m of [0, 2, 1, 0, 3, 2]) { fall.push(q[m][0] + a * 0.15, q[m][1], q[m][2] + b * 0.15); fallUV.push((q[m][0] + q[m][2]) / 4, q[m][1] / 12); }
      for (let f = 0; f < 3; f++) hang.push(["foam", ex + px * (f - 1) * 0.7, y1 - 0.1, ez + pz * (f - 1) * 0.7, 0.8 + hash(c.i + f, k) * 0.5, f], ["foam", ex + a * (OUT + 0.6) + px * (f - 1) * 0.8, seaY, ez + b * (OUT + 0.6) + pz * (f - 1) * 0.8, 1.2 + hash(c.j + f, k) * 0.6, f]);
      feet.push([ex + a * (OUT - 0.8), ez + b * (OUT - 0.8), a, b]);
    } else if (wet(n) && n.level < c.level) { const y0 = n.level * STOREY - SINK, q = [[ex - px, y0, ez - pz], [ex + px, y0, ez + pz], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]]; for (const m of [0, 2, 1, 0, 3, 2]) { fall.push(...q[m]); fallUV.push((q[m][0] + q[m][2]) / 4, q[m][1] / 12); } }
  });
  for (const k in water) mesh(water[k], kit.paint(0xffffff, { map: kit.flowing(waterTexture, ...FLOW[k]), roughness: 0.35, flatShading: false }), ["uv", new THREE.Float32BufferAttribute(uv[k], 2)]).castShadow = false;
  if (fall.length) mesh(fall, kit.paint(0xffffff, { map: kit.flowing(fallTexture, 0, 0.7), emissive: 0x335a58, roughness: 0.3, side: THREE.DoubleSide }), ["uv", new THREE.Float32BufferAttribute(fallUV, 2)]).castShadow = false;
  if (feet.length) kit.spray(scene, feet, seaY);
  const sea = [], seaUV = []; // the sea, deep in the gorge: falling in is the end
  for (const c of box) if (low(c)) for (const [dx, dz] of QUAD) { sea.push(c.x + dx * 1.02, seaY, c.z + dz * 1.02); seaUV.push((c.x + dx) / 24, (c.z + dz) / 24); }
  if (sea.length) mesh(sea, kit.paint(0xffffff, { map: kit.flowing(seaTexture, 0.004, 0.006), roughness: 0.25, flatShading: false }), ["uv", new THREE.Float32BufferAttribute(seaUV, 2)]).castShadow = false;
  // the beach the fall lands on: a low hump of sand out from the cliff's foot, wavy at its edge, wet where the sea laps it; a pool of foam where the water hits
  const hump = (x, z) => Math.max(-1, ...feet.map(([fx, fz, a, b]) => 1.3 * (1 - Math.hypot(x - fx - a * 3, z - fz - b * 3) / (6.5 + noise(x, z, 2.5) * 3)))) - 1.8 * Math.max(0, ...feet.map(([fx, fz, a, b]) => 1 - Math.hypot(x - fx - a * 0.8, z - fz - b * 0.8) / 2.4));
  const sand = [], sandColours = [], S = 4, col = new THREE.Color();
  for (const c of box) if (low(c) && feet.length) for (let i = 0; i < S; i++) for (let j = 0; j < S; j++) {
    const q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].map(([u, w]) => { const x = c.x - 1 + (u * 2) / S, z = c.z - 1 + (w * 2) / S; return [x, seaY + hump(x, z), z]; });
    if (q.every((p) => p[1] < seaY - 0.2)) continue;
    for (const m of [0, 2, 1, 0, 3, 2]) { sand.push(...q[m]); col.copy(WETSAND).lerp(SAND, Math.max(0, Math.min(1, (q[m][1] - seaY) / 0.5))); sandColours.push(col.r, col.g, col.b); }
  }
  if (sand.length) mesh(sand, kit.paint(0xffffff, { vertexColors: true, emissive: 0x5a4626 }), ["color", new THREE.Float32BufferAttribute(sandColours, 3)]);

  // the secrets of the gorge: a ledge of rock steps hewn down its walls, from the south rim round to the beach; behind the fall, a grotto, crystals glowing in it
  const LEDGE = "#7A5E46", edge = (c) => [-1, 0, 1].some((a) => [-1, 0, 1].some((b) => !low(at(c.i + a, c.j + b))));
  let step = cellAt(-76, 48), d = [1, 0]; const ledge = []; // shortcut: its start picked by hand on the gorge's south rim, the wall kept on the right; move it if the gorge moves
  while (feet.length && inside(step) && low(step) && edge(step) && hump(step.x, step.z) < 0.3) {
    ledge.push(step);
    const t = [[-d[1], d[0]], d, [d[1], -d[0]]].find(([a, b]) => { const n = at(step.i + a, step.j + b); return inside(n) && low(n) && edge(n) && !ledge.includes(n); });
    if (!t) break;
    d = t; step = at(step.i + t[0], step.j + t[1]);
  }
  const rimY = top(cellAt(-76, 50)), rise = (rimY - seaY - Math.max(0.3, hump(step.x, step.z))) / (ledge.length + 1);
  ledge.forEach((c, k) => { const y = rimY - rise * (k + 1); parts.blocks.push([kit.place(c.x, (y + seaY - 2) / 2, c.z, 2, y - seaY + 2, 2), shade(LEDGE, (hash(c.i, c.j + 9) - 0.5) * 0.12)]); parts.solids.push({ x0: c.x - 1.01, z0: c.z - 1.01, x1: c.x + 1.01, z1: c.z + 1.01, y }); }); // overlapping: no seam between two steps
  const falls = box.filter((c) => c.type === "falls" && low(at(c.i + 1, c.j))); // the fall pours east into the gorge
  if (falls.length) {
    const wx = falls[0].x + 1, zs = falls.map((c) => c.z), za = Math.min(...zs) - 3, zb = Math.max(...zs) + 3, gy = seaY + 0.9;
    parts.blocks.push([kit.place(wx + 1.2, (gy + seaY - 2) / 2, (za + zb) / 2, 2.4, gy - seaY + 2, zb - za), shade(LEDGE, 0)], [kit.place(wx + 1.1, gy + 3.6, (za + zb) / 2, 2.2, 1, zb - za + 1), shade(LEDGE, -0.08)]); // its floor, its roof under the fall
    for (const z of [za + 0.5, zb - 0.5]) { parts.blocks.push([kit.place(wx + 2, gy + 1.55, z, 0.8, 3.1, 0.8), shade(LEDGE, -0.04)]); parts.solids.push({ x0: wx + 1.6, z0: z - 0.4, x1: wx + 2.4, z1: z + 0.4, y: gy + 3.1 }); } // a pillar at each mouth's outer corner, the way in along the wall
    parts.solids.push({ x0: wx, z0: za, x1: wx + 2.4, z1: zb, y: gy }, { x0: wx, z0: za, x1: wx + 2.2, z1: zb, y: gy + 4.1, y0: gy + 3.1 });
    for (let k = 0; k < 4; k++) hang.push(["crystal", wx + 0.2, gy + 0.6 + hash(k, 77) * 1.6, za + 2 + k * ((zb - za - 4) / 3), 1.1 + hash(k, 78) * 0.5, -Math.PI / 2]); // set in the back wall, out of it east
  }

  // the bridge over the torrent: a deck of planks at its banks' level, rope rails on posts along the water
  for (const sp of spans) for (const c of sp) {
    const deck = deckY.get(c);
    kit.tread(parts.blocks, c.x, deck - 0.4, deck, c.z, 2, 2, sp.every((e) => e.i === c.i), PLANK, c.i * 53 + c.j, 5 + Math.floor(hash(c.i, c.j + 7) * 3)); // boards across the way, laid by hand
    parts.solids.push({ x0: c.x - 1, z0: c.z - 1, x1: c.x + 1, z1: c.z + 1, y: deck });
    kit.DIRS.forEach(([a, b], k) => {
      if (!wet(at(c.i + a, c.j + b))) return;
      const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a];
      kit.edging(parts.stones, [ex - px, ez - pz], [ex + px, ez + pz], { y: deck, h: 0.9, w: 0.14, out: [-a * 0.1, -b * 0.1], colour: kit.WOOD, seed: c.i * 31 + k });
    });
  }

  // the road's stairs: a flight of pale stone steps per row of stair cells
  for (const { row, lo, hi, up } of flights) {
    const xa = Math.min(...row.map((c) => c.x)) - 1, len = row.length * 2, n = (hi - lo) * 8, d = len / n, z = row[0].z;
    parts.keep.push(up > 0 ? { x0: xa - 3, z0: z - 1, x1: xa, z1: z + 1 } : { x0: xa + len, z0: z - 1, x1: xa + len + 3, z1: z + 1 }); // its foot clear
    for (let k = 0; k < n; k++) {
      const x = up > 0 ? xa + (k + 0.5) * d : xa + len - (k + 0.5) * d, y = lo * STOREY + ((k + 1) * (hi - lo) * STOREY) / n;
      kit.tread(parts.blocks, x, lo * STOREY, y, z, d + 0.02, 2, true, STAIR, k * 131 + row[0].j);
      parts.solids.push({ x0: up > 0 ? x - d / 2 : xa, z0: z - 1.01, x1: up > 0 ? xa + len : x + d / 2, z1: z + 1.01, y });
    }
  }

  // the sniper tower: the stair's steps a 2 m block each round the core, the first turn on piles of blocks, the second on the mass over it; blocks of all sizes, not quite in line
  const block = (x, y0, y1, z, sx, sz, seed) => { for (let y = y0, k = 0; y < y1 - 0.05; k++) { const t = Math.min(y1 - y, 0.7 + hash(seed, k) * 0.6), last = y + t > y1 - 0.4 ? y1 : y + t; parts.stones.push([kit.place(x + (hash(seed, k + 50) - 0.5) * 0.25, (y + last) / 2, z + (hash(seed, k + 60) - 0.5) * 0.25, sx * (0.9 + hash(seed, k + 70) * 0.15), last - y + 0.06, sz * (0.9 + hash(seed, k + 80) * 0.15), (hash(seed, k + 90) - 0.5) * 0.2), TOWERSTONE[Math.floor(hash(seed, k + 99) * 4)]]); y = last; } };
  if (inside(cellAt(TOWER.x, TOWER.z))) {
    const { x, z, h } = TOWER, y0 = floor(x, z), top = y0 + h, RING = [[3, 0], [3, 1], [3, 2], [3, 3], [2, 3], [1, 3], [0, 3], [0, 2], [0, 1], [0, 0], [1, 0], [2, 0]]; // the stair's foot to the north-east, its arrival north of the core
    parts.blocks.push([kit.place(x, (y0 + top) / 2, z, 3.8, h, 3.8), TOWERSTONE[2]]); // the core's heart, behind its facing
    kit.DIRS.forEach(([a, b], k) => { // the core's facing: courses of blocks of all lengths, each jutting its own way
      const [px, pz] = [-b, a];
      for (let y = y0, r = 0; y < top - 0.05; r++) {
        const t = Math.min(top - y, 0.6 + hash(r, k + 7) * 0.7);
        for (let u = -2 + hash(r, k) * 0.6 - 0.6, q = 0; u < 2; q++) { const l = Math.min(2 - u, 0.8 + hash(r * 9 + q, k) * 1.1), o = 1.95 + hash(r + q, k + 20) * 0.2; if (l > 0.2) parts.stones.push([kit.place(x + a * o + px * (u + l / 2), y + t / 2, z + b * o + pz * (u + l / 2), a ? 0.5 : l, t + 0.05, a ? l : 0.5, (hash(r, q + k) - 0.5) * 0.12), TOWERSTONE[Math.floor(hash(q, r + k) * 4)]]); u += l; }
        y += t;
      }
    });
    RING.forEach(([u, v], c) => { for (const turn of [0, 1]) { // each cell of the ring twice, 7.5 m apart
      const i = turn * 12 + c, y = y0 + ((i + 1) * h) / 24, bx = x - 3 + 2 * u, bz = z - 3 + 2 * v, under = turn ? y - h / 2 + 2.4 : y0; // the second turn on a mass that leaves 2.4 m over the first: the stair a groove winding up the walls
      block(bx, under, y, bz, 2, 2, i + 400);
      parts.solids.push({ x0: bx - 1.01, z0: bz - 1.01, x1: bx + 1.01, z1: bz + 1.01, y, ...(turn && { y0: under }) }); // overlapping: no gap to fall in between two steps
    } });
    for (const [px, pz, w, d] of [[-2, -2, 4, 4]]) parts.blocks.push([kit.place(x + px + w / 2, top - 0.1, z + pz + d / 2, w + 0.1, 0.2, d + 0.1), "#A8A49C"]); // the top's paving
    parts.solids.push({ x0: x - 2, z0: z - 2, x1: x + 2, z1: z + 2, y: top });
    for (const [ax, az, bx, bz] of [[-2, -2, 0, -2], [2, -2, 2, 2], [2, 2, -2, 2], [-2, 2, -2, -2]]) { // the parapet, open where the stair comes up
      kit.edging(parts.stones, [x + ax, z + az], [x + bx, z + bz], { y: top, h: 0.8, w: 0.5, out: [Math.sign(ax + bx) * -0.25, Math.sign(az + bz) * -0.25], colour: "#9A968E", seed: ax * 7 + az });
      parts.solids.push({ x0: x + Math.min(ax, bx) - 0.25, z0: z + Math.min(az, bz) - 0.25, x1: x + Math.max(ax, bx) + 0.25, z1: z + Math.max(az, bz) + 0.25, y: top + 0.8 }); // low enough to shoot over
    }
  }

  // the peaks: columns of ochre rock in strata, leaning a little, their tops capped with grass, moss spilling over the edge, a bulb tree or two; the tallest the mountain's landmark
  const rock = [0, 1].map(() => ({ peak: [], peakColours: [], caps: [], capColours: [] })), tops = []; // the landmark apart: the fog takes it as if it stood nearer
  for (const [n, [px, pz, h, r]] of PEAKS.entries()) {
    if (!inside(cellAt(px, pz))) continue;
    const { peak, peakColours, caps, capColours } = rock[n ? 0 : 1], base = floor(px, pz) - 1, rings = Math.ceil(h / 3), lean = hash(n, 1) * 6.28, M = 9, ring = [];
    for (let k = 0; k <= rings; k++) {
      const t = k / rings, cx = px + Math.cos(lean) * t * t * h * 0.08 + (noise(n * 7, k, 2) - 0.5) * r * 0.3, cz = pz + Math.sin(lean) * t * t * h * 0.08 + (noise(k, n * 7, 2) - 0.5) * r * 0.3;
      const rad = r * (1 - 0.3 * t + 0.25 * t ** 8) * (0.85 + hash(n, k + 9) * 0.3) * ([1.55, 1.15][k] ?? 1); // the foot flares into the ledge, or the smoothing rounds it to an egg standing on its tip
      ring.push(Array.from({ length: M }, (_, m) => { const a = ((m + (hash(n, m) - 0.5) * 0.5) / M) * 6.283, rr = rad * (0.8 + hash(n * 31 + m, k) * 0.35); return [cx + Math.cos(a) * rr, base + t * h + (k && k < rings ? (hash(m, k + n) - 0.5) * 0.8 : 0), cz + Math.sin(a) * rr]; }));
    }
    for (let k = 0; k < rings; k++) for (let m = 0; m < M; m++) {
      const q = [ring[k][m], ring[k][(m + 1) % M], ring[k + 1][(m + 1) % M], ring[k + 1][m]], col = new THREE.Color(CLIFF[Math.floor(hash(n * 13 + k, m % 3) * 3) + (k > rings - 3 ? 2 : k % 3 === 2 ? 1 : 0)]).lerp(DEEP, Math.max(0, 0.35 - k / rings));
      for (const v of [0, 2, 1, 0, 3, 2]) { peak.push(...q[v]); peakColours.push(col.r, col.g, col.b); }
      if (k > 1 && k < rings - 1 && hash(n * 5 + k, m + 3) < 0.07) { const [ax, ay, az] = q[0]; hang.push(["crystal", ax, ay, az, 0.9 + hash(k, m) * 0.6, Math.atan2(-(ax - px), -(az - pz))]); } // a yellow crystal set in the wall
    }
    const last = ring[rings], c = last.reduce((s, p) => [s[0] + p[0] / M, s[1] + p[1] / M, s[2] + p[2] / M], [0, 0, 0]), lip = last.map(([x, y, z]) => [c[0] + (x - c[0]) * 1.15, y - 1.2, c[2] + (z - c[2]) * 1.15]), grass = new THREE.Color("#C8B44A"), moss = new THREE.Color("#6E7E2C");
    for (let m = 0; m < M; m++) { // the cap: a fan of grass, a skirt of moss over the rim
      const a = last[m], b = last[(m + 1) % M], la = lip[m], lb = lip[(m + 1) % M], hub = [c[0], c[1] + 0.4, c[2]];
      for (const p of [hub, b, a]) { caps.push(...p); capColours.push(grass.r, grass.g, grass.b); }
      for (const p of [a, b, lb, a, lb, la]) { caps.push(...p); capColours.push(moss.r, moss.g, moss.b); }
    }
    tops.push([c[0], c[1], c[2], h, r]);
    parts.solids.push({ x0: px - r * 0.7, z0: pz - r * 0.7, x1: px + r * 0.7, z1: pz + r * 0.7, y: base + h });
  }
  rock.forEach(({ peak, peakColours, caps, capColours }, far) => {
    if (!peak.length) return;
    const fog = {}; // no thinFog on the landmark (user 02/12): from the room's flying camera its foot sank in the fog and the clear column floated
    mesh(peak, kit.paint(0xffffff, { vertexColors: true, ...fog }), ["color", new THREE.Float32BufferAttribute(peakColours, 3)]).userData.rock = true; // smoothWorld rounds it and blends its colours
    mesh(caps, kit.paint(0xffffff, { vertexColors: true, side: THREE.DoubleSide, ...fog }), ["color", new THREE.Float32BufferAttribute(capColours, 3)]).userData.rock = true; // smoothWorld rounds it and blends its colours
  });
  for (const [n, [cx, cy, cz, h, r]] of tops.entries()) for (let k = 0; k < (h > 30 ? 3 : 1 + (n % 2)); k++) hang.push(["bulbtree", cx + (hash(n, k + 30) - 0.5) * r * 0.9, cy + 0.2, cz + (hash(k + 30, n) - 0.5) * r * 0.9, 1 + hash(n, k) * 0.5, hash(k, n) * 6], ["moss", cx + (hash(n, k + 40) - 0.5) * r, cy + 0.2, cz + (hash(k + 40, n) - 0.5) * r, 1.4, k]);

  // the props: on the grass, dry tufts, moss, white pebbles, grey cube boulders, bulb trees, leaf crystals; pebbles on the path; a rune circle and a few trees laid by hand
  const soil = (x, z) => { const c = cellAt(x, z); return !inside(c) || wet(c) || low(c) || ["bridge", "ridge", "rampart", "passage"].includes(c.type) ? null : road(c) ? "path" : stony(c) ? "stone" : "grass"; };
  kit.scatter(parts.props, soil, {
    grass: { dry: 0.05, moss: 0.03, whites: 0.006, pebble: 0.006, boulder: [0.003, 1.4], bulbtree: [0.0025, 2.2], leafcrystal: [0.002, 1] },
    path: { pebble: 0.01, dry: 0.004 },
    stone: { boulder: [0.012, 1.2], pebble: 0.03, moss: 0.02, dry: 0.02, leafcrystal: [0.0015, 0.8] },
  }, x0, z0, x1, z1);
  const placed = [["rune", -104, 0, 12, 1, 0.3], ["bulbtree", -96, 0, 44, 1.1, 0.5], ["bulbtree", -80, 0, 8, 1, 2], ["bulbtree", -66, 0, 16, 0.9, 4], ["boulder", -98, 0, 22, 1.4, 0.4], ["boulder", -96.5, 0, 23.5, 0.9, 1.2], ["leafcrystal", -101, 0, 9, 1.2, 0]];
  parts.props = parts.props.filter(([, x, , z]) => !placed.some((p) => Math.hypot(x - p[1], z - p[3]) < (p[0] === "rune" ? 3 : 2))); // nothing grows in the circle
  parts.props.push(...placed);
  parts.props = parts.props.filter(([, x, , z]) => inside(cellAt(x, z)) && !cut(x, z) && Math.max(Math.abs(x - TOWER.x), Math.abs(z - TOWER.z)) > 5 && !PEAKS.some(([px, pz, , r]) => Math.hypot(x - px, z - pz) < r * 1.1)); // nothing grows in the tower nor in a peak
  const climb = kit.climbs(parts, box, (c) => ["ground", "rockm"].includes(c.type), top, { earth: "#7A6038", wood: "#5A3E2A" }); // the side stairs, clear of what grows
  parts.props = parts.props.filter(([, x, , z]) => climb.clear(x, z));
  for (const p of parts.props) p[2] = floor(p[1], p[3]);
  parts.props.push(...hang.filter(([, x, , z]) => climb.clear(x, z)), ...climb.props);
  return { parts, floor, shore: (x, z) => (feet.length ? hump(x, z) : -1) }; // shore: the beach's height over the sea, under 0 in the water
};
