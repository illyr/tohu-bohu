// The centre's town as the kit builds it, inside a box: shown by vignette.js.
// Meshes of their own go into scene (houses, roof bridges, ropes, stalls, the god's bed); the rest into parts, for kit.build or the plan.
import * as THREE from "three";
import { AWNINGS, EVENTS, STALLS, at, cellAt, cells, groundOf } from "./carte.js";
import * as kit from "./kit.js";

export const SALT = 50; // the houses' draw, picked so the vignette's corner shows every variant: arched stairs, a stair round a corner, ivy, the three window families
export const wood = (x, z) => { const k = groundOf(x, z); return k === "earth" && cellAt(x, z).type === "market" ? "grove" : k; }; // the market's groves: earth, planted thicker

export const town = (scene, x0, z0, x1, z1) => {
  const inside = (c) => c.x > x0 && c.x < x1 && c.z > z0 && c.z < z1, within = (x, z) => x > x0 && x < x1 && z > z0 && z < z1;
  const parts = { props: [], stones: [], blocks: [], solids: [], keep: [] };
  kit.kerbs(parts.stones, (x, z) => groundOf(x, z) !== "earth", x0, z0, x1, z1);
  kit.scatter(parts.props, wood, {
    grove: { tuft: 0.15, shrub: [0.05, 0.7], bush: [0.06, 0.5], tree: [0.06, 0.9], pine: [0.04, 0.9], agave: [0.02, 0.8] }, // shrubs as high as a man, to hide behind
    earth: { tuft: 0.2, pebble: 0.06, rock: [0.012, 0.8], bush: [0.02, 0.6], agave: [0.006, 1], tree: [0.035, 1.1], pine: [0.012, 1.1], log: [0.004, 1.5] },
    pave: { pebble: 0.008, slab: 0.02 },
    skirt: { pebble: 0.01 },
  }, x0, z0, x1, z1);
  // the canals: coping along the quays, a rope fence inside it, the road bridges' parapets; the bridges' decks, one a crossing, and lamps at their ends
  const ropes = [], decks = new Map(), key = (c) => `${Math.round(c.x / 30)},${Math.round(c.z / 30)}`;
  const [, ex, ez] = EVENTS.find(([n]) => n === "Pont qui s'effondre"), weak = key(cells.filter((c) => inside(c) && c.type === "bridge").sort((p, q) => Math.hypot(p.x - ex, p.z - ez) - Math.hypot(q.x - ex, q.z - ez))[0] ?? { x: 1e4, z: 1e4 }), fall = []; // the bridge that falls (vignette.js), its parapets apart
  for (const c of cells) if (inside(c) && c.type !== "canal") kit.DIRS.forEach(([a, b], k) => {
    const n = at(c.i + a, c.j + b);
    if (n?.type !== "canal") return;
    const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a], p = [ex - px, ez - pz], q = [ex + px, ez + pz];
    if (c.type === "bridge") { kit.edging(key(c) === weak ? fall : parts.stones, p, q, { y: 0.06, h: 0.55, w: 0.34, out: [-a * 0.2, -b * 0.2], seed: c.i * 31 + k }); return; }
    kit.edging(parts.stones, p, q, { y: -0.08, h: 0.28, w: 0.55, out: [a * 0.12, b * 0.12], seed: c.i * 17 + c.j + k });
    ropes.push([p, q].map(([x, z]) => [x - a * 0.4, z - b * 0.4]));
  });
  kit.fence(scene, parts.props, ropes);
  for (const c of cells) if (inside(c) && c.type === "bridge") { const k = key(c), d = decks.get(k) ?? { x0: 99, z0: 99, x1: -99, z1: -99, cells: [] }; decks.set(k, { x0: Math.min(d.x0, c.x - 1), z0: Math.min(d.z0, c.z - 1), x1: Math.max(d.x1, c.x + 1), z1: Math.max(d.z1, c.z + 1), cells: [...d.cells, c], ...(k === weak && { stones: fall }) }); }
  for (const { x0, z0, x1, z1 } of decks.values()) {
    const ends = z1 - z0 > x1 - x0 ? [[x0 + 0.3, z0 - 0.5], [x1 - 0.3, z0 - 0.5], [x0 + 0.3, z1 + 0.5], [x1 - 0.3, z1 + 0.5]] : [[x0 - 0.5, z0 + 0.3], [x0 - 0.5, z1 - 0.3], [x1 + 0.5, z0 + 0.3], [x1 + 0.5, z1 - 0.3]];
    for (const [x, z] of ends) parts.props.push(["lamp", x, 0, z, 1, 0]);
  }
  // the houses, their stairs and roof bridges
  const { rects, bridges } = kit.layout(inside, SALT);
  for (const b of bridges) kit.span(scene, b.p, b.q, b.ra, b.rb, parts, b.A.o.seed);
  for (const x of rects) kit.house(scene, x.r, x.o, parts);
  // the market: the god's bed, the stalls facing out, the same edge on its four sides (benches facing in by the axis street, lamps at the corners)
  if (within(0, 0)) kit.dais(scene, parts);
  STALLS.forEach(([x, z], k) => within(x, z) && kit.stall(scene, x, z, Math.abs(x) > Math.abs(z) ? Math.sign(x) * Math.PI / 2 : z > 0 ? 0 : Math.PI, AWNINGS[k % AWNINGS.length]));
  for (let q = 0; q < 4; q++) {
    const turn = ([x, z]) => [[x, z], [-z, x], [-x, -z], [z, -x]][q];
    for (const x of [-8.5, 8.5]) { const [px, pz] = turn([x, 13.4]); parts.props.push(["bench", px, 0, pz, 1, (q * Math.PI) / 2]); }
    const [lx, lz] = turn([13.6, 13.6]); parts.props.push(["lamp", lx, 0, lz, 1, 0]);
  }
  // the south street's furniture, placed by hand for the vignette
  for (const [x, z] of [[-13, 34], [13, 34], [-13, 40.6], [13, 40.6]]) parts.props.push(["lamp", x, 0, z, 1, 0]);
  parts.props.push(["cart", 3.6, 0, 27, 1, 0.7], ["sign", 3.4, 0, 22.2, 1, -0.2], ["barrel", -16.6, 0, 16.6, 0.9, 1], ["barrel", 16.6, 0, 16.6, 0.9, 2]);
  parts.props = parts.props.filter(([, x, y, z]) => within(x, z) && (y > 0 || (cellAt(x, z).type !== "house" && !parts.keep.some((b) => x > b.x0 && x < b.x1 && z > b.z0 && z < b.z1)))); // nothing on the ground in the stairs' way, nor in a house
  return { parts, rects, bridges, decks };
};
