// The desert at the final level of detail, joined in monde.html (vignette.js with the body's data-zone).
// carte.js's cells, each at its level (3 m): golden sand painted with salmon dune stripes, brown earth, cliffs of orange columns between the levels,
// the lava sunk in a gorge, a stone bridge over it, stairs on the road; adobe houses in ruins; palms living and dead, dead trees, violet stone trees, sandbags and obelisks;
// the landmark, a tower in ruins 34 m high, seen from the town.
import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { BOOSTERS, ITEMS, PADS, SPAWNS, HALF, STOREY, at, cellAt, cells, hash, noise, shade, spill } from "./carte.js";
import * as kit from "./kit.js";

const LIPS = { sand: kit.tones(kit.GROUND.sand, "#DCB878", "#C8A066", "#B08858"), dune: kit.tones(kit.GROUND.dune, "#E0C292", "#CCAA7C", "#B49066"), dirt: kit.tones(kit.GROUND.dirt, "#92604C", "#7E5242", "#6A4438") }; // the lips rolled over the cliffs, in the ground they top
const CLIFF = ["#A85A3A", "#B8603A", "#BC6A40", "#C8703C", "#D4824A", "#DC9456"], SANDSTONE = "#E0B888";
const LOW = new Set(["lava", "bridge"]); // the gorge's floor: the bridge's deck spans over it

const lavaTexture = kit.canvasTexture(256, 256, (g, w) => { // glowing orange, dark crust plates drifting on it, yellow where it is hottest
  g.fillStyle = "#F05A28";
  g.fillRect(0, 0, w, w);
  for (let k = 0; k < 90; k++) { g.fillStyle = k % 3 ? "#FF9A30" : "#FFD040"; g.beginPath(); g.arc(hash(k, 1) * w, hash(k, 2) * w, 3 + hash(k, 3) * 10, 0, 7); g.fill(); }
  for (let k = 0; k < 26; k++) {
    const cx = hash(k, 4) * w, cy = hash(k, 5) * w, r = 10 + hash(k, 6) * 22;
    g.fillStyle = k % 2 ? "#4A2420" : "#5E2E22";
    g.beginPath();
    for (let a = 0; a < 7; a++) { const t = (a / 7) * 6.283, s = r * (0.6 + hash(k, a + 7) * 0.5); g.lineTo(cx + Math.cos(t) * s, cy + Math.sin(t) * s); }
    g.fill();
  }
});

// the ruins' walls: two tiles 4 m wide and high on an atlas (a window's, a door's), cream stucco over adobe, a band painted with flowers, black holes torn by shells
const M = 64, Y = (h) => (4 - h) * M, STUCCO = "#EEDCBE", WHITE = "#F2ECE0", TEAL = "#3A8A88";
const arch = (g, x, y, w, h) => { g.beginPath(); g.moveTo(x, y + h); g.lineTo(x, y + w / 2); g.arc(x + w / 2, y + w / 2, w / 2, Math.PI, 0); g.lineTo(x + w, y + h); g.closePath(); };
const wallTexture = kit.canvasTexture(1024, 512, (g) => {
  g.scale(2, 2);
  g.fillStyle = STUCCO; g.fillRect(0, 0, 512, 256);
  for (let k = 0; k < 70; k++) { g.fillStyle = k % 2 ? "rgba(190,150,100,0.12)" : "rgba(255,250,235,0.2)"; g.beginPath(); g.arc(hash(k, 80) * 512, hash(k, 81) * 256, 6 + hash(k, 82) * 22, 0, 7); g.fill(); }
  for (let k = 0; k < 9; k++) { // plaster fallen off, the adobe under it
    const cx = hash(k, 83) * 512, cy = 40 + hash(k, 84) * 180, r = 8 + hash(k, 85) * 14;
    g.fillStyle = "#D2B088"; g.strokeStyle = "#B8946C"; g.beginPath();
    for (let a = 0; a < 7; a++) g.lineTo(cx + Math.cos(a * 0.9) * r * (0.6 + hash(k, a + 86) * 0.7), cy + Math.sin(a * 0.9) * r * (0.5 + hash(a, k + 86) * 0.5));
    g.closePath(); g.fill(); g.stroke();
  }
  g.fillStyle = "#D6BC96"; g.fillRect(0, Y(0.45), 512, 0.45 * M); // a plinth
  g.fillStyle = "#F8EEDC"; g.fillRect(0, Y(2.9), 512, 0.45 * M);
  g.fillStyle = "#B88A6A"; g.fillRect(0, Y(2.9), 512, 2); g.fillRect(0, Y(2.45) - 2, 512, 2);
  for (let x = 8, k = 0; x < 512; x += 16, k++) {
    const y = Y(2.675);
    g.fillStyle = "#6A8A3A"; g.fillRect(x + 5, y - 1, 6, 2);
    g.fillStyle = k % 2 ? "#3A6AA8" : "#C84A3A";
    for (let a = 0; a < 4; a++) { g.beginPath(); g.arc(x + Math.cos(a * 1.571) * 3, y + Math.sin(a * 1.571) * 3, 2.4, 0, 7); g.fill(); }
    g.fillStyle = "#F0C850"; g.beginPath(); g.arc(x, y, 1.5, 0, 7); g.fill();
  }
  g.fillStyle = "#C8A47C"; g.fillRect(0, 0, 512, 0.12 * M); // the top row: the adobe a broken top shows
  const wx = 2.1 * M, ww = 0.8 * M; // tile 0: an arched window in a wooden frame, a cross, dark inside
  g.fillStyle = "#8A6040"; arch(g, wx - 5, Y(2.3) - 5, ww + 10, 1.2 * M + 10); g.fill();
  g.fillStyle = "#2A2026"; arch(g, wx, Y(2.3), ww, 1.2 * M); g.fill();
  g.fillStyle = "#8A6040"; g.fillRect(wx + ww / 2 - 2, Y(2.3) + 6, 4, 1.2 * M - 6); g.fillRect(wx, Y(1.65), ww, 4);
  g.fillStyle = TEAL; g.fillRect(256 + 2 * M - 9, Y(2.45), M + 18, 2.45 * M); // tile 1: a doorway in a teal frame, the hole cut in the wall itself
  g.fillStyle = "#2A2026"; g.fillRect(256 + 2 * M, Y(2.2), M, 2.2 * M);
  g.fillStyle = WHITE; g.fillRect(256 + 2.4 * M, Y(2.45), 0.2 * M, 0.25 * M);
  for (const [x, h, r] of [[0.8, 1.8, 0.32], [3.3, 0.95, 0.24], [3.1, 3.35, 0.2], [4.9, 3.2, 0.3], [7.5, 1.5, 0.34], [5.2, 0.9, 0.18]]) {
    const cx = x * M, cy = Y(h);
    g.strokeStyle = "#8A6A50"; g.lineWidth = 1.2;
    for (let c = 0; c < 3; c++) { g.beginPath(); g.moveTo(cx, cy); let px = cx, py = cy; for (let k = 0; k < 4; k++) { const a = c * 2.1 + (hash(c + x, k) - 0.5) * 1.4; px += Math.cos(a) * 7; py += Math.sin(a) * 7; g.lineTo(px, py); } g.stroke(); } // cracks out of the hole
    g.fillStyle = "#1E1618"; g.beginPath();
    for (let k = 0; k < 16; k++) { const a = (k / 16) * 6.283, s = r * M * (k % 2 ? 0.35 : 0.75 + hash(x * 10, k) * 0.5); g.lineTo(cx + Math.cos(a) * s, cy + Math.sin(a) * s); }
    g.fill();
  }
});
const roofTexture = kit.canvasTexture(256, 256, (g, w) => { // teal tiles 0.5 m, a light diamond at each corner, a violet dot in each middle: 2 m a repeat
  const t = w / 4;
  g.fillStyle = shade(TEAL, -0.25); g.fillRect(0, 0, w, w);
  for (let i = 0; i <= 4; i++) for (let j = 0; j <= 4; j++) {
    const x = i * t, y = j * t;
    g.fillStyle = shade(TEAL, (hash(i % 4, j % 4 + 90) - 0.5) * 0.18); kit.pebble(g, x + 1.5, y + 1.5, t - 3, t - 3, (i % 4) * 4 + (j % 4) + 300, 0.25); g.fill(); // each tile a little off, its corners round (user 02/12)
    const q = 6.5 + hash(i % 4, j % 4 + 91) * 3; g.fillStyle = "#C8E6D8"; g.beginPath(); g.moveTo(x, y - q); g.quadraticCurveTo(x + 1, y - 1, x + q, y); g.quadraticCurveTo(x + 1, y + 1, x, y + q); g.quadraticCurveTo(x - 1, y + 1, x - q, y); g.quadraticCurveTo(x - 1, y - 1, x, y - q); g.fill();
    g.fillStyle = "#7A4E92"; g.beginPath(); g.arc(x + t / 2, y + t / 2, 3.5, 0, 7); g.fill();
  }
});
// a box with its uv from world metres: uv(x, y, z, nx, ny, nz) → [u, v]
const cube = (x0, y0, z0, x1, y1, z1, uv) => {
  const g = new THREE.BoxGeometry(x1 - x0, y1 - y0, z1 - z0).translate((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2), p = g.attributes.position, n = g.attributes.normal;
  for (let k = 0; k < p.count; k++) g.attributes.uv.setXY(k, ...uv(p.getX(k), p.getY(k), p.getZ(k), n.getX(k), n.getY(k), n.getZ(k)));
  return g;
};
const roofUV = (x, y, z, nx, ny) => (ny > 0.5 ? [x / 2, z / 2] : [0.06, 0.06]); // the edges plain teal
// the ruins, on flat ground: the corner fallen in, the door's wall, a roof left over the half away from the fall
// gathered in two small hamlets, the desert's only ones: the vignette's corner laid by hand and grown by two, another on the south plateau; each ruin on sand or earth all at one level, clear of roads, cliffs and the game's spots
const RUINS = [{ x: 77, z: 15, w: 7, d: 5, fallen: 1, door: 0, roof: true }, { x: 92, z: -8, w: 7, d: 4, fallen: 3, door: 1, roof: true }, { x: 89, z: 8, w: 5, d: 4, fallen: 1, door: 2 }];
const SPOTS = [...SPAWNS.desert, ...ITEMS, ...BOOSTERS, ...PADS];
const flat = (x, z, w, d) => { const l = cellAt(x + 1, z + 1).level; for (let i = x - 2; i <= x + w + 2; i++) for (let j = z - 2; j <= z + d + 2; j++) { const c = cellAt(i, j); if (c?.zone !== "desert" || (c.type !== "ground" && c.type !== "earth") || c.level !== l) return false; } return true; };
const VILLAGES = [[95, 5, 22], [132, 56, 16]], HOUSES = 5; // a hamlet's centre and reach in metres; its ruins at most, 10 m apart
for (const [vx, vz, reach] of VILLAGES) for (const c of cells.filter((c) => c.zone === "desert" && Math.hypot(c.x - vx, c.z - vz) < reach).sort((a, b) => hash(a.i + 300, a.j) - hash(b.i + 300, b.j))) {
  if (RUINS.filter((r) => Math.hypot(r.x + r.w / 2 - vx, r.z + r.d / 2 - vz) < reach + 4).length >= HOUSES) break;
  const w = 5 + Math.floor(hash(c.i, c.j + 301) * 3), d = 4 + Math.floor(hash(c.i, c.j + 302) * 2), x = c.x - 1, z = c.z - 1;
  if ((x + w > 61 && x < 105 && z + d > -11 && z < 43) || !flat(x, z, w, d) || SPOTS.some(([px, pz]) => px > x - 3 && px < x + w + 3 && pz > z - 3 && pz < z + d + 3) || RUINS.some((r) => Math.hypot(r.x + r.w / 2 - x - w / 2, r.z + r.d / 2 - z - d / 2) < 10)) continue; // the vignette's corner is laid by hand
  RUINS.push({ x, z, w, d, fallen: Math.floor(hash(c.i, c.j + 303) * 4), door: Math.floor(hash(c.i, c.j + 304) * 4), roof: hash(c.i, c.j + 305) < 0.6 });
}
const H = 3.4; // a ruin's storey
const TOWER = { x: 130.5, z: -18.5, w: 7, h: 34, drop: 11 }; // the landmark seen from the town: a tower of the ruins' walls, 34 m on the north plateau, off the east street; its top broken off down to drop at its corner towards the town

export const desert = (scene, x0, z0, x1, z1) => {
  const inside = (c) => c && c.zone === "desert" && c.x > x0 && c.x < x1 && c.z > z0 && c.z < z1, box = cells.filter(inside);
  const parts = { props: [], stones: [], blocks: [], solids: [], keep: [] };
  const flood = (is, join = () => true) => { const seen = new Set(), out = []; for (const c of box) if (is(c) && !seen.has(c)) { const run = new Set([c]); for (const b of run) for (const [a, e] of kit.DIRS) { const n = at(b.i + a, b.j + e); if (inside(n) && is(n) && join(b, n)) run.add(n); } run.forEach((n) => seen.add(n)); out.push([...run]); } return out; }; // the cells side by side that pass is(), and join() pairwise
  const lavaY = new Map(); // a surface per stretch of lava at one level, its banks rising around it; a bridge holds its stretches at one level; a lava fall between two
  const stretches = flood((c) => LOW.has(c.type), (b, n) => b.level === n.level || b.type === "bridge" || n.type === "bridge");
  for (const run of stretches) { const y = Math.min(...run.map((n) => n.level)) * STOREY - 1.4; for (const n of run) lavaY.set(n, y); }
  for (const run of stretches) if (run.length < 12) { const y = Math.min(...run.flatMap((b) => kit.DIRS.map(([a, e]) => lavaY.get(at(b.i + a, b.j + e)) ?? Infinity)), lavaY.get(run[0])); for (const n of run) lavaY.set(n, y); } // a few cells up a step, at a lake's edge: down with the rest
  const decks = flood((c) => c.type === "bridge"), deckY = new Map(); // the bridges, a deck per span at its lowest bank
  for (const span of decks) { const y = Math.min(...span.map((n) => n.level)) * STOREY; for (const n of span) deckY.set(n, y); }
  const rows = []; // the road's stairs: a row of stair cells per flight, from its low level to its high one, down to the centre's street where the road leaves it; a stair cell lies at its flight's foot
  for (const c of box.filter((c) => c.type === "stairs").sort((a, b) => a.j - b.j || a.i - b.i)) { const row = rows.at(-1), p = row?.at(-1); if (p?.j === c.j && p.i === c.i - 1) row.push(c); else rows.push([c]); } // shortcut: flights along x only, the east axis road; the north and south ones run along z
  const flights = rows.map((row) => {
    const run = [at(row[0].i - 1, row[0].j), ...row, at(row.at(-1).i + 1, row.at(-1).j)].filter((n) => row.includes(n) || n?.zone === "centre");
    const lo = Math.min(...run.map((c) => c.level)), hi = Math.max(...run.map((c) => c.level)), up = run.find((c) => c.level === hi).x > run.find((c) => c.level === lo).x ? 1 : -1;
    return { row, lo, hi, up };
  }), flightFoot = new Map(flights.flatMap((f) => f.row.map((c) => [c, f.lo])));
  // the world's edge, past the last walkable cells: a massif of cliffs over any eye, even the high views, so it closes the horizon (the ridges to the other territories keep their level)
  const EDGE = 159, massif = (x, z) => { // kit.massif's tiers, ledges, gullies and cirques; 3 m strata, a jagged crest
    const u = x - EDGE, base = top(cellAt(EDGE - 1, Math.max(-162, Math.min(162, z)))), crest = 30 + noise(x, z, 18) * 9 + noise(x + 9, z, 5) * 3 - Math.max(0, (z - HALF + 40) / 40) ** 2 * 28; // sinking over its last 40 m behind the countryside's granite headland
    return kit.massif(u, z, base, crest); // the strata in colour only: cut into steps on a metre grid, they turn to sawteeth
  };
  const top = (c) => (!inside(c) ? 0 : c.x > EDGE ? massif(c.x, c.z) : LOW.has(c.type) ? lavaY.get(c) : (c.type === "stairs" ? flightFoot.get(c) : c.level) * STOREY);
  const floor = (x, z) => { const c = cellAt(x, z); return c.type === "bridge" ? deckY.get(c) ?? 0 : top(c); };
  const { shift, cut, roll, lips } = kit.rims(inside, top, floor); // the rims rounded, a lip of sand rolled over them (user's reference, 2026-11-30)

  // the ground: a quad per cell at its level, drawn by the kit's shader; the kinds' edges made wavy
  const kind = (x, z) => { const c = cellAt(x + (noise(x, z, 3) - 0.5) * 3.6, z + (noise(z + 40, x, 3) - 0.5) * 3.6); return c?.type === "earth" ? "dirt" : c?.type === "path" || c?.type === "stairs" ? "track" : noise(x, z, 22) > 0.64 && c?.type === "ground" ? "dune" : spill(x, z) ?? "sand"; }; // dune: soft sand, a few wide fields, slower going
  const ground = [], cliff = [], colours = [];
  for (const c of box) if (!LOW.has(c.type) && c.x < EDGE) for (const [dx, dz] of [[-1, -1], [-1, 1], [1, 1], [-1, -1], [1, 1], [1, -1]]) ground.push(...shift(c.x + dx, top(c), c.z + dz, top(c)));
  // the cliffs: a wall wherever a cell stands over its neighbour, in kit.crag rock (ledges, buttresses, cracks shared from wall to wall), ex: each stratum;
  // strata 1.5 m thick at the same heights everywhere, so the layers run on from wall to wall; each column a shade apart, darker at its foot, bleached on the crest
  const STRATA = [0, 3, 1, 4, 2, 5].map((k) => CLIFF[k]);
  for (const c of box) kit.DIRS.forEach(([a, b], k) => {
    const n = at(c.i + a, c.j + b), y1 = top(c), y0 = top(n) - (LOW.has(n?.type) && inside(n) ? 0.4 : 0);
    if (y1 - y0 < 0.05 || (LOW.has(c.type) && LOW.has(n?.type)) || c.x > EDGE || n?.x > EDGE) return; // the massif makes its own
    const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a], s = c.i * 4 + k + c.j * 7919, tame = n?.type === "stairs" ? 0 : n?.type === "passage" ? 0.3 : 1; // none into the steps (its top, ground at the head's height, would lie over them)
    const under = kind(ex - a * 0.5, ez - b * 0.5), L = LIPS[under] && tame === 1 && !LOW.has(c.type) ? Math.min(0.5, (y1 - y0) * 0.4) : 0;
    const ys = kit.cliffRows(y0, y1, L), last = ys.length - 1, st = (e) => { const m = at(c.i + px * e, c.j + pz * e), mn = m && at(m.i + a, m.j + b); return !!mn && Math.abs(top(m) - y1) < 0.05 && Math.abs(top(mn) - top(n)) < 0.05; }, ends = [st(-1), st(1)];
    ys[last] -= L * 0.8; // the rock tucked under the lip
    const v = (u, r) => { // kit.crag's rock, none at a corner where the wall turns nor into the steps; near a rounded corner the columns follow its circle
      const w = u * 2 - 1, X = ex + px * w, Z = ez + pz * w, o = (u === 0 && !ends[0]) || (u === 1 && !ends[1]) ? 0 : kit.cragged(X, ys[r], Z, a, b, y1, kit.ROCK.desert) * tame, p = shift(X, ys[r], Z, y1);
      return [p[0] + a * o, p[1], p[2] + b * o];
    };
    const top4 = (u) => { const q = v(u, last); q[1] = y1; return q; };
    for (let r = 0; r < last; r++) for (const [u0, u1] of kit.CSPANS) {
      const q = [v(u0, r), v(u1, r), v(u1, r + 1), v(u0, r + 1)], hue = STRATA[(((Math.floor((ys[r] + ys[r + 1]) / 3) % 6) + 6) % 6)], tint = (hash(s, 40 + Math.round(u0 * 6)) - 0.5) * 0.08 + (r === last - 1 ? 0.06 : 0);
      const lo = kit.cragTone(new THREE.Color(shade(hue, tint - 0.06 - (r === 0 ? 0.08 : 0))), q, a, b, kit.ROCK.desert), hi = kit.cragTone(new THREE.Color(shade(hue, tint + 0.04)), q, a, b, kit.ROCK.desert);
      for (const m of [0, 2, 1, 0, 3, 2]) { cliff.push(...q[m]); const col = m < 2 ? lo : hi; colours.push(col.r, col.g, col.b); }
    }
    for (const [u0, u1] of kit.CSPANS) kit.upward(ground, [ex, y1, ez], top4(u0), top4(u1)); // the columns' tops, ground over them, fanned from the side's middle
    if (L) roll(top4, ex, ez, a, b, px, pz, y1, L, LIPS[under]);
    if (inside(n) && !LOW.has(n.type) && n.type !== "stairs" && n.x < EDGE) { const lo = Math.min(ex - px - a, ex + px), hi = Math.max(ex - px - a, ex + px), lz = Math.min(ez - pz - b, ez + pz), hz = Math.max(ez - pz - b, ez + pz); for (const [x, z] of [[lo, lz], [lo, hz], [hi, hz], [lo, lz], [hi, hz], [hi, lz]]) ground.push(x, y0, z); } // a metre in under this cell: no slot at a rounded corner's foot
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
  if (x1 > EDGE) { // the massif: banded rock where steep, pale sandstone on the crest, darker scree in the gullies
    const pos = [], col = [], BANDS = [1, 3, 0, 4, 2, 5], G = 2; // facets of 2 m, as big as the cells': finer, flat shading checkers them
    for (let x = EDGE; x < EDGE + 44; x += G) for (let z = z0 - 40; z < Math.min(z1 + 40, HALF); z += G) for (const tri of [[[0, 0], [0, 1], [1, 1]], [[0, 0], [1, 1], [1, 0]]]) {
      const p = tri.map(([a, b]) => [x + a * G, massif(x + a * G, z + b * G), z + b * G]), ys = p.map((v) => v[1]), y = (ys[0] + ys[1] + ys[2]) / 3;
      const colour = new THREE.Color(Math.max(...ys) - Math.min(...ys) > 1.2 ? shade(CLIFF[BANDS[Math.floor(y / 3) % 6]], (hash(x, z) - 0.5) * 0.06) : y > 26 ? SANDSTONE : "#B07850");
      for (const v of p) { pos.push(...v); col.push(colour.r, colour.g, colour.b); }
    }
    if (z1 + 40 > HALF) for (let x = EDGE; x < EDGE + 44; x += G) { // its end over the countryside's sea: a face straight down
      const q = [[x, -30], [x + G, -30], [x + G, massif(x + G, HALF)], [x, massif(x, HALF)]], colour = new THREE.Color(shade(CLIFF[BANDS[Math.floor(x / 3) % 6]], -0.1));
      for (const m of [0, 1, 2, 0, 2, 3]) { pos.push(q[m][0], q[m][1], HALF); col.push(colour.r, colour.g, colour.b); }
    }
    mesh(pos, kit.paint(0xffffff, { vertexColors: true }), ["color", new THREE.Float32BufferAttribute(col, 3)]).userData.rock = true; // smoothWorld rounds it and blends its colours
  }

  // the lava: bright, glowing, crusted, nothing like water
  const lava = [], uv = [];
  for (const c of box) if (LOW.has(c.type)) for (const [dx, dz] of [[-1, -1], [-1, 1], [1, 1], [-1, -1], [1, 1], [1, -1]]) { lava.push(c.x + dx, lavaY.get(c), c.z + dz); uv.push((c.x + dx) / 6, (c.z + dz) / 6); }
  for (const c of box) if (LOW.has(c.type)) kit.DIRS.forEach(([a, b]) => { // the falls: a glowing face down to the stretch below
    const n = at(c.i + a, c.j + b), y1 = lavaY.get(c), y0 = lavaY.get(n);
    if (!(y1 - y0 > 0.05)) return;
    const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a], q = [[ex - px, y0, ez - pz], [ex + px, y0, ez + pz], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]];
    for (const m of [0, 2, 1, 0, 3, 2]) { lava.push(...q[m]); uv.push((q[m][0] + q[m][2]) / 6, q[m][1] / 6); }
  });
  const flow = kit.flowing(lavaTexture, 0.006, 0.004), glow = kit.paint(0xffffff, { map: flow, emissive: 0xffffff, emissiveMap: flow, emissiveIntensity: 0.85, flatShading: false });
  mesh(lava, glow, ["uv", new THREE.Float32BufferAttribute(uv, 2)]).castShadow = false;
  let beat = 0;
  kit.ticks.push((dt) => (glow.emissiveIntensity = 0.85 + Math.sin((beat += dt) * 1.4) * 0.08 + Math.sin(beat * 3.7) * 0.04)); // the glow breathes
  kit.vents(scene, box.filter((c) => c.type === "lava" && hash(c.i, c.j + 5) < 0.3).map((c) => [c.x + (hash(c.j, c.i) - 0.5) * 1.2, lavaY.get(c), c.z + (hash(c.i + 3, c.j) - 0.5) * 1.2]));

  // the bridge: a stone deck over the gorge, a parapet along the lava
  for (const bridge of decks) {
    const y = deckY.get(bridge[0]), bx0 = Math.min(...bridge.map((c) => c.x)) - 1, bx1 = Math.max(...bridge.map((c) => c.x)) + 1, bz0 = Math.min(...bridge.map((c) => c.z)) - 1, bz1 = Math.max(...bridge.map((c) => c.z)) + 1;
    const dg = new THREE.BoxGeometry(bx1 - bx0, 0.9, bz1 - bz0), duv = dg.attributes.uv;
    for (let k = 0; k < duv.count; k++) duv.setXY(k, duv.getX(k) * (bx1 - bx0) / 3, duv.getY(k) * (bz1 - bz0) / 3);
    const deck = new THREE.Mesh(dg, kit.groundMaterial(() => "track", bx0, bz0, bx1, bz1, 1)); // flat stones strewn, as on the road
    deck.position.set((bx0 + bx1) / 2, y - 0.4, (bz0 + bz1) / 2);
    deck.castShadow = deck.receiveShadow = true;
    scene.add(deck);
    for (const c of bridge) kit.DIRS.forEach(([a, b], k) => {
      if (at(c.i + a, c.j + b)?.type !== "lava") return;
      const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a];
      kit.edging(parts.stones, [ex - px, ez - pz], [ex + px, ez + pz], { y: y + 0.05, h: 0.6, w: 0.4, out: [-a * 0.2, -b * 0.2], colour: SANDSTONE, seed: c.i * 31 + k });
    });
    for (const [x, z] of [[bx0 + 0.4, bz0 - 0.6], [bx1 - 0.4, bz0 - 0.6], [bx0 + 0.4, bz1 + 0.6], [bx1 - 0.4, bz1 + 0.6]]) parts.props.push(["lamp", x, 0, z, 1, 0]);
  }

  // the road's stairs: a flight of sandstone steps per row of stair cells
  for (const { row, lo, hi, up } of flights) {
    const xa = Math.min(...row.map((c) => c.x)) - 1, len = row.length * 2, n = (hi - lo) * 8, d = len / n, z = row[0].z;
    parts.keep.push(up > 0 ? { x0: xa - 3, z0: z - 1, x1: xa, z1: z + 1 } : { x0: xa + len, z0: z - 1, x1: xa + len + 3, z1: z + 1 }); // its foot clear, of the town's props too
    for (let k = 0; k < n; k++) {
      const x = up > 0 ? xa + (k + 0.5) * d : xa + len - (k + 0.5) * d, y = lo * STOREY + ((k + 1) * (hi - lo) * STOREY) / n;
      kit.tread(parts.blocks, x, lo * STOREY, y, z, d + 0.02, 2, true, SANDSTONE, k * 131 + row[0].j);
      parts.solids.push({ x0: up > 0 ? x - d / 2 : xa, z0: z - 1.01, x1: up > 0 ? xa + len : x + d / 2, z1: z + 1.01, y }); // each step runs on under the higher ones, rows overlap: no seam drops the feet to the flight's foot
    }
  }

  // the props: palms living and dead, dry grass, dark hexagonal stones in the earth; on the sand, sparse: dead trees and shrubs, pink slabs, violet stone trees, an old mine, a cactus
  const soil = (x, z) => { const c = cellAt(x, z); return !inside(c) ? null : c.type === "earth" ? "dirt" : c.type === "ground" ? "sand" : null; };
  kit.scatter(parts.props, soil, {
    dirt: { hexes: 0.06, dry: 0.08, pebble: 0.04, whites: 0.01, palm: [0.02, 1.4], deadpalm: [0.012, 1.4], bush: [0.012, 0.8], twig: [0.01, 0.6], boulder: [0.004, 1.2] },
    sand: { dry: 0.015, pebble: 0.01, whites: 0.006, twig: 0.006, rock: 0.003, slab: [0.003, 1.5], palm: [0.0012, 2], deadpalm: [0.001, 2], stump: 0.001, deadtree: [0.0006, 3], branch: 0.0015, mushroom: [0.0005, 2.5], boulder: [0.0015, 1.5], mine: 0.0004, cactus: [0.0006, 1] },
  }, x0, z0, x1, z1);
  const placed = [["deadtree", 85.5, 0, 12.5, 1, 0.4], ["deadtree", 101, 0, -6.5, 0.85, 2], ["mushroom", 73, 0, 21, 1, 0], ["mushroom", 98.5, 0, 19, 0.8, 1.5], ["well", 72.5, 0, 16.5, 1, 0.3]];
  parts.solids.push({ x0: 71.7, z0: 15.7, x1: 73.3, z1: 17.3, y: floor(72.5, 16.5) + 2.2 }); // the well's rim and posts, not climbed
  parts.props = parts.props.filter(([, x, , z]) => !RUINS.some((r) => x > r.x - 1 && x < r.x + r.w + 1 && z > r.z - 1 && z < r.z + r.d + 1) && !placed.some((p) => Math.hypot(x - p[1], z - p[3]) < 2.5)); // nothing grows in a ruin nor under the big trees
  parts.props.push(...placed, ["branch", 84, 0, 10.5, 1, 1.2]);
  parts.props.push(["mine", 68, 0, 34, 1, 0], ["mine", 70.5, 0, 36.5, 0.9, 1], ["cactus", 66, 0, 38.5, 1, 0.5], ["cactus", 101, 0, 38, 0.9, 2]);

  // the ruins: cream walls in 1 m columns, lower and lower towards the corner fallen in; white pillars at the corners left standing; the teal roof, holed, a clay dome on it
  const walls = [], roofs = [], up = [];
  for (const [r, R] of RUINS.entries()) {
    if (R.x < x0 || R.x + R.w > x1 || R.z < z0 || R.z + R.d > z1) continue; // only the box's
    const { x: rx, z: rz, w, d } = R, base = floor(rx + 0.5, rz + 0.5), corners = [[rx, rz], [rx + w, rz], [rx + w, rz + d], [rx, rz + d]], [fx, fz] = corners[R.fallen];
    const height = (cx, cz) => { // full far from the fall, down to nothing at it, jagged where broken
      const f = Math.min(1, Math.max(0, (Math.hypot(cx - fx, cz - fz) / Math.max(w, d) - 0.05) / 0.45)), j = hash(Math.round(cx * 2) + r * 50, Math.round(cz * 2));
      return R.roof ? H * (0.1 + 0.9 * f ** 1.3) + (f < 1 ? (j - 0.5) * 0.5 : 0) : H * 0.8 * (0.1 + 0.9 * f ** 1.3) + (j - 0.5) * 0.8;
    };
    [[0, rz, "x"], [1, rx + w - 0.5, "z"], [2, rz + d - 0.5, "x"], [3, rx, "z"]].forEach(([side, at, axis]) => {
      const n = axis === "x" ? w : d - 1;
      for (let k = 0; k < n; k++) {
        const a = axis === "x" ? k : k + 0.5, [cx, cz] = axis === "x" ? [rx + a + 0.5, at + 0.25] : [at + 0.25, rz + a + 0.5], h = height(cx, cz), door = side === R.door && k === 2 && h > 2.5;
        if (h < 0.25) continue;
        const tile = side === R.door && a < 4 ? 1 : 0, local = a % 4, y0 = base + (door ? 2.2 : 0);
        const uv = (x, y, z, nx, ny, nz) => (Math.abs(axis === "x" ? nz : nx) > 0.5 ? [(tile * 4 + local + (axis === "x" ? x - rx : z - rz) - a) / 8, (y - base) / 4] : [(tile * 4 + local + 0.5) / 8, 0.985]);
        const [bx0, bz0, bx1, bz1] = axis === "x" ? [rx + a, at, rx + a + 1, at + 0.5] : [at, rz + a, at + 0.5, rz + a + 1];
        walls.push(cube(bx0, y0, bz0, bx1, base + h, bz1, uv));
        parts.solids.push({ x0: bx0, z0: bz0, x1: bx1, z1: bz1, y: base + h, ...(door && { y0 }) });
      }
    });
    for (const [k, [cx, cz]] of corners.entries()) { // the white pillars, standing out of the corners
      const h = height(cx, cz) + (R.roof ? 0.6 : 0.3), px = cx + (k === 1 || k === 2 ? -0.25 : 0.25), pz = cz + (k > 1 ? -0.25 : 0.25);
      if (k === R.fallen || h < 2.2) continue;
      parts.blocks.push([kit.place(px, base + h / 2, pz, 0.8, h, 0.8), WHITE]);
      parts.solids.push({ x0: px - 0.4, z0: pz - 0.4, x1: px + 0.4, z1: pz + 0.4, y: base + h });
    }
    for (const [k, [ox2, oz2]] of [[0, 0], [0.9, 0.6], [-0.7, 0.9], [1.6, -0.4]].entries()) parts.props.push([k === 3 ? "whites" : "rubble", fx + (fx > rx ? 1 : -1) * ox2 * (k % 2 ? -1 : 1), 0, fz + (fz > rz ? 1 : -1) * oz2, 0.8 + k * 0.15, k]); // the fallen corner's heap, in and out
    if (!R.roof) continue;
    const east = R.fallen === 1 || R.fallen === 2, half = Math.ceil(w / 2), ox = east ? rx : rx + w - half, edge = east ? ox + half - 1 : ox; // the roof's row of tiles towards the fall
    for (let i = ox; i < ox + half; i++) for (let j = rz; j < rz + d; j++) {
      if ((i === edge && hash(j, r + 91) < 0.5) || (i === ox + 1 && j === rz + 1)) continue; // broken off at its edge, a shell's hole
      roofs.push(cube(i, base + H, j, i + 1, base + H + 0.25, j + 1, roofUV));
      parts.solids.push({ x0: i, z0: j, x1: i + 1, z1: j + 1, y: base + H + 0.25, y0: base + H });
    }
    for (const t of [0, 1]) roofs.push(cube(-0.7, -0.12, -0.5, 0.7, 0.12, 0.5, roofUV).rotateZ(east ? -0.5 : 0.5).rotateY(t * 0.6 - 0.3).translate(edge + (east ? 1.6 : -0.6), base + 0.55, rz + 1.2 + t * (d - 2.4))); // fallen in, leaning on the floor
    up.push(["dome", ox + half / 2, base + H + 0.25, rz + d / 2, 0.7, 0]);
  }
  // the tower in ruins: cream walls in 1 m columns, storeys of 4 m with their painted band and their windows, broken down towards the town's corner; teal cornices every two storeys,
  // white pillars up the corners left standing, a piece of its top floor still held on the far side, a clay dome on it; the fog takes it as if it stood nearer
  const tower = [], ledges = [], pillars = [];
  if (inside(cellAt(TOWER.x + TOWER.w / 2, TOWER.z + TOWER.w / 2))) {
    const { x: rx, z: rz, w, h, drop } = TOWER, d = w, base = floor(rx + w / 2, rz + d / 2), [fx, fz] = [rx, rz]; // fallen at its north-west corner, the town's side
    const height = (cx, cz) => { const f = Math.min(1, Math.hypot(cx - fx, cz - fz) / (w * 1.15)), j = hash(Math.round(cx * 2) + 700, Math.round(cz * 2)); return h - drop * (1 - f) ** 1.2 + (f < 1 ? (j - 0.5) * 1.6 : 0); };
    [[0, rz, "x", [0, -1]], [1, rx + w - 0.5, "z", [1, 0]], [2, rz + d - 0.5, "x", [0, 1]], [3, rx, "z", [-1, 0]]].forEach(([side, at, axis, [ox, oz]]) => {
      const n = axis === "x" ? w : d - 1;
      for (let k = 0; k < n; k++) {
        const a = axis === "x" ? k : k + 0.5, [cx, cz] = axis === "x" ? [rx + a + 0.5, at + 0.25] : [at + 0.25, rz + a + 0.5], top = base + height(cx, cz), local = a % 4;
        const uv = (x, y, z, nx, ny, nz) => (Math.abs(axis === "x" ? nz : nx) > 0.5 ? [(local + (axis === "x" ? x - rx : z - rz) - a) / 8, (y - base) / 4] : [(local + 0.5) / 8, 0.985]);
        const [bx0, bz0, bx1, bz1] = axis === "x" ? [rx + a, at, rx + a + 1, at + 0.5] : [at, rz + a, at + 0.5, rz + a + 1];
        tower.push(cube(bx0, base, bz0, bx1, top, bz1, uv));
        parts.solids.push({ x0: bx0, z0: bz0, x1: bx1, z1: bz1, y: top });
        for (let y = base + 8; y < top - 0.6; y += 8) { const j = (m) => hash(k * 7 + m, Math.round(y + cx * 3 + cz * 5)), yy = y + (j(1) - 0.5) * 0.14, th = 0.3 * (0.75 + 0.55 * j(2)), o = 0.3 * (0.7 + 0.7 * j(3)); ledges.push(cube(bx0 + Math.min(0, ox) * o - (ox ? 0 : 0.01), yy, bz0 + Math.min(0, oz) * o, bx1 + Math.max(0, ox) * o, yy + th, bz1 + Math.max(0, oz) * o, roofUV)); } // a cornice, out of the wall, set by hand: each length its own height, thickness and reach
      }
    });
    for (const [k, [cx, cz]] of [[rx, rz], [rx + w, rz], [rx + w, rz + d], [rx, rz + d]].entries()) { // the white pillars, up the corners left standing
      const px = cx + (k === 1 || k === 2 ? -0.25 : 0.25), pz = cz + (k > 1 ? -0.25 : 0.25), ph = height(cx, cz) + 0.6;
      if (k === 0) continue;
      pillars.push(new THREE.BoxGeometry(0.8, ph, 0.8).translate(px, base + ph / 2, pz));
      parts.solids.push({ x0: px - 0.4, z0: pz - 0.4, x1: px + 0.4, z1: pz + 0.4, y: base + ph });
    }
    const fy = base + 32, held = []; // the top floor, where the walls still hold it
    for (let i = rx + 0.5; i < rx + w - 0.5; i++) for (let j = rz + 0.5; j < rz + d - 0.5; j++) if (height(i + 0.5, j + 0.5) - 32 > 0.8) { ledges.push(cube(i, fy, j, i + 1, fy + 0.25, j + 1, roofUV)); held.push([i + 0.5, j + 0.5]); }
    if (held.length) up.push(["dome", held.reduce((s, [x]) => s + x, 0) / held.length, fy + 0.25, held.reduce((s, [, z]) => s + z, 0) / held.length, 2, 0.4]);
  }
  for (const [geometries, material] of [[tower, { map: wallTexture }], [ledges, { map: roofTexture }], [pillars, { color: WHITE }]]) if (geometries.length) {
    const m = new THREE.Mesh(mergeGeometries(geometries), kit.paint(0xffffff, { ...material, onBeforeCompile: kit.thinFog }));
    m.castShadow = m.receiveShadow = true;
    scene.add(m);
  }
  for (const [geometries, map] of [[walls, wallTexture], [roofs, roofTexture]]) if (geometries.length) {
    const m = new THREE.Mesh(mergeGeometries(geometries), kit.paint(0xffffff, { map }));
    m.castShadow = m.receiveShadow = true;
    scene.add(m);
  }
  parts.props.push(["sandbag", 91, 0, -5.4, 1, 0], ["sandbag", 91.2, 0, 3.4, 1, Math.PI], ["sandbag", 81, 0, 25.6, 1, 0.3], ["sandbag", 92.4, 0, 36.8, 1, -0.2]);
  parts.props = parts.props.filter(([, x, , z]) => [-5.4, 3.4].every((oz) => Math.hypot(x - 82.6, z - oz) > 1.6)); // the obelisks' plinths left bare
  parts.props.push(["obelisk", 82.6, 0, -5.4, 1, 0], ["obelisk", 82.6, 0, 3.4, 1, 0]);
  parts.props = parts.props.filter(([, x, , z]) => inside(cellAt(x, z)) && !cut(x, z) && !(x > TOWER.x - 1.5 && x < TOWER.x + TOWER.w + 1.5 && z > TOWER.z - 1.5 && z < TOWER.z + TOWER.w + 1.5)); // the vignette's hand-laid props, only in a box that holds them; nothing at the tower's foot
  const climb = kit.climbs(parts, box, (c) => ["ground", "earth"].includes(c.type), top, { earth: "#B07A4E", wood: "#6A4A30" }); // the side stairs, clear of what grows
  parts.props = parts.props.filter(([, x, , z]) => climb.clear(x, z));
  for (const p of parts.props) p[2] = floor(p[1], p[3]);
  parts.props.push(...up, ...climb.props); // the domes, on the roofs
  return { parts, floor, kind, ruins: { walls, roofs }, glow }; // glow: the lava's own, for its flood (vignette.js)
};
