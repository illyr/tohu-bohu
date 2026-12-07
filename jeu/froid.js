// A corner of the cold at the final level of detail, a mockup (froid.html: vignette.js with the body's data-zone).
// carte.js's cells, each at its level (3 m): soft snow in pale facets, brown-violet cliffs capped with snow and icicles, dark stone pillars at their feet;
// the frozen river laid as pack ice, slippery, sunk under its banks, its plates cracked, two holes of deadly navy water; the road's stairs, a military camp across it at the top;
// against the centre only, brown earth, the pink trail and the striped trees: the passage from one world to the other; a giant snowman, 30 m, on the high plateau: the cold's landmark, seen from the town down the north street.
import * as THREE from "three";
import { STOREY, at, cellAt, cells, hash, noise, shade, spill } from "./carte.js";
import * as kit from "./kit.js";

const VOID = "#1B1F33", DECK = "#7A6458", STEEL = "#353A78";
const CLIFF = ["#5E4A52", "#6E5458", "#7A5E5A", "#86686A", "#8E7068", "#987A72"], ICE = ["#A6D2E6", "#94C6DE", "#BCE0EE"], SNOW = "#F2F5FA", STAIR = "#A8A4B4", CONCRETE = "#8C939E";
const QUAD = [[-1, -1], [-1, 1], [1, 1], [-1, -1], [1, 1], [1, -1]];
const LIPS = { snow: kit.tones(kit.GROUND.snow, "#D8E0EE", "#C2CCDE", "#A8B4CC"), powder: kit.tones(kit.GROUND.powder, "#DEE6F2", "#C8D2E4", "#AEBAD0"), mud: kit.tones(kit.GROUND.mud, "#5E4440", "#4E3836", "#3E2C2C") }; // the lips rolled over the cliffs, in the ground they top: snow, powder, the trodden track
const SINK = 0.5, DEEP = 1.8, GAP = 200; // the pack ice under its banks; its plates' thickness, seen at the holes; the crevasse's depth
const STRATA = ["#BCE0EE", "#94C6DE", "#E4F2F8", "#7FB2D2", "#A6D2E6", "#6A9CC4"].map((h) => new THREE.Color(h)), ABYSS = new THREE.Color("#070916"); // the crevasse's walls: layers of old ice, dark further down
const HOLES = [[21.5, -78, 3.4], [25, -97, 2.4], [44, -137.5, 2.6], [-50, -130, 3.6]]; // the open water, deadly: very little of it, two in the vignette, one up the river, one in the lake
const GIANT = { x: 14, z: -134, s: 15.5 }; // the landmark: the snowman 30 m high on the high plateau, off the road, looking down the north street at the town
const frozen = (c) => c?.type === "ice" || c?.type === "icelake";
const open = (x, z) => frozen(cellAt(x, z)) && HOLES.some(([hx, hz, r]) => Math.hypot(x - hx, (z - hz) * 0.7) < r + (noise(x, z, 1.5) - 0.5) * 1.6);
const border = (x, z) => z > -66 + noise(x, z, 6) * 5; // the brown earth, against the centre
const TRAIL = [[0, -60], [4, -62.5], [9, -61], [13, -63.5], [18, -61.5], [23, -62]]; // the pink trail's branch off the road, east to the ice
const onTrail = (x, z) => TRAIL.slice(1).some(([bx, bz], k) => {
  const [ax, az] = TRAIL[k], dx = bx - ax, dz = bz - az, t = Math.max(0, Math.min(1, ((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz)));
  return Math.hypot(x - ax - dx * t, z - az - dz * t) < 1.2 + (noise(x, z, 2) - 0.5) * 0.8;
});

export const froid = (scene, x0, z0, x1, z1) => {
  const inside = (c) => c && c.zone === "froid" && c.x > x0 && c.x < x1 && c.z > z0 && c.z < z1, box = cells.filter(inside);
  const parts = { props: [], stones: [], blocks: [], solids: [], keep: [] };
  const road = (c) => c?.type === "path" || c?.type === "stairs";
  const low = (c) => c?.type === "void" || c?.type === "bridge"; // the crevasse: its floor far down, the bridge's deck spans over it
  const lake = Math.min(...box.filter((c) => c.type === "icelake").map((c) => c.level)); // the frozen lake all at one level, its banks rising around it
  const cols = []; // the road's stairs: a column of stair cells per flight, from its low level to its high one, down to the centre's street where the road leaves it; a stair cell lies at its flight's foot
  for (const c of box.filter((c) => c.type === "stairs").sort((a, b) => a.i - b.i || a.j - b.j)) { const col = cols.at(-1), p = col?.at(-1); if (p?.i === c.i && p.j === c.j - 1) col.push(c); else cols.push([c]); } // shortcut: flights along z only, the north road
  const flights = cols.map((col) => {
    const run = [at(col[0].i, col[0].j - 1), ...col, at(col[0].i, col.at(-1).j + 1)].filter((n) => col.includes(n) || n?.zone === "centre");
    const lo = Math.min(...run.map((c) => c.level)), hi = Math.max(...run.map((c) => c.level)), up = run.find((c) => c.level === hi).z > run.find((c) => c.level === lo).z ? 1 : -1;
    return { col, lo, hi, up };
  }), flightFoot = new Map(flights.flatMap((f) => f.col.map((c) => [c, f.lo])));
  // the world's edge, past the last walkable cells: a massif of cliffs over any eye, as the desert's, its gullies and ledges under snow (the ridges to the other territories keep their level)
  const EDGE = -159, massif = (x, z) => {
    const u = EDGE - z, base = top(cellAt(Math.max(-157, Math.min(157, x)), EDGE + 1)), crest = 30 + noise(x, z, 18) * 9 + noise(x, z + 9, 5) * 3;
    return kit.massif(u, x, base, crest);
  };
  const top = (c) => (!inside(c) ? 0 : c.z < EDGE ? massif(c.x, c.z) : frozen(c) ? (c.type === "icelake" ? lake : c.level) * STOREY - SINK : low(c) ? c.level * STOREY - GAP : (c.type === "stairs" ? flightFoot.get(c) : c.level) * STOREY);
  const span = box.filter((c) => c.type === "bridge"), deckY = Math.min(...span.map((c) => c.level)) * STOREY; // shortcut: one deck for all the box's bridge cells, the cold has a single bridge; a flood per span if a second comes
  const floor = (x, z) => { const c = cellAt(x, z); return c?.type === "bridge" && inside(c) ? deckY : top(c); };
  const { shift, cut, roll, lips } = kit.rims(inside, top, floor); // the rims rounded, a lip of snow rolled over them (user's reference, 2026-11-30)

  // the ground: a quad per cell at its level, drawn by the kit's shader; the kinds' edges made wavy
  const kind = (x, z) => {
    if (frozen(cellAt(x, z))) return "floe";
    const wx = x + (noise(x, z, 3) - 0.5) * 2.4, wz = z + (noise(z + 40, x, 3) - 0.5) * 2.4, c = cellAt(wx, wz);
    if (border(wx, wz)) return road(c) || onTrail(x, z) ? "trail" : "mud";
    return road(c) || c?.type === "rockc" || c?.type === "passage" ? "mud" : c?.type === "snowhigh" ? "powder" : spill(x, z) ?? "snow"; // the road and the passage a trodden track, the outcrops bare, the high plateau deep in powder
  };
  const ground = [], floe = [], edges = [], edgeColours = [], cliff = [], colours = [], chasm = [], chasmColours = [], hang = [];
  for (const c of box) if (!frozen(c) && !low(c) && c.z > EDGE) for (const [dx, dz] of QUAD) ground.push(...shift(c.x + dx, top(c), c.z + dz, top(c)));
  // the pack ice: a quad a metre, its inner corners shaken so the plates' edges zigzag; none over open water, a blue face down into it
  const isIce = (x, z) => inside(cellAt(x, z)) && frozen(cellAt(x, z));
  const corner = (x, z) => ([[-0.5, -0.5], [0.5, -0.5], [-0.5, 0.5], [0.5, 0.5]].every(([a, b]) => isIce(x + a, z + b)) ? [x + (hash(x * 3 + 500, z * 3) - 0.5) * 0.45, z + (hash(z * 3, x * 3 + 501) - 0.5) * 0.45] : [x, z]);
  const RIM = new THREE.Color("#E4F4FA"), BLUE = new THREE.Color("#4E8EC0");
  for (const c of box) if (frozen(c)) for (const sx of [c.x - 1, c.x]) for (const sz of [c.z - 1, c.z]) {
    if (open(sx + 0.5, sz + 0.5)) continue;
    const y = top(c), [a, b, d, e] = [[sx, sz], [sx, sz + 1], [sx + 1, sz + 1], [sx + 1, sz]].map(([x, z]) => corner(x, z));
    for (const [x, z] of [a, b, d, a, d, e]) floe.push(x, y, z);
    for (const [[p, q], [ox, oz]] of [[[a, b], [-1, 0]], [[b, d], [0, 1]], [[d, e], [1, 0]], [[e, a], [0, -1]]]) {
      if (!open(sx + 0.5 + ox, sz + 0.5 + oz)) continue;
      for (const [[x, z], dy] of [[p, 0], [q, 0], [q, DEEP], [p, 0], [q, DEEP], [p, DEEP]]) { edges.push(x, y - dy, z); const col = dy ? BLUE : RIM; edgeColours.push(col.r, col.g, col.b); }
    }
  }
  // the cliffs: a wall wherever a cell stands over its neighbour, in kit.crag rock (ledges, buttresses, cracks), brown-violet, lighter up top; a lip of snow over each, icicles under it, dark pillars at its foot; the pack ice's banks and falls in ice
  for (const c of box) kit.DIRS.forEach(([a, b], k) => {
    const n = at(c.i + a, c.j + b), y1 = top(c);
    if (y1 - top(n) < 0.05 || (low(c) && low(n)) || c.z < EDGE || n?.z < EDGE) return; // the massif makes its own
    const y0 = top(n) - (inside(n) && frozen(n) ? DEEP : 0); // down under the pack ice, for the holes along a bank
    const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a], s = c.i * 4 + k + c.j * 7919, t = 0.3 + hash(s, 1) * 0.4, rock = !frozen(c) && y1 - top(n) > 1;
    const gap = low(n) && !low(c), band = (y) => Math.floor(y / 2.5); // a crevasse wall: strata at fixed heights, so they run on from one wall to the next
    const lipped = rock && !road(n) && n?.type !== "bridge", L = lipped ? Math.min(0.55, (y1 - y0) * 0.45) : 0;
    const ys = kit.cliffRows(y0, y1, L), last = ys.length - 1, lean = (r) => (gap ? ((y1 - ys[r]) / (y1 - y0)) * 0.9 : 0), tame = n?.type === "stairs" ? 0 : n?.type === "passage" ? 0.3 : 1; // a crevasse's ribs reach further in down below
    const st = (e) => { const m = at(c.i + px * e, c.j + pz * e), mn = m && at(m.i + a, m.j + b); return !!mn && Math.abs(top(m) - y1) < 0.05 && Math.abs(top(mn) - top(n)) < 0.05; }, ends = [st(-1), st(1)];
    ys[last] -= L * 0.8; // the rock tucked under the lip
    const v = (u, r) => { // kit.crag's rock, none at a corner where the wall turns, nor into the steps; the corners rounded
      const w = u * 2 - 1, X = ex + px * w, Z = ez + pz * w, o = (u === 0 && !ends[0]) || (u === 1 && !ends[1]) ? 0 : (kit.cragged(X, ys[r], Z, a, b, y1, kit.ROCK.froid) + lean(r)) * tame, p = shift(X, ys[r], Z, y1);
      return [p[0] + a * o, p[1], p[2] + b * o];
    };
    for (let r = 0; r + 1 < ys.length; r++) for (const [u0, u1] of kit.CSPANS) {
      const q = [v(u0, r), v(u1, r), v(u1, r + 1), v(u0, r + 1)];
      const col = kit.cragTone(gap ? STRATA[((band(ys[r]) % 6) + 6) % 6].clone().lerp(ABYSS, Math.min(1, (y1 - ys[r + 1]) / 6) ** 0.5).multiplyScalar(1 + (hash(s + r, u0 * 2 + 5) - 0.5) * 0.08) : new THREE.Color(rock ? CLIFF[Math.floor(hash(s + r, u0 * 2 + 5) * 3) + (r === ys.length - 2 ? 3 : 0)] : ICE[Math.floor(hash(s + r, u0 * 2 + 5) * 3)]), q, a, b, kit.ROCK.froid);
      for (const m of [0, 2, 1, 0, 3, 2]) { (gap ? chasm : cliff).push(...q[m]); (gap ? chasmColours : colours).push(col.r, col.g, col.b); }
    }
    const rim = (u) => { const q = v(u, last); q[1] = y1; return q; };
    if (!frozen(c)) for (const [u0, u1] of kit.CSPANS) kit.upward(ground, [ex, y1, ez], rim(u0), rim(u1)); // the rock's top, ground over it
    if (inside(n) && !low(n) && !frozen(n) && n.type !== "bridge" && n.type !== "stairs" && n.z > EDGE) { const lo = Math.min(ex - px - a, ex + px), hi = Math.max(ex - px - a, ex + px), lz = Math.min(ez - pz - b, ez + pz), hz = Math.max(ez - pz - b, ez + pz); for (const [x, z] of [[lo, lz], [lo, hz], [hi, hz], [lo, lz], [hi, hz], [hi, lz]]) ground.push(x, y0, z); } // a metre in under this cell: no slot at a rounded corner's foot
    if (!rock || road(n) || n?.type === "bridge") return; // the steps hide the wall at a flight's head, a lip would bar the bridge
    const under = kind(ex - a * 0.5, ez - b * 0.5); roll(rim, ex, ez, a, b, px, pz, y1, L, LIPS[under] ?? (under === "trail" ? LIPS.mud : LIPS.snow)); // the lip, rolled over the edge
    if (hash(s, 9) < 0.55) hang.push(["icicle", ex + a * 0.72 + px * (hash(s, 10) - 0.5) * 1.4, y1 - 0.12, ez + b * 0.72 + pz * (hash(s, 10) - 0.5) * 1.4, 0.8 + hash(s, 11) * 0.7, hash(s, 12) * 6.283]);
    if (hash(s, 13) < 0.35 && inside(n) && !frozen(n) && !low(n) && !road(n) && !road(c) && n.type !== "passage") {
      const x = ex + a * 0.9 + px * (hash(s, 14) - 0.5) * 1.2, z = ez + b * 0.9 + pz * (hash(s, 14) - 0.5) * 1.2, k = 0.8 + hash(s, 15) * 0.7;
      parts.props.push(["pillar", x, 0, z, k, hash(s, 16) * 6.283]);
      parts.solids.push({ x0: x - 0.4 * k, z0: z - 0.4 * k, x1: x + 0.4 * k, z1: z + 0.4 * k, y: top(n) + 2.4 * k }); // a stone one stands on, never walks through
    }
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
  mesh(floe, Object.assign(kit.groundMaterial(kind, x0 - 1, z0 - 1, x1 + 1, z1 + 1), { roughness: 0.35 })); // the pack ice, glossier
  mesh(cliff, kit.paint(0xffffff, { vertexColors: true }), ["color", new THREE.Float32BufferAttribute(colours, 3)]).userData.rock = true; // smoothWorld rounds it and blends its colours
  lips(scene);
  const flatFog = (m) => Object.assign(m, { onBeforeCompile: (s) => (s.vertexShader = s.vertexShader.replace("#include <fog_vertex>", "#ifdef USE_FOG\n\tvFogDepth = distance((modelMatrix * vec4(transformed, 1.0)).xz, cameraPosition.xz);\n#endif")) }); // the fog by the distance across only: the depth stays dark (its pale would fill it), yet far off the crevasse fades like the rest
  if (chasm.length) mesh(chasm, flatFog(kit.paint(0xffffff, { vertexColors: true })), ["color", new THREE.Float32BufferAttribute(chasmColours, 3)]).userData.rock = true; // smoothWorld rounds it and blends its colours
  mesh(edges, kit.paint(0xffffff, { vertexColors: true, side: THREE.DoubleSide }), ["color", new THREE.Float32BufferAttribute(edgeColours, 3)]).userData.rock = true; // smoothWorld rounds it and blends its colours
  if (z0 < EDGE) { // the massif: banded rock where steep, snow on the ledges, in the gullies and on the crest
    const pos = [], col = [], BANDS = [1, 3, 0, 4, 2, 5], G = 2; // facets of 2 m, as big as the cells'
    for (let z = EDGE; z > EDGE - 44; z -= G) for (let x = x0 - 40; x < x1 + 40; x += G) for (const tri of [[[0, 0], [1, -1], [0, -1]], [[0, 0], [1, 0], [1, -1]]]) {
      const p = tri.map(([a, b]) => [x + a * G, massif(x + a * G, z + b * G), z + b * G]), ys = p.map((v) => v[1]), y = (ys[0] + ys[1] + ys[2]) / 3;
      const colour = new THREE.Color(Math.max(...ys) - Math.min(...ys) > 1.4 ? shade(CLIFF[BANDS[Math.floor(y / 3) % 6]], (hash(x, z) - 0.5) * 0.06) : shade(SNOW, -hash(x, z + 1) * 0.05));
      for (const v of p) { pos.push(...v); col.push(colour.r, colour.g, colour.b); }
    }
    mesh(pos, kit.paint(0xffffff, { vertexColors: true }), ["color", new THREE.Float32BufferAttribute(col, 3)]).userData.rock = true; // smoothWorld rounds it and blends its colours
  }
  const other = []; // the box's cells of the other territories: vignette.js's plain plane, which leaves the box to the cold so the crevasse can go down
  for (const c of cells) if (c.zone !== "froid" && c.x > x0 && c.x < x1 && c.z > z0 && c.z < z1) for (const [dx, dz] of QUAD) other.push(c.x + dx, -0.03, c.z + dz);
  if (other.length) mesh(other, kit.paint("#E2E9F2"));
  const pit = []; // the crevasse's floor, black, deadly
  for (const c of box) if (low(c)) for (const [dx, dz] of QUAD) pit.push(c.x + dx, top(c), c.z + dz);
  if (pit.length) mesh(pit, flatFog(kit.paint(VOID)));
  for (const [hx, hz, r] of HOLES) { // the water in the holes: deep navy, a darker bed under it
    const y = floor(hx, hz) - 0.75, w = 2 * r + 6;
    if (!inside(cellAt(hx, hz))) continue;
    for (const [dy, paint] of [[0, new THREE.MeshStandardMaterial({ color: "#22308E", roughness: 0.12, transparent: true, opacity: 0.82 })], [-1.1, kit.paint("#0E1236")]]) {
      const m = new THREE.Mesh(new THREE.PlaneGeometry(w, w * 1.4).rotateX(-Math.PI / 2), paint);
      m.position.set(hx, y + dy, hz);
      m.receiveShadow = true;
      scene.add(m);
    }
  }

  // the bridge over the crevasse: a deck of planks at its lower bank, steel rails along the void
  if (span.length) {
    for (const c of span) { // a deck per cell: a box round them all would lie on the banks where the crack bends
      kit.tread(parts.blocks, c.x, deckY - 0.6, deckY, c.z, 2, 2, span.every((e) => e.i === c.i), DECK, c.i * 53 + c.j, 5 + Math.floor(hash(c.i, c.j + 7) * 3)); // boards across the way, laid by hand
      parts.solids.push({ x0: c.x - 1, z0: c.z - 1, x1: c.x + 1, z1: c.z + 1, y: deckY });
    }
    for (const c of span) kit.DIRS.forEach(([a, b], k) => {
      if (at(c.i + a, c.j + b)?.type !== "void") return;
      const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a];
      kit.edging(parts.stones, [ex - px, ez - pz], [ex + px, ez + pz], { y: deckY, h: 0.9, w: 0.16, out: [-a * 0.1, -b * 0.1], colour: STEEL, seed: c.i * 31 + k });
    });
  }

  // the road's stairs: a flight of grey stone steps per column of stair cells
  for (const { col, lo, hi, up } of flights) {
    const za = Math.min(...col.map((c) => c.z)) - 1, len = col.length * 2, n = (hi - lo) * 8, d = len / n, x = col[0].x;
    parts.keep.push(up > 0 ? { x0: x - 1, z0: za - 3, x1: x + 1, z1: za } : { x0: x - 1, z0: za + len, x1: x + 1, z1: za + len + 3 }); // its foot clear
    for (let k = 0; k < n; k++) {
      const z = up > 0 ? za + (k + 0.5) * d : za + len - (k + 0.5) * d, y = lo * STOREY + ((k + 1) * (hi - lo) * STOREY) / n;
      kit.tread(parts.blocks, x, lo * STOREY, y, z, d + 0.02, 2, false, STAIR, k * 131 + col[0].i);
      parts.solids.push({ x0: x - 1.01, z0: up > 0 ? z - d / 2 : za, x1: x + 1.01, z1: up > 0 ? za + len : z + d / 2, y }); // each step runs on under the higher ones
    }
  }

  // the props: on the snow, firs, bare shrubs, dead trees in bud, a few rocks and shards; on the outcrops, brown rocks and pillars; on the border's earth, the striped trees and boulders, chips of snow; slabs on the pack ice
  const soil = (x, z) => {
    const c = cellAt(x, z);
    if (!inside(c) || road(c) || low(c) || ["ridge", "passage", "rampart"].includes(c.type)) return null;
    if (frozen(c)) return open(x, z) ? null : "floe";
    if (border(x, z)) return onTrail(x, z) ? null : "mud";
    return c.type === "rockc" ? "rock" : "snow";
  };
  kit.scatter(parts.props, soil, {
    snow: { fir: [0.004, 1.6], bareshrub: 0.008, budtree: [0.0025, 2], shard: [0.0012, 1.5], brownrock: 0.002, pebble: 0.006 },
    rock: { brownrock: [0.05, 0.8], pillar: [0.02, 0.8], pebble: 0.04, bareshrub: 0.01 },
    mud: { whites: 0.05, pebble: 0.04, stripeboulder: [0.005, 1.2], stripetree: [0.008, 2], bareshrub: 0.008, brownrock: 0.004 },
    floe: { iceslab: 0.006 },
  }, x0, z0, x1, z1);
  // the camp, on the plateau at the top of the stairs: a gantry over the road, a bunker, a hut, drums, crates, sandbags along the cliff
  const CAMP = [{ x0: 5.5, z0: -100.9, x1: 12.5, z1: -95.5 }, { x0: 12.4, z0: -94.6, x1: 15.6, z1: -91.4 }, { x0: -4.6, z0: -92.6, x1: -3.4, z1: -91.4 }, { x0: 3.4, z0: -92.6, x1: 4.6, z1: -91.4 }];
  const placed = [["gantry", 0, 0, -92, 1, 0], ["domehut", 14, 0, -93, 1, Math.PI + 0.6], ["hatch", 7.6, 0, -95.5, 1, Math.PI], ["drum", 4.8, 0, -94.6, 1, 0], ["drum", 5.5, 0, -95.3, 1, 1], ["drum", 4.6, 0, -95.6, 1, 2], ["crate", 13.2, 0, -99.6, 1, 0.3], ["crate", 13.5, 0, -98.4, 1, -0.2], ["crate", 4.5, 0, -98.5, 1, 0.8],
    ["sandbag", -5.4, 0, -90.4, 1, Math.PI], ["sandbag", 5.4, 0, -90.4, 1, Math.PI],
    ["landmark", GIANT.x, 0, GIANT.z, GIANT.s, Math.atan2(GIANT.x, GIANT.z)], ...[[-6, -62], [6.5, -58.5], [11, -66], [19.5, -58], [-7.5, -57.5]].map(([x, z], k) => ["stripetree", x, 0, z, 0.9 + hash(k, 95) * 0.3, k])];
  for (const c of box) if (c.x > 3 && c.x < 17 && c.z > -91 && c.z < -80 && c.level === 2 && at(c.i, c.j + 1)?.level === 1 && !road(at(c.i, c.j + 1)) && hash(c.i, 96) < 0.6) placed.push(["sandbag", c.x, 0, c.z + 0.5, 1, Math.PI]); // its outside to the drop
  parts.props = parts.props.filter(([, x, , z]) => !CAMP.some((b) => x > b.x0 - 1 && x < b.x1 + 1 && z > b.z0 - 1 && z < b.z1 + 1) && !placed.some((p) => Math.hypot(x - p[1], z - p[3]) < 2) && !(x > -4 && x < 4 && z > -94 && z < -90)); // nothing grows in the camp
  parts.props = parts.props.filter(([, x, , z]) => Math.hypot(x - GIANT.x, z - GIANT.z) > 9); // nothing at the giant's foot
  parts.props.push(...placed);
  const gy = floor(GIANT.x, GIANT.z), r = 0.5 * GIANT.s; // the giant is solid: a cross of two boxes in its bottom ball, out of reach on top
  if (inside(cellAt(GIANT.x, GIANT.z))) parts.solids.push({ x0: GIANT.x - r * 0.92, z0: GIANT.z - r * 0.4, x1: GIANT.x + r * 0.92, z1: GIANT.z + r * 0.4, y: gy + 30 }, { x0: GIANT.x - r * 0.4, z0: GIANT.z - r * 0.92, x1: GIANT.x + r * 0.4, z1: GIANT.z + r * 0.92, y: gy + 30 });
  const by = floor(9, -98); // the bunker: a concrete block dug into the plateau, its roof under snow, the round door to the road
  parts.blocks.push([kit.place(9, by + 1.3, -98.2, 6, 2.6, 5.4), CONCRETE], [kit.place(9, by + 2.72, -98.2, 6.5, 0.26, 5.9), shade(CONCRETE, -0.12)], [kit.place(9, by + 2.95, -98.3, 6.2, 0.24, 5.6), SNOW], [kit.place(10.8, by + 1.7, -95.48, 1.4, 0.18, 0.1), "#2E3040"]);
  parts.solids.push({ x0: 6, z0: -100.9, x1: 12, z1: -95.5, y: by + 3.1 }, ...CAMP.slice(1).map((b) => ({ ...b, y: by + 4.3 })));
  parts.props = parts.props.filter(([, x, , z]) => inside(cellAt(x, z)) && !cut(x, z));
  const climb = kit.climbs(parts, box, (c) => ["ground", "snowhigh"].includes(c.type), top, { earth: "#D8E0EA", wood: "#5A4034" }); // the side stairs, clear of what grows
  parts.props = parts.props.filter(([, x, , z]) => climb.clear(x, z));
  for (const p of parts.props) p[2] = floor(p[1], p[3]);
  parts.props.push(...hang.filter(([, x, , z]) => climb.clear(x, z)), ...climb.props);
  return { parts, floor, kind, open, floe: (x, z) => frozen(cellAt(x, z)) && !open(x, z) };
};
