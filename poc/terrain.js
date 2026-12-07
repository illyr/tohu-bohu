// A piece of countryside shared by the two POCs (voxel.html, ambiance.html): its heights, its colours, the light of the hour baked in as Outcast did.
// Isolated from the game: nothing in maquettes/ imports it, and it imports nothing from there. The map wraps round (512 m a side), so one can fly on for ever.
export const N = 512, M = N - 1, WATER = 6;

const hash = (i, j, s) => { let h = (Math.imul(i, 374761393) + Math.imul(j, 668265263) + Math.imul(s, 982451653)) | 0; h = Math.imul(h ^ (h >>> 13), 1274126177); h ^= h >>> 16; return (h >>> 0) / 4294967296; };
const mod = (a, p) => ((a % p) + p) % p;
const smooth = (t) => t * t * (3 - 2 * t);
const noise = (x, y, p, s) => { const i = Math.floor(x), j = Math.floor(y), u = smooth(x - i), v = smooth(y - j), a = hash(mod(i, p), mod(j, p), s), b = hash(mod(i + 1, p), mod(j, p), s), c = hash(mod(i, p), mod(j + 1, p), s), d = hash(mod(i + 1, p), mod(j + 1, p), s); return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; };
// fractal noise that wraps at N: cell must divide N
export const fbm = (x, y, cell, oct, s = 1) => { let t = 0, a = 0.5, n = 0; for (let k = 0; k < oct; k++) { const c = cell / 2 ** k; t += a * noise(x / c, y / c, Math.round(N / c), s + k); n += a; a *= 0.5; } return t / n; };
const sstep = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const mix = (a, b, t) => a + (b - a) * t;
const wrapD = (d) => { d = Math.abs(d) % N; return Math.min(d, N - d); };
const C = (hex) => [((hex >> 16) & 255) / 255, ((hex >> 8) & 255) / 255, (hex & 255) / 255];

export const riverZ = (x) => 256 + 46 * Math.sin((2 * Math.PI * x) / N) + 18 * Math.sin((6 * Math.PI * x) / N + 1.3);
const pathZ = (x) => riverZ(x) + 46 + 9 * Math.sin(x / 23);
const POND = { x: 392, z: 112, r: 26 };
export const FIRE = { x: 236, z: pathZ(236) + 10, y: 0 };

export const ground = new Float32Array(N * N), height = new Float32Array(N * N), albedo = new Float32Array(N * N * 3), kind = new Uint8Array(N * N), trees = [];
const K = { meadow: 0, wheat: 1, plough: 2, crop: 3, wood: 4, sand: 5, bed: 6, rock: 7, path: 8, tree: 9, hedge: 10, ring: 11 };
const bilinear = (map, x, z) => { const xi = Math.floor(x), zi = Math.floor(z), fx = x - xi, fz = z - zi, x0 = xi & M, x1 = (xi + 1) & M, z0 = (zi & M) * N, z1 = ((zi + 1) & M) * N, a = map[z0 + x0], b = map[z0 + x1], c = map[z1 + x0], d = map[z1 + x1]; return a + (b - a) * fx + (c - a) * fz + (a - b - c + d) * fx * fz; };
export const groundAt = (x, z) => bilinear(ground, x, z), heightAt = (x, z) => bilinear(height, x, z);

// the ground: rolling hills, a river along x, a pond, a dirt path
const onPath = new Uint8Array(N * N);
for (let z = 0; z < N; z++) for (let x = 0; x < N; x++) {
  const o = z * N + x, hill = fbm(x, z, 128, 5, 3), bump = fbm(x, z, 32, 3, 9);
  let h = 9 + 36 * sstep(0.36, 0.8, hill) + 4 * (bump - 0.5);
  h = mix(WATER - 2.4, h, Math.pow(sstep(3, 75, wrapD(z - riverZ(x))), 0.75));
  h = mix(WATER - 2, h, sstep(POND.r * 0.45, POND.r * 1.7, Math.hypot(wrapD(x - POND.x), wrapD(z - POND.z))));
  const dp = wrapD(z - pathZ(x));
  if (dp < 2.2 && h > WATER + 0.5) { h -= 0.35 * (1 - dp / 2.2); onPath[o] = 1; }
  ground[o] = h;
}
// the camp: a flat round where the fire burns
FIRE.y = groundAt(FIRE.x, FIRE.z);
for (let dz = -8; dz <= 8; dz++) for (let dx = -8; dx <= 8; dx++) { const d = Math.hypot(dx, dz), o = ((Math.round(FIRE.z) + dz) & M) * N + ((Math.round(FIRE.x) + dx) & M); ground[o] = mix(FIRE.y, ground[o], sstep(4.5, 8, d)); }

// what grows where: fields in warped squares of 64 m with hedges round them, woods, meadows on the slopes, rock where it is steep
const angle = new Float32Array(N * N);
for (let z = 0; z < N; z++) for (let x = 0; x < N; x++) {
  const o = z * N + x, h = ground[o], slope = Math.hypot(ground[z * N + ((x + 1) & M)] - ground[z * N + ((x - 1) & M)], ground[((z + 1) & M) * N + x] - ground[((z - 1) & M) * N + x]) / 2;
  let k;
  if (h < WATER) k = K.bed;
  else if (h < WATER + 0.7) k = K.sand;
  else if (onPath[o]) k = K.path;
  else if (slope > 0.9) k = K.rock;
  else if (h > 34 || slope > 0.45) k = K.meadow;
  else {
    const wx = x + 22 * (fbm(x, z, 64, 2, 21) - 0.5), wz = z + 22 * (fbm(x, z, 64, 2, 23) - 0.5), ci = Math.floor(wx / 64), cj = Math.floor(wz / 64), u = wx / 64 - ci, v = wz / 64 - cj, edge = Math.min(u, 1 - u, v, 1 - v) * 64, r = hash(ci & 7, cj & 7, 31);
    angle[o] = hash(ci & 7, cj & 7, 37) * Math.PI;
    k = edge < 2.2 ? K.hedge : r < 0.3 ? K.meadow : r < 0.48 ? K.wheat : r < 0.62 ? K.plough : r < 0.76 ? K.crop : K.wood;
  }
  if (Math.hypot(wrapD(x - FIRE.x), wrapD(z - FIRE.z)) < 8) k = K.meadow;
  kind[o] = k;
}
const PAINT = { meadow: [C(0x5d8c33), C(0x88ae46)], wheat: [C(0xc4a046), C(0xe2c86c)], plough: [C(0x5e4430), C(0x8a6a48)], crop: [C(0x467e2e), C(0x6aa23e)], wood: [C(0x3e5e24), C(0x557a2e)], hedge: [C(0x3f6a26), C(0x4f7a2c)], sand: [C(0xbfae80), C(0xd4c69a)], bed: [C(0x4f5844), C(0x666a52)], rock: [C(0x77726a), C(0xa09a8e)], path: [C(0xa88e62), C(0xc4aa7a)] };
const NAMES = Object.fromEntries(Object.entries(K).map(([n, k]) => [k, n])), FLOWERS = [C(0xf4f0dc), C(0xf0d040), C(0xb890e0)], DRY = C(0xa4aa58);
const paint = (o, rgb) => { albedo[o * 3] = rgb[0]; albedo[o * 3 + 1] = rgb[1]; albedo[o * 3 + 2] = rgb[2]; };
for (let z = 0; z < N; z++) for (let x = 0; x < N; x++) {
  const o = z * N + x, k = kind[o], [a, b] = PAINT[NAMES[k]], n = fbm(x, z, 16, 2, 51), a0 = angle[o], stripe = 0.5 + 0.5 * Math.sin((x * Math.cos(a0) + z * Math.sin(a0)) * 1.9);
  const t = k === K.wheat ? stripe * 0.6 + n * 0.4 : k === K.plough || k === K.crop ? stripe * 0.7 + n * 0.3 : n;
  let rgb = [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
  if (k === K.meadow) { const dry = sstep(24, 42, ground[o]) * 0.6; rgb = rgb.map((c, i) => mix(c, DRY[i], dry)); if (hash(x, z, 53) < 0.012) rgb = FLOWERS[Math.floor(hash(x, z, 57) * 3)]; }
  paint(o, rgb);
}
// the fire's stones and ashes
for (let dz = -3; dz <= 3; dz++) for (let dx = -3; dx <= 3; dx++) { const d = Math.hypot(dx, dz), o = ((Math.round(FIRE.z) + dz) & M) * N + ((Math.round(FIRE.x) + dx) & M); if (d < 1.4) { paint(o, C(0x2c2622)); kind[o] = K.ring; } else if (d < 2.2) { const v = 0.45 + hash(dx + 9, dz + 9, 87) * 0.2; paint(o, [v, v * 0.97, v * 0.92]); kind[o] = K.ring; } }

// the trees: dense in the woods, in rows along the hedges, a few alone in the meadows; in the height map each is a dome on a short wall, as Outcast's were
for (let j = 0; j < N; j += 6) for (let i = 0; i < N; i += 6) {
  const x = i + hash(i, j, 61) * 6, z = j + hash(i, j, 63) * 6, k = kind[(Math.floor(z) & M) * N + (Math.floor(x) & M)], p = hash(i, j, 67);
  const chance = k === K.wood ? 0.85 : k === K.hedge ? 0.9 : k === K.meadow ? 0.025 : 0;
  if (p >= chance || Math.hypot(wrapD(x - FIRE.x), wrapD(z - FIRE.z)) < 16) continue;
  const big = k === K.wood ? 1 : k === K.hedge ? 0.6 : 0.85;
  trees.push({ x, z, r: (2.2 + hash(i, j, 71) * 2) * big + 0.6, t: (5 + hash(i, j, 73) * 4) * big + 1.5, tint: hash(i, j, 79) });
}
height.set(ground);
const LEAF = [C(0x2c521e), C(0x4d7d2a)];
for (const tr of trees) {
  const g = groundAt(tr.x, tr.z), R = Math.ceil(tr.r);
  for (let dz = -R; dz <= R; dz++) for (let dx = -R; dx <= R; dx++) {
    const px = Math.floor(tr.x) + dx, pz = Math.floor(tr.z) + dz, q = Math.hypot(px + 0.5 - tr.x, pz + 0.5 - tr.z) / tr.r;
    if (q >= 1) continue;
    const o = (pz & M) * N + (px & M), top = g + tr.t * (0.4 + 0.6 * Math.sqrt(1 - q * q));
    if (top <= height[o]) continue;
    height[o] = top; kind[o] = K.tree;
    const v = 0.9 + hash(px, pz, 83) * 0.2; paint(o, LEAF[0].map((c, i) => mix(c, LEAF[1][i], tr.tint) * v));
  }
}

// the light of an hour: 6 h sunrise in the east (+x), noon high in the south (+z), 20 h sunset in the west (-x); a cold moon at night
const mixv = (a, b, t) => a.map((v, i) => mix(v, b[i], t));
const SKY = { night: { top: [0.015, 0.02, 0.06], hor: [0.05, 0.06, 0.13], sun: [0.13, 0.16, 0.26] }, dusk: { top: [0.22, 0.3, 0.55], hor: [1.0, 0.62, 0.38], sun: [1.0, 0.55, 0.28] }, noon: { top: [0.2, 0.45, 0.85], hor: [0.72, 0.84, 0.95], sun: [1.0, 0.96, 0.88] } };
const dir = (el, az) => [Math.cos(el) * Math.cos(az), Math.sin(el), Math.cos(el) * Math.sin(az)];
export const light = (hour) => {
  const a = (Math.PI * (hour - 6)) / 14, el = Math.sin(a) * 1.05, az = Math.PI * 0.15 + a, day = sstep(-0.1, 0.05, el), high = sstep(0.02, 0.5, el);
  const pick = (k) => mixv(SKY.night[k], mixv(SKY.dusk[k], SKY.noon[k], high), day), top = pick("top"), hor = pick("hor");
  return { hour, sunReal: dir(el, az), sun: day > 0.5 ? dir(el, az) : dir(0.7, 2.0), sunCol: pick("sun"), top, hor, amb: mixv(hor, top, 0.6).map((v) => v * 0.9), day };
};
// the light baked in the colours, as Outcast did: sun with soft shadows cast over the height map (the trees too), sky light dimmed in the hollows
export const bake = (L) => {
  const rgb = new Uint8ClampedArray(N * N * 3), [sx, sy, sz] = L.sun, hl = Math.hypot(sx, sz) || 1, ux = sx / hl, uz = sz / hl, rise = sy / hl;
  const TAPS = []; for (const r of [2, 6]) for (let k = 0; k < 8; k++) TAPS.push([Math.round(Math.cos((k * Math.PI) / 4) * r), Math.round(Math.sin((k * Math.PI) / 4) * r), 1 / r]);
  for (let z = 0; z < N; z++) for (let x = 0; x < N; x++) {
    const o = z * N + x, h = height[o];
    let nx = -(height[z * N + ((x + 1) & M)] - height[z * N + ((x - 1) & M)]) / 2, ny = 1, nz = -(height[((z + 1) & M) * N + x] - height[((z - 1) & M) * N + x]) / 2;
    const nl = Math.hypot(nx, ny, nz); nx /= nl; ny /= nl; nz /= nl;
    const lam = Math.max(0, nx * sx + ny * sy + nz * sz);
    let sh = lam > 0 ? 1 : 0;
    if (lam > 0) for (let t = 1.5; t < 160; t += t < 24 ? 1 : 2.5) {
      const ray = h + 0.25 + rise * t; if (ray > 80) break;
      const d = ray - height[(Math.round(z + uz * t) & M) * N + (Math.round(x + ux * t) & M)];
      if (d < 0) { sh = 0; break; }
      sh = Math.min(sh, (d * 10) / t);
    }
    let occ = 0; for (const [dx, dz, w] of TAPS) { const v = height[((z + dz) & M) * N + ((x + dx) & M)] - h; if (v > 0) occ += Math.min(v, 6) * w; }
    const ao = Math.max(0.35, 1 - occ * 0.07), sun = lam * sh * 1.3, sky = (0.55 + 0.45 * ny) * ao;
    for (let c = 0; c < 3; c++) rgb[o * 3 + c] = 255 * (1 - Math.exp(-albedo[o * 3 + c] * (L.sunCol[c] * sun + L.amb[c] * sky) * 1.6));
  }
  return rgb;
};
// where both POCs start: on the bank by the fire, the fire ahead, the river past it, the sun setting on the left
export const START = { x: FIRE.x + 12, z: FIRE.z + 10, y: groundAt(FIRE.x + 12, FIRE.z + 10) + 4, yaw: 0.88, pitch: -0.2, walk: false, hour: 19 };
