// The new world's map, a mockup: a grid of 2 m cells, each with a zone, a type and a level (3 m each).
// Shared by the world (vignette.js, monde.html) and the room's map (plan-monde.js). Laid out in design units,
// then scaled by K: the map is 330 m a side.
export const K = 1.1, M = 2, HALF = 150 * K, N = Math.round((2 * HALF) / M), STOREY = 3;

export const hash = (i, j) => { let h = Math.imul(i, 374761393) + Math.imul(j, 668265263); h = Math.imul(h ^ (h >>> 13), 1274126177); return ((h ^ (h >>> 16)) >>> 0) / 4294967296; };
export const noise = (x, z, s) => {
  const fx = x / s + 100, fz = z / s + 100, i = Math.floor(fx), j = Math.floor(fz), u = fx - i, v = fz - j;
  const su = u * u * (3 - 2 * u), sv = v * v * (3 - 2 * v), a = hash(i, j), b = hash(i + 1, j), c = hash(i, j + 1), d = hash(i + 1, j + 1);
  return a + (b - a) * su + (c - a) * sv + (a - b - c + d) * su * sv;
};
export const PASS = 122; // the passages' row, |z| in design units, where both sides stand at level 3
const dist = (x, z, cx, cz) => Math.hypot(x - cx, z - cz);
// North is -z: cold north, desert east, campagne south, mountain west.
const zoneOf = (x, z) => (Math.max(Math.abs(x), Math.abs(z)) < 50 ? "centre" : Math.abs(z) >= Math.abs(x) ? (z < 0 ? "froid" : "campagne") : x < 0 ? "montagne" : "desert");
export const WATER = new Set(["canal", "shallow", "pond", "torrent", "falls", "lava", "ice", "icelake", "void", "sea"]);
// the countryside's coast, v in design units at u: the sea past it, the world's south edge; three coves, the line jagged as granite
export const shoreline = (u) => 143 - 8 * Math.exp(-(((u + 75) / 9) ** 2)) - 6 * Math.exp(-(((u - 78) / 8) ** 2)) - 5 * Math.exp(-(((u + 12) / 6) ** 2)) + 2 * Math.sin(u / 5.1) + (noise(u, 3, 4) - 0.5) * 3;
export const SOLID = new Set(["rampart", "ridge", "rock", "mesa", "house"]), WADE = new Set(["shallow", "pond", "canal", "torrent"]), WADING = 0.3; // the shallow water is waded through, slower, WADING under its surface

// ---- the grid; x and z below are in design units (the map 300 a side), c.x and c.z in metres
export const cells = [];
for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
  const X = (i + 0.5) * M - HALF, Z = (j + 0.5) * M - HALF, x = X / K, z = Z / K, d = Math.max(Math.abs(x), Math.abs(z)), zone = zoneOf(x, z);
  const c = { i, j, x: X, z: Z, u: x, v: z, d, zone, level: 0, type: "pave" };
  cells.push(c);
  if (zone === "campagne" && z > shoreline(x)) { Object.assign(c, { type: "sea", level: 0 }); continue; }
  if (d >= 144 && zone !== "campagne") { Object.assign(c, { type: "rampart", level: 5 }); continue; } // the countryside ends at its coast instead
  if (zone === "centre") {
    if (Math.abs(x) < 13 && Math.abs(z) < 13) c.type = "market";
    else if (d < 16 || (d >= 30 && d < 38) || d >= 46 || Math.abs(x) < 5 || Math.abs(z) < 5) c.type = "pave"; // streets round the market, the canal quays and the cliff
    else {
      const lx = (x + 150) % 14, lz = (z + 150) % 12, bx = Math.floor((x + 150) / 14), bz = Math.floor((z + 150) / 12);
      if (lx < 2 || lz < 2 || hash(bx, bz + 50) < 0.1) c.type = "pave"; // alleys of a cell or two, and a small square now and then
      else { // two to four houses side by side, each its own height: a cut across the block, often one along it too
        const cx = hash(bx, bz + 60) < 0.8 ? 6 + hash(bx, bz + 61) * 4 : 99, cz = hash(bx, bz + 62) < 0.5 ? 5.5 + hash(bx, bz + 63) * 3 : 99;
        Object.assign(c, { type: "house", block: `${bx},${bz},${Number(lx >= cx) + 2 * Number(lz >= cz)}` });
      }
    }
    if (d >= 32 && d < 36) Object.assign(c, { type: "canal", block: undefined });
    if ((x >= 28 && x < 32 && z < -36) || (z >= 28 && z < 32 && x > 36) || (x >= -32 && x < -28 && z > 36) || (z >= -32 && z < -28 && x < -36)) Object.assign(c, { type: d >= 46 ? "bridge" : "canal", block: undefined }); // bridged where the street at the territories' foot crosses
    continue;
  }
  const dd = d + (noise(x, z, 24) - 0.5) * 16;
  c.level = dd < 80 ? 1 : dd < 112 ? 2 : 3;
  c.type = "ground";
  // the ridge between two territories, crossed by one risky passage: the ridge swells into a shoulder of rock, higher, and a defile a cell wide runs straight through it, ~27 m, nowhere to hide
  const lens = Math.max(0, Math.min(1, 1 - (Math.abs((Math.abs(x) + Math.abs(z)) / 2 - PASS) - 6) / 10));
  if (Math.abs(Math.abs(x) - Math.abs(z)) < Math.max(4 + noise(x, z, 9) * 3, 12.5 * lens)) Object.assign(c, Math.abs(Math.abs(z) - PASS) < 0.9 ? { type: "passage", level: 3 } : { type: "ridge", level: 5 + Math.round(3 * lens) });
}
export const at = (i, j) => (i >= 0 && j >= 0 && i < N && j < N ? cells[j * N + i] : null);
export const cellAt = (x, z) => at(Math.floor((x + HALF) / M), Math.floor((z + HALF) / M));
const ground = (c) => c.type === "ground";

// ---- the town's ground, finer than the cells, in metres: their edges made wavy; the axis streets a winding path between earth beds; a bed in each small square; groves in the market
const path = (s) => -1 + 1.3 * Math.sin((s - 37) / 5.5);
const GROVES = [[-9, -9], [9, -9], [9, 9], [-9, 9]];
const inGrove = (x, z) => cellAt(x, z)?.type === "market" && GROVES.some(([gx, gz]) => Math.hypot(x - gx, z - gz) < 3 + noise(x + gx, z + gz, 2) * 1.6); // cover from a line of sight across the market
export const groundOf = (x, z) => {
  const c0 = cellAt(x, z);
  if (c0.zone !== "centre") return "out";
  if (c0.type === "canal" || c0.type === "bridge" || c0.type === "house") return c0.type === "canal" ? "water" : c0.type;
  const wx = x + (noise(x, z, 2.5) - 0.5) * 1.4, wz = z + (noise(z + 40, x, 2.5) - 0.5) * 1.4, c = cellAt(wx, wz);
  if (c.type === "market") return inGrove(wx, wz) ? "earth" : "market";
  if (c.type === "house" || [[0.6, 0], [-0.6, 0], [0, 0.6], [0, -0.6]].some(([a, b]) => cellAt(wx + a, wz + b).type === "house")) return "skirt";
  if (c.d < 16 || (c.d >= 29.5 && c.d < 38.5) || c.d >= 46) return "pave"; // the ring street, the quays, the street at the territories' foot
  const u = wx / K, v = wz / K;
  if (Math.abs(u) < 5 || Math.abs(v) < 5) { const [s, a] = Math.abs(u) < 5 ? [Math.abs(wz), wx] : [Math.abs(wx), wz]; return Math.abs(a - path(s)) < 2.4 ? "pave" : "earth"; }
  const lx = (u + 150) % 14, lz = (v + 150) % 12;
  return lx > 3.5 && lx < 12.5 && lz > 3.5 && lz < 10.5 ? "earth" : "pave";
};

// ---- territories
// the cold's crevasse: a wandering crack, wider and narrower, tapering at its ends, two side cracks off it; the bridge where it keeps its width
const crack = (x) => -98 + 4 * Math.sin(x / 7) + 1.5 * Math.sin(x / 2.6 + 1) + (noise(x, 0, 6) - 0.5) * 2.5;
const crevasse = (x, z) => {
  if (x <= -72 || x >= -10) return false;
  const w = Math.abs(x + 36) < 3 ? 2.2 : 1.1 + (0.1 + noise(x, 7, 5) * 1.8) * Math.min(1, (x + 72) / 10, (-10 - x) / 10); // never thinner than a cell: no hole cut off at the tips
  return Math.abs(z - crack(x)) < w || [[-56, -63, 10], [-22, -15, -10]].some(([ax, bx, dz]) => {
    const az = crack(ax), dx = bx - ax, t = Math.max(0, Math.min(1, ((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz)));
    return t < 0.85 && Math.hypot(x - ax - dx * t, z - az - dz * t) < 1.1 + 0.9 * (1 - t);
  });
};
for (const c of cells) {
  const { u: x, v: z, zone } = c;
  if (!ground(c)) continue;
  if (zone === "froid") {
    if (c.level === 3) c.type = "snowhigh";
    if (noise(x, z, 11) > 0.82) c.type = "rockc";
    if (dist(x, z, -50, -122) < 13 + noise(x, z, 6) * 4) c.type = "icelake";
    if (z < -50 && Math.abs(x - (30 + 10 * Math.sin((z + 50) / 16))) < 4) c.type = "ice";
    if (crevasse(x, z)) c.type = Math.abs(x + 36) < 2 ? "bridge" : "void";
  }
  if (zone === "montagne") {
    if (c.level === 3 && noise(x, z, 14) > 0.55) c.type = "rockm";
    for (const [px, pz, r] of [[-120, -62, 9], [-100, 70, 8], [-130, -12, 7], [-82, -55, 6]]) if (dist(x, z, px, pz) < r + noise(x, z, 5) * 4) Object.assign(c, { type: "rock", level: 5 });
    if (x < -78 && Math.abs(z - (25 + 10 * Math.sin(x / 18))) < 3) c.type = Math.abs(x + 120) < 2 || Math.abs(x + 100) < 2 ? "bridge" : "torrent";
    if (dist(x, z, -72, 25 + 10 * Math.sin(-78 / 18)) < 8 + noise(x, z, 4) * 5) c.type = "void";
    if (x < -50 && Math.abs(z - (-30 + 6 * Math.sin((x + 50) / 14))) < 2.5) c.type = "shallow";
  }
  if (zone === "desert") {
    if (noise(x, z, 10) > 0.78) c.type = "earth";
    for (const [px, pz, r] of [[122, -96, 12], [96, 78, 10], [70, -40, 6]]) if (dist(x, z, px, pz) < r + noise(x, z, 6) * 3) Object.assign(c, { type: "mesa", level: 4 });
    if (x > 56 && Math.abs(z - (15 + 14 * Math.sin((x - 50) / 20))) < 3) c.type = Math.abs(x - 80) < 2 || Math.abs(x - 124) < 2 ? "bridge" : "lava";
    if (dist(x, z, 108, -52) < 9 + noise(x, z, 5) * 3) c.type = "lava";
  }
  if (zone === "campagne") {
    if (noise(x, z, 12) > 0.6 && z < shoreline(x) - 9) c.type = "wood"; // no wood on the windswept coast
    if (dist(x, z, -38, 106) < 16 + noise(x, z, 7) * 5) Object.assign(c, { type: "pond", level: Math.min(c.level, 2) }); // flat, sunk into the higher terrace it reaches
    if (dist(x, z, -38, 107) < 0.9) c.type = "ground"; // the islet in its middle: one cell, room for the bonus waded to
    if (z > 50 && z < 92 && Math.abs(x - (-30 + 4 * Math.sin((z - 50) / 10))) < 2.5) c.type = "shallow"; // the brook down to the pond
    if (z > 92 && z < shoreline(x) - 7 && Math.abs(x - (32 + 10 * Math.sin((z - 144) / 15))) < 3) c.type = Math.abs(z - 128) < 2 || Math.abs(z - 108) < 2 ? "bridge" : "torrent";
    if (dist(x, z, 32 + 10 * Math.sin((92 - 144) / 15), 86) < 8 + noise(x, z, 4) * 5) c.type = "void";
  }
}
// roads on the axes, from the market to the ramparts: bridges over water, stairs where the level changes
for (const c of cells) {
  if (!(Math.abs(c.u) < 3 || Math.abs(c.v) < 3) || c.type === "rampart" || c.type === "sea" || (c.zone === "centre" && c.type !== "canal")) continue;
  if (WATER.has(c.type)) { c.type = "bridge"; continue; }
  if (c.zone === "centre") continue;
  c.type = "path"; if (c.level > 3) c.level = 3;
}
for (const c of cells) if (c.type === "path") {
  const out = Math.abs(c.u) < 3 ? [0, Math.sign(c.z)] : [Math.sign(c.x), 0];
  const n = at(c.i + out[0], c.j + out[1]), p = at(c.i - out[0], c.j - out[1]);
  if ((n && n.level !== c.level && n.d < 144 && n.type !== "sea") || (p && p.level !== c.level) || c.d < 55) c.type = "stairs"; // leaving the centre, three cells of steps down to its street
}
// waterfalls: where running water meets a gorge, it falls in foam
for (const c of cells) if (c.type === "torrent" && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => at(c.i + a, c.j + b)?.type === "void")) c.type = "falls";

// the town's houses, one per block: its bounds in metres
export const blocks = {};
for (const c of cells) if (c.block) {
  const b = (blocks[c.block] ??= { x0: c.x, z0: c.z, x1: c.x, z1: c.z });
  b.x0 = Math.min(b.x0, c.x); b.z0 = Math.min(b.z0, c.z); b.x1 = Math.max(b.x1, c.x); b.z1 = Math.max(b.z1, c.z);
}
for (const b of Object.values(blocks)) Object.assign(b, { x0: b.x0 - M / 2, z0: b.z0 - M / 2, x1: b.x1 + M / 2, z1: b.z1 + M / 2 });

// ---- colours
export const COL = {
  centre: { pave: "#CFC8BA", market: "#E6DCC4", canal: "#5DBFB5", bridge: "#B08A5A", house: "#C8643C" },
  froid: { ground: "#E6ECF1", snowhigh: "#F6F8FA", rockc: "#8C7B70", ice: "#BFE3EE", icelake: "#A3D2E3", void: "#1B1F33", bridge: "#A9C9D6", path: "#D6CCC4", stairs: "#B9AEA6" },
  montagne: { ground: "#8A9A3A", rockm: "#8E98A8", rock: "#6F7684", torrent: "#24406E", void: "#1B1F33", shallow: "#5DBFB5", bridge: "#9A6A44", path: "#B89A6A", stairs: "#977C52" },
  desert: { ground: "#F0C878", earth: "#C08A5A", mesa: "#9A5238", lava: "#F05A28", bridge: "#9A8F80", path: "#E6B470", stairs: "#C99A5A" },
  campagne: { sea: "#2F8FB0", ground: "#A8C048", wood: "#5E8A2E", pond: "#4FB89A", shallow: "#5DBFB5", torrent: "#24406E", void: "#1B1F33", bridge: "#9A6A44", path: "#C9A86A", stairs: "#A8884E" },
  any: { rampart: "#6E5A8A", ridge: "#7A6A62", passage: "#B8A48C", falls: "#EEF5F8" },
};
export const shade = (hex, k) => { const n = parseInt(hex.slice(1), 16), f = (v) => Math.round(Math.min(255, Math.max(0, k > 0 ? v + (255 - v) * k : v * (1 + k)))); return "#" + [n >> 16, (n >> 8) & 255, n & 255].map(f).map((v) => v.toString(16).padStart(2, "0")).join(""); };
const LIT = new Set(["ground", "snowhigh", "rockm", "wood", "earth", "path", "pave"]);
export const colourOf = (c) => {
  const base = COL[c.zone][c.type] ?? COL.any[c.type] ?? "#FF00FF";
  return LIT.has(c.type) ? shade(base, (c.level - 1.5) * 0.05) : base;
};

export const walkable = (c) => c && (!WATER.has(c.type) || WADE.has(c.type)) && !SOLID.has(c.type);
// the nearest cell a body can stand on, so a marker never lands in the lava or on a roof
export const standOn = (x, z) => { for (let r = 0; r < 20; r += 2) for (let a = 0; a < 16; a++) { const c = cellAt(x + r * Math.cos(a * Math.PI / 8), z + r * Math.sin(a * Math.PI / 8)); if (walkable(c)) return [c.x, c.z]; } throw new Error(`no ground near ${x},${z}`); };

// the town: a roof colour per block, the market's stalls under coloured awnings
export const ROOFS = ["#C8643C", "#B9583A", "#D2784A", "#C8643C", "#A8503A", "#D2784A", "#6E5A8A", "#2F8F8A"];
export const roofOf = (bx, bz) => ROOFS[Math.floor(hash(bx, bz) * ROOFS.length)];
export const STALLS = [[-4.5, -11.3], [4.5, -11.3], [11.3, -4.5], [11.3, 4.5], [4.5, 11.3], [-4.5, 11.3], [-11.3, 4.5], [-11.3, -4.5]].map(([x, z]) => [x * K, z * K]);
export const AWNINGS = ["#E89AA0", "#2F8F8A", "#E0B050", "#6E5A8A", "#C8643C", "#3E5A8A"];

// ---- what stands at fixed spots, in metres
const s = (list) => list.map(([x, z]) => standOn(x * K, z * K));
export const SPAWNS = {
  centre: s([[-24, -24], [24, -24], [24, 24], [-24, 24], [0, 42]]),
  froid: s([[-30, -70], [55, -80], [-80, -110], [-10, -130], [70, -125]]),
  montagne: s([[-70, -15], [-90, 40], [-115, 85], [-110, -35], [-135, 5]]),
  desert: s([[70, 5], [90, -30], [130, 40], [115, -70], [130, -10]]),
  campagne: s([[20, 70], [-65, 85], [60, 115], [-10, 130], [-90, 125]]),
};
// the map's ground seen from above, a square picture from (x0, z0), x1 - x0 a side, ROUND pixels a 2 m cell: the game's maps, the room's and the full map page
export const mapPicture = (x0 = -HALF, z0 = -HALF, x1 = HALF, ROUND = 8) => {
  const lay = document.createElement("canvas"), side = Math.round((x1 - x0) / 2), round = document.createElement("canvas");
  lay.width = lay.height = side;
  { const g = lay.getContext("2d"); for (let i = 0; i < side; i++) for (let j = 0; j < side; j++) { const c = cellAt(x0 + (i + 0.5) * 2, z0 + (j + 0.5) * 2); if (c) { g.fillStyle = colourOf(c); g.fillRect(i, j, 1, 1); } } }
  // smooth (user 02/12: « en mode lissé, on dirait que c'est pixelisé, pas besoin d'être précis, des arrondis et des approximations »): each pixel weighs the cells within 1.8 cells of it
  // (a cone), the heaviest colour wins and, near the tie with the next one, the two blend: round blobs with soft edges, no cell's square showing; a one-cell path still holds
  round.width = round.height = side * ROUND;
  const src = lay.getContext("2d").getImageData(0, 0, side, side).data, n = side * ROUND, out = new ImageData(n, n), px = out.data, R = 1.8, E = 2, P = side + 2 * E;
  const ids = new Int32Array(P * P); // each cell's colour, the border cells repeated E deep (no clamping in the loops)
  for (let j = 0; j < P; j++) for (let i = 0; i < P; i++) { const o = (Math.max(0, Math.min(side - 1, j - E)) * side + Math.max(0, Math.min(side - 1, i - E))) * 4; ids[j * P + i] = src[o + 3] ? (src[o] << 16) | (src[o + 1] << 8) | src[o + 2] : -1; }
  const id = (i, j) => ids[(j + E) * P + i + E], flat = new Uint8Array(side * side); // flat: the cells round it (E) all its colour, its pixels need no weighing
  for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) { const c = id(i, j); let same = 1; for (let b = -E; b <= E && same; b++) for (let a = -E; a <= E; a++) if (id(i + a, j + b) !== c) { same = 0; break; } flat[j * side + i] = same; }
  const put = (o, c, w) => { if (c < 0) return; px[o] += (c >> 16) * w; px[o + 1] += ((c >> 8) & 255) * w; px[o + 2] += (c & 255) * w; px[o + 3] += 255 * w; };
  const cs = new Int32Array(25), vs = new Float32Array(25);
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const fx = (x + 0.5) / ROUND - 0.5, fy = (y + 0.5) / ROUND - 0.5, i0 = Math.min(side - 1, Math.max(0, Math.round(fx))), j0 = Math.min(side - 1, Math.max(0, Math.round(fy))), o = (y * n + x) * 4;
    if (flat[j0 * side + i0]) { put(o, id(i0, j0), 1); continue; }
    let m = 0, sum = 0;
    for (let j = j0 - E; j <= j0 + E; j++) for (let i = i0 - E; i <= i0 + E; i++) {
      const d2 = (i - fx) ** 2 + (j - fy) ** 2; if (d2 >= R * R) continue;
      const w = 1 - Math.sqrt(d2) / R, c = id(i, j); sum += w;
      let k = 0; while (k < m && cs[k] !== c) k++;
      if (k === m) { cs[m] = c; vs[m++] = w; } else vs[k] += w;
    }
    let a = 0, b = -1;
    for (let k = 1; k < m; k++) if (vs[k] > vs[a]) { b = a; a = k; } else if (b < 0 || vs[k] > vs[b]) b = k;
    const t = b < 0 ? 1 : Math.min(1, 0.5 + (0.5 * (vs[a] - vs[b])) / (0.12 * sum)); // the edge: the two colours mixed over about a quarter of a cell
    put(o, cs[a], t); if (b >= 0) put(o, cs[b], 1 - t);
  }
  round.getContext("2d").putImageData(out, 0, 0);
  return round;
};
// where each species stands at the start of a game: its home's first or second spawn, in the order of SPECIES (both of a home)
// the regions' names as shown (user 02/12: « fun et inventé comme un nom fantaisiste mais ça doit "sonner" froid chaud montagne », « le centre aussi »), with their article; the code's keys (froid, card.home « Froid »…) stay
export const NOMS = { froid: ["Grelotte", "la"], desert: ["Sablazar", "le"], montagne: ["Rocabrupt", "le"], campagne: ["Verdouille", "la"], centre: ["Tohubourg", ""] };
const ART = { la: { le: "la ", du: "de la ", au: "à la " }, le: { le: "le ", du: "du ", au: "au " }, les: { le: "les ", du: "des ", au: "aux " }, "": { le: "", du: "de ", au: "à " } }; // "": a town's name, no article
export const nom = (zone, f) => { const [n, a] = NOMS[zone]; return f ? ART[a][f] + n : n; }; // f: "le" (la Grelotte), "du" (de la Grelotte), "au" (à la Grelotte), none (Grelotte)
export const HOME = { Froid: "froid", Désert: "desert", Montagne: "montagne", Campagne: "campagne" };
export const startOf = (card, cards) => { const [x, z] = SPAWNS[HOME[card.home]][cards.filter((c) => c.home === card.home).indexOf(card)]; return { x, z }; };
// the four monuments, each with its capture ring (vignette.js) and the spot of its monster
// the regions' names on a whole-map view, clear of the monuments, the events and the start points
export const SPOT = { froid: [55, -150], desert: [140, 85], montagne: [-138, 40], campagne: [-55, 150], centre: [0, -20] };
export const MONUMENTS = [
  { zone: "froid", name: "Le Géant de neige", x: 7, z: -127, home: [14, -134] },
  { zone: "desert", name: "La Tour", x: 128, z: -13, home: [134, -15] },
  { zone: "montagne", name: "Le Pic", x: -130, z: -18, home: [-143, -14] },
  { zone: "campagne", name: "Le Grand Arbre", x: -14, z: 125, home: [-14, 132] },
];
export const ITEMS = s([[-40, 0], [40, 10], [10, -40], [-12, 40], [0, -95], [40, -105], [-95, -125], [-60, 20], [-125, -40], [-80, 100], [60, -25], [100, 40], [138, -60], [-15, 95], [50, 85], [-110, 105], [-38, 107]]); // the last on the pond's islet
export const BOOSTERS = s([[40, -132], [-132, 50], [132, 70], [-60, 136]]);
// the jump pads, in metres: where it stands, then where it throws, each onto flat ground 3 to 9 m higher and 5 to 16 m off: a roof or a terrace of the town, a mesa's top (reached by its pad only), the next ledge up the mountain; landing 1.6 m clear of any edge and any prop, found by a search over the built world
export const PADS = [[-52, 12, -46, 26], [46, -2, 42, 11], [2, 50, -13, 45], [0, -38, 13, -29], [-122, -90, -126, -84], [118, -106, 124, -114], [-124, 114, -134, 113], [120, 102, 114, 93], [104, 70, 103, 80], [76, -34, 75, -44]];
export const RAFTS = [[34, -18], [-34, 16], [-42, 104]].map(([x, z]) => [x * K, z * K]);
export const GATES = [[0, -50], [50, 0], [0, 50], [-50, 0]].map(([x, z]) => [x * K, z * K]);
export const EVENTS = [["Éboulement", -112, -62, 26], ["Avalanche", -20, -128, 22], ["Crue de lave", 100, 18, 30], ["Crue du fleuve", 30, 118, 26], ["Pont qui s'effondre", 34, 0, 10]].map(([n, x, z, r]) => [n, x * K, z * K, r * K]);
// the borders: within 30 m of a ridge, the neighbour's soil in patches, fewer the farther from it: snow gaining on the mountain, sand eating the grass
const SOIL = { froid: "snow", desert: "sand", montagne: "grass", campagne: "meadow" };
export const spill = (x, z) => {
  const d = Math.abs(Math.abs(x) - Math.abs(z)) / Math.SQRT2, other = d < 30 && cellAt(Math.sign(x) * Math.abs(z), Math.sign(z) * Math.abs(x))?.zone; // the point mirrored over the diagonal: the neighbour's side
  return SOIL[other] && noise(x, z, 5) > 0.4 + (d - 8) / 30 ? SOIL[other] : null;
};
export const PASSAGES = [["Tunnel", -PASS, -PASS], ["Défilé", PASS, -PASS], ["Tunnel", PASS, PASS], ["Corniche", -PASS, PASS]].map(([n, x, z]) => [n, x * K, z * K]);
