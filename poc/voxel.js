// The Outcast-like POC: the land drawn as Comanche (1992) and Outcast (1999) did, with no polygons and no graphics card:
// for each screen column a ray walks over the height map from near to far, and each step paints the column from its height up to what is already painted.
// The river's mirror is a second walk from a camera under the water; the sky, its clouds and the sun are worked out per pixel; the camp fire lights the ground round it.
import { N, M, WATER, FIRE, START, height, albedo, fbm, light, bake, groundAt, heightAt } from "./terrain.js";
import { fly } from "./vol.js";

const $ = (s) => document.querySelector(s), view = $("#vue"), out = view.getContext("2d"), off = document.createElement("canvas"), g = off.getContext("2d");
const cam = { ...START }, step = fly(view, cam, groundAt, heightAt), FAR = 900;
let W, H, S, KM, img, buf, depth, wet, ybuf, zw, kmax, R, ax;
const size = () => {
  W = +$("#def").value || Math.round(innerWidth * devicePixelRatio); H = Math.round((W * innerHeight) / innerWidth); S = W * 0.62; KM = 2 * H;
  off.width = W; off.height = H; img = g.createImageData(W, H); buf = new Uint32Array(img.data.buffer);
  depth = new Float32Array(W * H); wet = new Uint8Array(W * H); ybuf = new Int32Array(W); zw = new Float32Array(W); kmax = new Int32Array(W); R = new Uint32Array(W * KM);
  ax = Float32Array.from({ length: W }, (_, i) => (i + 0.5 - W / 2) / S);
  view.width = innerWidth * devicePixelRatio; view.height = innerHeight * devicePixelRatio;
};
const pack = (r, gr, b) => 0xff000000 | (Math.min(255, b) << 16) | (Math.min(255, gr) << 8) | Math.min(255, r);

// the hour: the sky's colours, the sun, the light baked in the ground's colours (half a second: only when the slider is let go)
let L, lit, TOP, HOR, SUNC, SUN, FOG;
const hour = (h, rebake) => {
  L = light(h); TOP = L.top.map((v) => v * 255); HOR = L.hor.map((v) => v * 255); SUNC = L.sunCol.map((v) => v * 255); SUN = L.sun; FOG = 220 + 120 * L.day;
  $("#h").textContent = `${Math.floor(h)} h ${String(Math.round((h % 1) * 60)).padStart(2, "0")}`;
  if (rebake) { const t = performance.now(); lit = bake(L); $("#cuisson").textContent = `lumière cuite en ${Math.round(performance.now() - t)} ms`; }
};

let cr = 0, cg = 0, cb = 0; // the colour last sampled
const colour = (x, z) => {
  const xi = Math.floor(x), zi = Math.floor(z), fx = x - xi, fz = z - zi, x0 = xi & M, x1 = (xi + 1) & M, z0 = (zi & M) * N, z1 = ((zi + 1) & M) * N;
  const a = (z0 + x0) * 3, b = (z0 + x1) * 3, c = (z1 + x0) * 3, d = (z1 + x1) * 3, w0 = (1 - fx) * (1 - fz), w1 = fx * (1 - fz), w2 = (1 - fx) * fz, w3 = fx * fz;
  cr = lit[a] * w0 + lit[b] * w1 + lit[c] * w2 + lit[d] * w3; cg = lit[a + 1] * w0 + lit[b + 1] * w1 + lit[c + 1] * w2 + lit[d + 1] * w3; cb = lit[a + 2] * w0 + lit[b + 2] * w1 + lit[c + 2] * w2 + lit[d + 2] * w3;
};
const FR = 18; let fireGain = 0;
const warm = (x, z) => { // the fire's light on the ground near it, flickering, far stronger by night
  let dx = x - FIRE.x, dz = z - FIRE.z; dx -= Math.round(dx / N) * N; dz -= Math.round(dz / N) * N;
  const d2 = dx * dx + dz * dz; if (d2 > FR * FR) return;
  const k = 1 - Math.sqrt(d2) / FR, w = k * k * fireGain * 255, xi = Math.floor(x), zi = Math.floor(z), u = x - xi, v = z - zi, z0 = (zi & M) * N, z1 = ((zi + 1) & M) * N, a = (z0 + (xi & M)) * 3, b = (z0 + ((xi + 1) & M)) * 3, c = (z1 + (xi & M)) * 3, d = (z1 + ((xi + 1) & M)) * 3, w0 = (1 - u) * (1 - v), w1 = u * (1 - v), w2 = (1 - u) * v, w3 = u * v;
  cr += (albedo[a] * w0 + albedo[b] * w1 + albedo[c] * w2 + albedo[d] * w3) * w; cg += (albedo[a + 1] * w0 + albedo[b + 1] * w1 + albedo[c + 1] * w2 + albedo[d + 1] * w3) * w * 0.55; cb += (albedo[a + 2] * w0 + albedo[b + 2] * w1 + albedo[c + 2] * w2 + albedo[d + 2] * w3) * w * 0.2;
};

// the sky for column i, b being the ray's rise over the screen distance (negative below the horizon): the gradient, the sun, the clouds 260 m up, stars by night
const clouds = new Float32Array(256 * 256);
for (let j = 0; j < 256; j++) for (let i = 0; i < 256; i++) clouds[j * 256 + i] = fbm(i * 2, j * 2, 64, 5, 91);
const cloudAt = (u, v) => { const i = Math.floor(u), j = Math.floor(v), fu = u - i, fv = v - j, a = clouds[(j & 255) * 256 + (i & 255)], b = clouds[(j & 255) * 256 + ((i + 1) & 255)], c = clouds[((j + 1) & 255) * 256 + (i & 255)], d = clouds[((j + 1) & 255) * 256 + ((i + 1) & 255)]; return a + (b - a) * fu + (c - a) * fv + (a - b - c + d) * fu * fv; };
const sst = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
let fx = 0, fz = 0, rx = 0, rz = 0, T = 0;
const skyAt = (i, b) => {
  const a = ax[i], dx = fx + rx * a, dz = fz + rz * a, hn = Math.sqrt(1 + a * a), el = b / hn, len = Math.sqrt(1 + a * a + b * b), t = el <= 0 ? 0 : Math.sqrt(Math.min(1, el * 1.6));
  let r = HOR[0] + (TOP[0] - HOR[0]) * t, gr = HOR[1] + (TOP[1] - HOR[1]) * t, bl = HOR[2] + (TOP[2] - HOR[2]) * t;
  if (el > 0.015) {
    const d = 260 / el, v = cloudAt((cam.x + (dx / hn) * d + T * 4) / 9, (cam.z + (dz / hn) * d + T * 2) / 9), cover = sst(0.5, 0.72, v) * sst(0.015, 0.12, el) * 0.92, shade = 1 - 0.4 * sst(0.6, 0.85, v);
    r += (Math.min(255, HOR[0] * 0.55 + SUNC[0] * 0.6 * L.day + 30) * shade - r) * cover; gr += (Math.min(255, HOR[1] * 0.55 + SUNC[1] * 0.6 * L.day + 30) * shade - gr) * cover; bl += (Math.min(255, HOR[2] * 0.55 + SUNC[2] * 0.6 * L.day + 36) * shade - bl) * cover;
    if (L.day < 0.6) { const s = Math.sin(Math.floor(Math.atan2(dz, dx) * 500) * 12.9898 + Math.floor(el * 500) * 78.233) * 43758.5453; if (s - Math.floor(s) > 0.997) { const k = (1 - L.day / 0.6) * 200 * (1 - cover); r += k; gr += k; bl += k; } }
  }
  const c = (dx * SUN[0] + b * SUN[1] + dz * SUN[2]) / len;
  if (c > 0) { const c2 = c * c, c4 = c2 * c2, c8 = c4 * c4, c16 = c8 * c8, c64 = c16 * c16 * c16 * c16, c256 = c64 * c64 * c64 * c64, glow = (c8 * 0.22 + c64 * 0.45) * (L.day > 0.5 ? 1 : 0.3) + (c256 * c256 * c256 > 0.4 ? 3 : 0); r += SUNC[0] * glow; gr += SUNC[1] * glow; bl += SUNC[2] * glow; }
  return pack(r | 0, gr | 0, bl | 0);
};

// the flames: a few hundred specks of light rising off the fire, drawn over the picture where nothing nearer hides them
const flames = [];
const blob = (px, py, pz, rad, r, gr, b, hor) => {
  const vx = px - cam.x, vy = py - cam.y, vz = pz - cam.z, zf = vx * fx + vz * fz; if (zf < 0.4) return;
  const sx = W / 2 + ((vx * rx + vz * rz) * S) / zf, sy = hor - (vy * S) / zf, rr = Math.max(0.8, (rad * S) / zf), x0 = Math.max(0, Math.floor(sx - rr)), x1 = Math.min(W - 1, Math.ceil(sx + rr)), y0 = Math.max(0, Math.floor(sy - rr)), y1 = Math.min(H - 1, Math.ceil(sy + rr));
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
    const d2 = ((x - sx) ** 2 + (y - sy) ** 2) / (rr * rr); if (d2 >= 1) continue;
    const o = y * W + x; if (depth[o] < zf - 0.6) continue;
    const w = (1 - d2) * (1 - d2), c = buf[o];
    buf[o] = pack(((c & 255) + r * w) | 0, (((c >> 8) & 255) + gr * w) | 0, (((c >> 16) & 255) + b * w) | 0);
  }
};

let last = performance.now(), avg = 16;
const frame = (now) => {
  const dt = Math.min(0.05, (now - last) / 1000); last = now; T += dt;
  step(dt);
  const t0 = performance.now();
  fx = -Math.sin(cam.yaw); fz = -Math.cos(cam.yaw); rx = Math.cos(cam.yaw); rz = -Math.sin(cam.yaw);
  const hor = Math.round(H / 2 + Math.tan(cam.pitch) * S);
  fireGain = (0.35 + 1.2 * (1 - L.day)) * (0.82 + 0.12 * Math.sin(T * 13) + 0.08 * Math.sin(T * 29 + 1.7));
  ybuf.fill(H); zw.fill(0); wet.fill(0); depth.fill(1e9);

  // 1. the land, near to far, one ray per column
  for (let z = 0.6, dz = 0.1; z < FAR; z += dz, dz *= 1.011) {
    const invz = S / z, fog = 1 - Math.exp(-z / FOG), keep = 1 - fog, hr = HOR[0] * fog, hg = HOR[1] * fog, hb = HOR[2] * fog, sx = (rx * z) / S, sz = (rz * z) / S;
    let px = cam.x + fx * z + rx * z * ax[0], pz = cam.z + fz * z + rz * z * ax[0];
    for (let i = 0; i < W; i++, px += sx, pz += sz) {
      const yb = ybuf[i]; if (yb <= 0) continue;
      const xi = Math.floor(px), zi = Math.floor(pz), ffx = px - xi, ffz = pz - zi, x0 = xi & M, x1 = (xi + 1) & M, z0 = (zi & M) * N, z1 = ((zi + 1) & M) * N;
      const a = height[z0 + x0], b = height[z0 + x1], c = height[z1 + x0], h = a + (b - a) * ffx + (c - a) * ffz + (a - b - c + height[z1 + x1]) * ffx * ffz, under = h < WATER;
      let y = Math.ceil((cam.y - (under ? WATER : h)) * invz + hor); if (y < 0) y = 0;
      if (y >= yb) continue;
      if (under) { if (!zw[i]) zw[i] = z; for (let o = y * W + i, row = y; row < yb; row++, o += W) { wet[o] = 1; depth[o] = z; } }
      else {
        colour(px, pz); warm(px, pz);
        const col = pack((cr * keep + hr) | 0, (cg * keep + hg) | 0, (cb * keep + hb) | 0);
        for (let o = y * W + i, row = y; row < yb; row++, o += W) { buf[o] = col; depth[o] = z; }
      }
      ybuf[i] = y;
    }
  }
  // 2. the sky above it
  for (let i = 0; i < W; i++) for (let row = 0, o = i; row < ybuf[i]; row++, o += W) buf[o] = skyAt(i, (hor - row) / S);

  // 3. the mirror: the same walk from a camera as far under the water as we are over it, from where each column meets the water; k counts the rows up from the horizon
  let zs = FAR; for (let i = 0; i < W; i++) if (zw[i] && zw[i] < zs) zs = zw[i];
  kmax.fill(0);
  const below = 2 * WATER - cam.y;
  for (let z = zs, dz = Math.max(0.1, zs * 0.011); z < FAR; z += dz, dz *= 1.011) {
    const invz = S / z, fog = 1 - Math.exp(-z / FOG), keep = 1 - fog, hr = HOR[0] * fog, hg = HOR[1] * fog, hb = HOR[2] * fog;
    for (let i = 0; i < W; i++) {
      if (!zw[i] || z < zw[i] || kmax[i] >= KM - 1) continue;
      const a = ax[i], px = cam.x + (fx + rx * a) * z, pz = cam.z + (fz + rz * a) * z, h = heightAt(px, pz);
      if (h <= WATER) continue;
      let k = Math.floor((h - below) * invz); if (k <= kmax[i]) continue; if (k > KM - 1) k = KM - 1;
      colour(px, pz); warm(px, pz);
      const col = pack((cr * keep + hr) | 0, (cg * keep + hg) | 0, (cb * keep + hb) | 0);
      for (let kk = kmax[i], o = i * KM + kk; kk < k; kk++, o++) R[o] = col;
      kmax[i] = k;
    }
  }
  // 4. the water: the mirror shaken by ripples, more of it the flatter one looks (Fresnel), over the riverbed seen through
  const body = [18 + 30 * L.day, 40 + 40 * L.day, 40 + 30 * L.day];
  for (let row = Math.max(0, hor), o0 = row * W; row < H; row++, o0 += W) for (let i = 0; i < W; i++) {
    const o = o0 + i; if (!wet[o]) continue;
    const z = depth[o], a = ax[i], wx = cam.x + (fx + rx * a) * z, wz = cam.z + (fz + rz * a) * z;
    const rip = Math.sin(wx * 0.8 + T * 1.7) * Math.cos(wz * 0.6 - T * 1.3) + 0.5 * Math.sin(wx * 1.9 - wz * 1.4 + T * 2.6);
    let k = Math.round(row - hor + (rip * 0.3 * S) / (z + 6)); if (k < 0) k = 0;
    const m = k < kmax[i] ? R[i * KM + k] : skyAt(i, k / S), gt = (row - hor) / S, cos = gt / Math.sqrt(1 + gt * gt), f = Math.max(0.45, 0.03 + 0.97 * (1 - cos) ** 5); // Outcast's water was more mirror than clear
    colour(wx, wz);
    const fog = 1 - Math.exp(-z / FOG), keep = 1 - fog;
    const r = ((cr * 0.2 + body[0]) * (1 - f) + (m & 255) * f) * keep + HOR[0] * fog, gr = ((cg * 0.2 + body[1]) * (1 - f) + ((m >> 8) & 255) * f) * keep + HOR[1] * fog, b = ((cb * 0.2 + body[2]) * (1 - f) + ((m >> 16) & 255) * f) * keep + HOR[2] * fog;
    buf[o] = pack(r | 0, gr | 0, b | 0);
  }
  // 5. the fire: a glow, the flames, the embers
  const ox = FIRE.x + Math.round((cam.x - FIRE.x) / N) * N, oz = FIRE.z + Math.round((cam.z - FIRE.z) / N) * N;
  for (let n = Math.round(dt * 110); n > 0; n--) { const e = Math.random() < 0.08; flames.push({ x: (Math.random() - 0.5) * 0.9, y: 0.15, z: (Math.random() - 0.5) * 0.9, vy: e ? 2.5 + Math.random() * 2 : 1.1 + Math.random() * 1.3, vx: (Math.random() - 0.5) * (e ? 1.2 : 0.3), vz: (Math.random() - 0.5) * (e ? 1.2 : 0.3), life: 0, max: e ? 1.5 + Math.random() : 0.45 + Math.random() * 0.6, size: e ? 0.05 : 0.3 + Math.random() * 0.25, e }); }
  blob(ox, FIRE.y + 0.7, oz, 3.2, 70 * fireGain, 30 * fireGain, 8 * fireGain, hor);
  for (let k = flames.length - 1; k >= 0; k--) {
    const p = flames[k]; p.life += dt; if (p.life > p.max) { flames.splice(k, 1); continue; }
    p.y += p.vy * dt; p.x += (p.vx + Math.sin(T * 3 + k) * 0.15) * dt; p.z += p.vz * dt;
    const u = p.life / p.max, [r, gr, b] = p.e ? [255, 170, 60] : u < 0.25 ? [255, 235, 180] : u < 0.6 ? [255, 140, 40] : [200, 60, 20];
    const fade = p.e ? 1 - u : (1 - u * 0.7) * 0.55; // many overlap: each one faint, or the heart burns white
    blob(ox + p.x, FIRE.y + p.y, oz + p.z, p.size * (p.e ? 1 : 1 - u * 0.6), r * fade, gr * fade, b * fade, hor);
  }

  g.putImageData(img, 0, 0);
  out.imageSmoothingEnabled = true; out.imageSmoothingQuality = "high";
  out.drawImage(off, 0, 0, view.width, view.height);
  avg = avg * 0.95 + (performance.now() - t0) * 0.05;
  $("#ms").textContent = `${W}×${H} · ${avg.toFixed(1)} ms par image`;
  requestAnimationFrame(frame);
};

$("#heure").value = START.hour;
$("#heure").addEventListener("input", (e) => hour(+e.target.value, false));
$("#heure").addEventListener("change", (e) => hour(+e.target.value, true));
$("#def").addEventListener("change", size);
addEventListener("resize", size);
size();
hour(START.hour, true);
requestAnimationFrame(frame);
