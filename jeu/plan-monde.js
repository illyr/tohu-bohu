// The world map drawn flat on a canvas, north up, for the pages around the game: the room's (who starts where), the full map page, a character's sheet (its territory).
import { EVENTS, HALF, HOME, MONUMENTS, N, PADS, PASSAGES, SPOT, WATER, at, cells, hash, mapPicture, nom, startOf } from "./carte.js";
import { SPECIES } from "./especes.js";
import { portrait } from "./portraits.js";

export const CARDS = SPECIES.map((f) => f.card);
export const REGIONS = { froid: [nom("froid"), 0, -119], desert: [nom("desert"), 120, 0], montagne: [nom("montagne"), -120, 0], campagne: [nom("campagne"), 0, 119], centre: [nom("centre"), 0, 0] };
const Cap = (t) => t[0].toUpperCase() + t.slice(1);
const pictures = new Map(), picture = (px) => pictures.get(px) ?? pictures.set(px, mapPicture(-HALF, -HALF, HALF, px)).get(px);
const images = new Map(), image = (src) => images.get(src) ?? images.set(src, new Promise((ok) => { const i = new Image(); i.onload = () => ok(i); i.src = src; })).get(src);
const INK = "#241a2c";

// the map dressed as a drawn chart (user 02/12: « la carte du monde elle pas sexy … super jolie, je te laisse libre d'inspiration »), over the plain colours of mapPicture:
// relief lit from the north-west and its shadows cast south-east, shores that glow, little trees, pines, cacti, dunes, flowers, waves and sparkles, a paper grain and a vignette
const LIFT = { house: 1.7, rock: 0.7, mesa: 0.9, ridge: 0.4, rampart: 0.4 };
const heightOf = (c) => c.level + (LIFT[c.type] ?? 0) - (WATER.has(c.type) ? 0.45 : 0);
const scaled = (img, n, blur = 0) => { const t = document.createElement("canvas"); t.width = t.height = n; const g = t.getContext("2d"); g.imageSmoothingEnabled = true; g.imageSmoothingQuality = "high"; if (blur) g.filter = `blur(${blur}px)`; g.drawImage(img, 0, 0, n, n); return t; };
const layer = (fill) => { const t = document.createElement("canvas"); t.width = t.height = N; const g = t.getContext("2d"), d = g.createImageData(N, N); for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) fill(i, j, d.data, (j * N + i) * 4); g.putImageData(d, 0, 0); return t; };
const paintings = new Map(), painted = (px) => paintings.get(px) ?? paintings.set(px, paint(px)).get(px);
const paint = (px) => {
  const base = picture(px), n = base.width, p = n / N, out = document.createElement("canvas");
  out.width = out.height = n;
  const g = out.getContext("2d");
  g.drawImage(base, 0, 0);
  // heights, softened twice so slopes read as slopes, not steps
  let H = new Float32Array(N * N);
  for (const c of cells) H[c.j * N + c.i] = heightOf(c);
  const Hc = (A, i, j) => A[Math.max(0, Math.min(N - 1, j)) * N + Math.max(0, Math.min(N - 1, i))];
  for (let pass = 0; pass < 2; pass++) { const B = new Float32Array(N * N); for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { let s = 0; for (let b = -1; b <= 1; b++) for (let a = -1; a <= 1; a++) s += Hc(H, i + a, j + b); B[j * N + i] = s / 9; } H = B; }
  const L = [-0.55, -0.62, 0.56], E = 2.4; // the light from the top left; E: the relief made a little steeper than it is
  const lit = layer((i, j, d, o) => {
    const gx = (Hc(H, i + 1, j) - Hc(H, i - 1, j)) * E, gy = (Hc(H, i, j + 1) - Hc(H, i, j - 1)) * E, l = Math.hypot(gx, gy, 1);
    const v = Math.max(0, Math.min(255, 128 + ((-gx * L[0] - gy * L[1] + L[2]) / l - L[2]) * 230));
    d[o] = d[o + 1] = d[o + 2] = v; d[o + 3] = 255;
  });
  g.globalCompositeOperation = "soft-light"; g.drawImage(scaled(lit, n, p * 0.6), 0, 0);
  // cast shadows: a cell lies in the shade of a higher one up the light
  const shade = layer((i, j, d, o) => { const h = Hc(H, i, j); let s = 0; for (let t = 1; t <= 6; t++) s = Math.max(s, Hc(H, i - t, j - t) - h - t * 0.4); d[o] = 52; d[o + 1] = 34; d[o + 2] = 74; d[o + 3] = Math.min(95, s * 70); });
  g.globalCompositeOperation = "multiply"; g.drawImage(scaled(shade, n, p * 0.8), 0, 0);
  g.globalCompositeOperation = "source-over";
  // the shores: water lighter near the land (foam on the sea and the lakes, a hot rim on the lava), the darker deep away from it
  const dist = new Uint8Array(N * N).fill(9), q = [];
  for (const c of cells) if (!WATER.has(c.type) || c.type === "void" || c.type === "falls") { dist[c.j * N + c.i] = 0; q.push(c.j * N + c.i); }
  for (let h = 0; h < q.length; h++) { const o = q[h], i = o % N, j = (o - i) / N; for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const i2 = i + a, j2 = j + b, o2 = j2 * N + i2; if (i2 >= 0 && j2 >= 0 && i2 < N && j2 < N && dist[o2] > dist[o] + 1) { dist[o2] = dist[o] + 1; if (dist[o2] < 9) q.push(o2); } } }
  const shore = layer((i, j, d, o) => {
    const c = cells[j * N + i], k = dist[j * N + i]; if (!WATER.has(c.type) || c.type === "canal" || c.type === "torrent" || k === 0 || k > 3) return; // a narrow stream would turn all white
    const hot = c.type === "lava"; d[o] = 255; d[o + 1] = hot ? 226 : 255; d[o + 2] = hot ? 120 : 250; d[o + 3] = [0, 120, 42, 12][k] * (hot ? 1.4 : 1);
  });
  g.drawImage(scaled(shore, n, p * 0.5), 0, 0);
  const deep = layer((i, j, d, o) => { const c = cells[j * N + i], k = dist[j * N + i]; if ((c.type === "sea" || c.type === "pond" || c.type === "icelake") && k > 3) { d[o] = 20; d[o + 1] = 40; d[o + 2] = 90; d[o + 3] = Math.min(70, (k - 3) * 18); } });
  g.drawImage(scaled(deep, n, p), 0, 0);
  // the little things, one at most per 3×3 cells, each at its own spot and size, as drawn by hand
  const R = (i, j, k) => hash(i * 7 + k * 131, j * 13 - k * 17);
  const blob = (x, y, r, col) => { g.beginPath(); g.ellipse(x, y, r, r * 0.92, 0, 0, 7); g.fillStyle = col; g.fill(); };
  const tree = (x, y, r, [dk, md, lt]) => { blob(x + r * 0.35, y + r * 0.4, r * 1.02, "#1c142a40"); blob(x, y, r, dk); blob(x - r * 0.18, y - r * 0.2, r * 0.74, md); blob(x - r * 0.38, y - r * 0.42, r * 0.32, lt); };
  const pine = (x, y, r, [dk, lt], snow) => {
    g.beginPath(); g.ellipse(x + r * 0.5, y + r * 0.9, r * 0.8, r * 0.35, 0.5, 0, 7); g.fillStyle = "#1c142a38"; g.fill();
    for (let k = 0; k < 2; k++) { const w = r * (0.95 - k * 0.3), top = y - r * (0.55 + k * 0.6), bot = y + r * (0.75 - k * 0.55);
      g.beginPath(); g.moveTo(x, top); g.quadraticCurveTo(x + w * 0.45, (top + bot) / 2, x + w, bot); g.quadraticCurveTo(x, bot + r * 0.18, x - w, bot); g.quadraticCurveTo(x - w * 0.45, (top + bot) / 2, x, top); g.fillStyle = k ? lt : dk; g.fill(); }
    if (snow) { g.beginPath(); g.moveTo(x, y - r * 1.15); g.quadraticCurveTo(x + r * 0.32, y - r * 0.75, x + r * 0.36, y - r * 0.6); g.quadraticCurveTo(x, y - r * 0.7, x - r * 0.36, y - r * 0.6); g.closePath(); g.fillStyle = "#fbfdff"; g.fill(); }
  };
  const cactus = (x, y, r) => {
    g.lineCap = "round"; g.strokeStyle = "#1c142a35"; g.lineWidth = r * 0.5; g.beginPath(); g.moveTo(x + r * 0.2, y + r * 0.9); g.lineTo(x + r * 1.1, y + r * 1.3); g.stroke();
    g.strokeStyle = "#5f8a3e"; g.lineWidth = r * 0.5; g.beginPath(); g.moveTo(x, y + r * 0.9); g.lineTo(x, y - r); g.moveTo(x - r * 0.6, y - r * 0.3); g.quadraticCurveTo(x - r * 0.6, y + r * 0.15, x, y + r * 0.15); g.moveTo(x + r * 0.55, y - r * 0.6); g.quadraticCurveTo(x + r * 0.55, y - r * 0.15, x, y - r * 0.15); g.stroke();
    g.strokeStyle = "#8fbf5a"; g.lineWidth = r * 0.16; g.beginPath(); g.moveTo(x - r * 0.08, y + r * 0.5); g.lineTo(x - r * 0.08, y - r * 0.85); g.stroke();
  };
  const dune = (x, y, r) => { g.lineCap = "round"; g.lineWidth = r * 0.22; g.strokeStyle = "#fff4d870"; g.beginPath(); g.arc(x, y + r, r * 1.3, -2.3, -0.9); g.stroke(); g.strokeStyle = "#a0703c30"; g.beginPath(); g.arc(x + r * 0.15, y + r * 1.25, r * 1.3, -2.2, -0.95); g.stroke(); };
  const wave = (x, y, r, col) => { g.lineCap = "round"; g.lineWidth = r * 0.22; g.strokeStyle = col; g.beginPath(); g.moveTo(x - r, y); g.quadraticCurveTo(x - r * 0.5, y - r * 0.55, x, y); g.quadraticCurveTo(x + r * 0.5, y - r * 0.55, x + r, y); g.stroke(); };
  const spark = (x, y, r) => { g.fillStyle = "#ffffffd0"; g.beginPath(); g.moveTo(x, y - r); g.quadraticCurveTo(x, y, x + r * 0.7, y); g.quadraticCurveTo(x, y, x, y + r); g.quadraticCurveTo(x, y, x - r * 0.7, y); g.quadraticCurveTo(x, y, x, y - r); g.fill(); };
  const flowers = (x, y, r, k) => { for (let f = 0; f < 3; f++) { const a = k * 6.28 + f * 2.1; blob(x + Math.cos(a) * r, y + Math.sin(a) * r * 0.7, r * 0.32, ["#fff6e8", "#ffd84a", "#f2a0c0"][(f + Math.floor(k * 9)) % 3]); } };
  const pebble = (x, y, r) => { blob(x + r * 0.3, y + r * 0.3, r, "#1c142a30"); blob(x, y, r, "#8f8a92"); blob(x - r * 0.3, y - r * 0.3, r * 0.45, "#b8b4bc"); };
  const T = { campagne: ["#4a7a2a", "#5e8f34", "#8fbf4e"], wood: ["#3b6a26", "#4f8030", "#7fb046"], montagne: ["#4f6a2e", "#6f8a3a"], froid: ["#5a7a6a", "#7a9a86"] };
  for (let j = 1; j < N - 1; j += 3) for (let i = 1; i < N - 1; i += 3) {
    const a = i + Math.floor(R(i, j, 1) * 3) - 1, b = j + Math.floor(R(i, j, 2) * 3) - 1, c = cells[b * N + a]; if (!c) continue;
    const x = (a + 0.2 + R(i, j, 3) * 0.6) * p, y = (b + 0.2 + R(i, j, 4) * 0.6) * p, r = p * (0.9 + R(i, j, 5) * 0.5), luck = R(i, j, 6), z = c.zone, t = c.type;
    if (!WATER.has(t) && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([u, v]) => WATER.has(at(a + u, b + v)?.type))) continue; // nothing on a shore's lip
    if (t === "wood") { tree(x, y, r * 1.25, T.wood); if (luck < 0.6) tree(x + r * 1.3, y + r * 0.4, r * 1.05, T.wood); }
    else if (z === "campagne" && t === "ground") { if (luck < 0.16) tree(x, y, r * 1.1, T.campagne); else if (luck < 0.42) flowers(x, y, r * 0.6, luck); }
    else if (z === "montagne" && t === "ground") { if (luck < 0.3) pine(x, y, r * 1.1, T.montagne); }
    else if (z === "montagne" && t === "rockm") { if (luck < 0.22) pebble(x, y, r * 0.5); }
    else if (z === "froid" && (t === "ground" || t === "snowhigh")) { if (luck < 0.12) pine(x, y, r, T.froid, true); else if (luck < 0.2) pebble(x, y, r * 0.4); }
    else if (t === "ice" || t === "icelake") { if (luck < 0.35) spark(x, y, r * 0.55); }
    else if (z === "desert" && t === "ground") { if (luck < 0.1) cactus(x, y, r * 0.85); else if (luck < 0.45) dune(x, y, r); }
    else if (z === "desert" && t === "earth") { if (luck < 0.18) pebble(x, y, r * 0.45); }
    else if (t === "sea" || t === "pond") { if (luck < (t === "sea" ? 0.55 : 0.25)) wave(x, y, r * 0.7, t === "sea" ? "#d8f0ff70" : "#e8fff870"); }
    else if (t === "lava") { if (luck < 0.4) blob(x, y, r * 0.3, "#ffd070c0"); }
  }
  // paper: a fine grain, the corners a little darker
  { const t = document.createElement("canvas"); t.width = t.height = n; const tg = t.getContext("2d"), d = tg.createImageData(n, n); for (let o = 0; o < n * n; o++) { const v = hash(o % n, (o / n) | 0); d.data.fill(v > 0.5 ? 255 : 0, o * 4, o * 4 + 3); d.data[o * 4 + 3] = Math.abs(v - 0.5) * 30; } tg.putImageData(d, 0, 0); g.globalCompositeOperation = "overlay"; g.drawImage(t, 0, 0); }
  const vg = g.createRadialGradient(n / 2, n / 2, n * 0.38, n / 2, n / 2, n * 0.75); vg.addColorStop(0, "#00000000"); vg.addColorStop(1, "#2a184070");
  g.globalCompositeOperation = "multiply"; g.fillStyle = vg; g.fillRect(0, 0, n, n);
  g.globalCompositeOperation = "source-over";
  return out;
};


// picks: [{ card, mine, bot }]; pics: the portraits (portraits.js); big: names of the passages, the events, the jump pads; focus: a home ("Froid"…) lit, the rest dimmed
export const drawWorld = async (canvas, { picks = [], pics, big = false, focus = null } = {}) => {
  const faces = await Promise.all(picks.map((p) => image(portrait(p.card.name, "tete")))); // the round faces, as the board's (pics: no longer read)
  await Promise.all(["700 20px 'Shantell Sans'", "600 12px Fredoka"].map((f) => document.fonts.load(f).catch(() => {})));
  const g = canvas.getContext("2d"), W = canvas.width, k = W / (2 * HALF), at = (x, z) => [(x + HALF) * k, (z + HALF) * k], s = W / 440; // s: sizes written for a 440 map
  g.imageSmoothingEnabled = true;
  g.clearRect(0, 0, W, W);
  g.drawImage(painted(big ? 6 : 3), 0, 0, W, W);
  g.lineJoin = "round"; g.textAlign = "center";
  // the small names on a pill (no thick outline: « pas sexy »), the regions' in the title's hand with a soft shadow; all kept inside the map, clear of its rim (cut off in the room)
  const inside = (text, u, v, size) => { const half = g.measureText(text).width / 2 + W * 0.03; return [Math.max(half, Math.min(W - half, u)), Math.max(W * 0.03 + size, Math.min(W * 0.97, v))]; };
  const label = (text, u, v, size, color = "#fff", bg = "#241a2cc8") => {
    g.font = `600 ${size}px Fredoka, sans-serif`; [u, v] = inside(text, u, v, size);
    const w = g.measureText(text).width + size * 1.1, h = size * 1.55;
    g.save(); g.shadowColor = "#12081c60"; g.shadowBlur = size * 0.5; g.shadowOffsetY = size * 0.12;
    g.beginPath(); g.roundRect(u - w / 2, v - size * 1.08, w, h, h / 2); g.fillStyle = bg; g.fill(); g.restore();
    g.fillStyle = color; g.fillText(text, u, v); };
  const title = (text, u, v, size) => {
    g.font = `700 ${size}px "Shantell Sans", Fredoka, sans-serif`; g.letterSpacing = `${size * 0.05}px`; [u, v] = inside(text, u, v, size);
    g.save(); g.shadowColor = "#1a1030e8"; g.shadowBlur = size * 0.45; g.shadowOffsetY = size * 0.08; g.fillStyle = "#fff8e6"; g.fillText(text, u, v); g.fillText(text, u, v); g.restore();
    g.lineWidth = Math.max(1, size / 16); g.strokeStyle = "#3a285080"; g.strokeText(text, u, v); g.fillStyle = "#fff8e6"; g.fillText(text, u, v); g.letterSpacing = "0px"; };
  if (focus) { // a spotlight on the home
    const [, x, z] = REGIONS[HOME[focus]], [u, v] = at(x, z), r = 70 * k;
    g.save(); g.fillStyle = "#1a1220b0"; g.beginPath(); g.rect(0, 0, W, W); g.moveTo(u + r, v); g.arc(u, v, r, 0, Math.PI * 2, true); g.fill("evenodd"); g.restore();
    g.beginPath(); g.arc(u, v, r, 0, 7); g.lineWidth = 2 * s; g.strokeStyle = "#ffffffa0"; g.setLineDash([6 * s, 5 * s]); g.stroke(); g.setLineDash([]);
  }
  if (big) {
    for (const [name, x, z, r] of EVENTS) { const [u, v] = at(x, z); const zone = g.createRadialGradient(u, v, 0, u, v, r * k); zone.addColorStop(0, "#ff6a3a00"); zone.addColorStop(1, "#ff6a3a38"); g.beginPath(); g.arc(u, v, r * k, 0, 7); g.fillStyle = zone; g.fill(); g.lineWidth = 1.2 * s; g.strokeStyle = "#ff8a5ab0"; g.setLineDash([3 * s, 4 * s]); g.lineCap = "round"; g.stroke(); g.setLineDash([]); const below = v + r * k + 12 * s, crowded = MONUMENTS.some((m) => { const [a, b] = at(m.x, m.z); return Math.hypot(a - u, b - below) < 30 * s; }); label(`⚠ ${name}`, u, crowded ? v - r * k - 5 * s : below < W - 12 * s ? below : v + 3 * s, 8 * s, "#ffe2d2", "#7a2c1ad8"); } // over the circle when a monument's name sits under it (Éboulement on Le Pic)
    for (const [x, z] of PADS) { const [u, v] = at(x, z); g.beginPath(); for (let i = 0; i < 8; i++) { const a = ((i + 0.5) * Math.PI) / 4; g.lineTo(u + Math.cos(a) * 3.5 * s, v + Math.sin(a) * 3.5 * s); } g.closePath(); g.fillStyle = "#7fe0ff"; g.fill(); g.lineWidth = s; g.strokeStyle = INK; g.stroke(); }
    for (const [name, x, z] of PASSAGES) { const [u, v] = at(x, z); label(name, u, v + 4 * s, 8 * s, "#efe8f6", "#2a2036c0"); }
  }
  for (const m of MONUMENTS) { // the monuments, an octagon with a little flag, as on the game's map
    const [u, v] = at(m.x, m.z), r = (big ? 9 : 10) * s;
    g.beginPath(); for (let i = 0; i < 8; i++) { const a = ((i + 0.5) * Math.PI) / 4; g.lineTo(u + Math.cos(a) * r, v + Math.sin(a) * r); } g.closePath();
    g.save(); g.shadowColor = "#12081c80"; g.shadowBlur = 6 * s; g.shadowOffsetY = 2 * s; g.fillStyle = "#f6efe0"; g.fill(); g.restore(); g.lineWidth = 1.5 * s; g.strokeStyle = INK; g.stroke();
    g.fillStyle = INK; g.fillRect(u - 1.2 * s, v - r * 0.55, 2.4 * s, r * 1.1); g.beginPath(); g.moveTo(u, v - r * 0.55); g.lineTo(u + r * 0.55, v - r * 0.3); g.lineTo(u, v - r * 0.05); g.fill();
    if (big) label(m.name, u, v - r - 6 * s, 8.5 * s, INK, "#f6efe0ec");
  }
  { const [u, v] = at(0, 0), r = 6 * s; g.beginPath(); g.moveTo(u, v - r * 1.3); g.lineTo(u + r, v); g.lineTo(u, v + r * 1.3); g.lineTo(u - r, v); g.closePath(); g.fillStyle = "#d8b4ff"; g.fill(); g.lineWidth = 1.5 * s; g.strokeStyle = INK; g.stroke(); } // the god Tohu-Bohu, where the orb shows
  for (const [z, [name, x, y]] of Object.entries(REGIONS)) { const [u, v] = big ? at(...SPOT[z]) : at(x, y); title(name, u, v + (big ? 0 : z === "centre" ? 24 : 30) * s, (big ? 17 : 17) * s); }
  picks.forEach(({ card, mine, bot }, i) => { // who starts where: the face cut from the portrait, ringed with its colour, gold for me
    const p = startOf(card, CARDS), [u, v] = at(p.x, p.z), r = (big ? 13 : 22) * s, img = faces[i];
    g.save(); g.shadowColor = "#12081c90"; g.shadowBlur = 8 * s; g.shadowOffsetY = 3 * s; g.beginPath(); g.arc(u, v, r, 0, 7); g.fillStyle = card.hue; g.fill(); g.restore();
    g.save(); g.beginPath(); g.arc(u, v, r, 0, 7); g.clip();
    g.drawImage(img, u - r, v - r, r * 2, r * 2);
    g.restore();
    g.beginPath(); g.arc(u, v, r, 0, 7); g.lineWidth = (mine ? 3.5 : 2) * s; g.strokeStyle = mine ? "#ffd84a" : "#fff"; g.stroke();
    label(`${mine ? "Toi" : card.nick}${bot ? " 🤖" : ""}`, u, v + r + (big ? 13 : 17) * s, (big ? 9 : 12) * s, mine ? INK : "#fff", mine ? "#ffd84a" : "#241a2cd0");
  });
};

// the legend of the full map (the room's and grande-carte.html): every mark drawn above, the grounds and the regions; the rules have their own page (regles.js)
const OCT = (fill, flag = false) => `<svg viewBox="-12 -12 24 24"><path d="M4.6-11.1L11.1-4.6L11.1 4.6L4.6 11.1L-4.6 11.1L-11.1 4.6L-11.1-4.6L-4.6-11.1Z" fill="${fill}" stroke="${INK}" stroke-width="2"/>${flag ? `<path d="M-1.2-6H1.2V6H-1.2Z M0-6L6-3.4L0-0.6Z" fill="${INK}"/>` : ""}</svg>`;
const MARKS = [
  [`<svg viewBox="-12 -12 24 24"><circle r="10" fill="#8fd0ff" stroke="#ffd84a" stroke-width="3"/><circle cy="-2" r="3.4" fill="#fff8"/><path d="M-6 7C-5 2 5 2 6 7" fill="#fff8"/></svg>`, "Toi, à ton départ", "anneau doré ; les autres : anneau blanc, 🤖 pour un bot"],
  [OCT("#e8e0f0", true), "Monument", "Le Géant de neige, la Tour, le Pic, le Grand Arbre : chacun dans un anneau de runes à prendre"],
  [`<svg viewBox="-12 -12 24 24"><path d="M0-11L8 0L0 11L-8 0Z" fill="#d8b4ff" stroke="${INK}" stroke-width="2"/></svg>`, "Tohu-Bohu", `le dieu couché au milieu ${nom("centre", "du")} : sa bille, l'orbe, roule près de lui`],
  [OCT("#7fe0ff"), "Tremplin", "te lance sur un toit, une mesa ou la corniche du dessus"],
  [`<svg viewBox="-12 -12 24 24"><circle r="10" fill="none" stroke="#ff8a5a" stroke-width="2" stroke-dasharray="4 3"/><text y="4.5" text-anchor="middle" font-size="12" fill="#ffd0b8">⚠</text></svg>`, "Zone à risque", "éboulement, avalanche, crue de lave, crue du fleuve, pont qui s'effondre"],
  [`<b class="nom">Tunnel</b>`, "Passage", `tunnels, défilé, corniche : d'un territoire au voisin sans passer par ${nom("centre", "le")}`],
];
const GROUNDS = [
  [["#C9A86A", "#E6B470", "#D6CCC4"], "Chemins et ponts", "le plus court d'un endroit à l'autre"],
  [["#5DBFB5", "#4FB89A", "#24406E"], "Eau basse", "canaux, étangs, gué, torrent : on y patauge, plus lentement"],
  [["#BFE3EE", "#A3D2E3"], "Banquise et lac gelé", "ça glisse ; un trou d'eau glacée est mortel"],
  [["#F05A28"], "Lave", "mortelle"],
  [["#1B1F33", "#EEF5F8"], "Vide et cascades", "gouffres, bords de corniche : la chute est mortelle"],
  [["#2F8FB0"], "Mer", "le bord du monde, au sud"],
  [["#C8643C", "#6E5A8A"], "Maisons et remparts", "on en fait le tour ; les toits, par les tremplins"],
  [["#6F7684", "#9A5238", "#7A6A62"], "Rochers, mesas, crêtes", "des murs ; les crêtes séparent les territoires"],
];
const LANDS = [
  [["#CFC8BA", "#E6DCC4"], Cap(nom("centre", "le")), "pavés, marché, canaux : neutre, à personne"],
  [["#E6ECF1", "#F6F8FA"], Cap(nom("froid", "le")), "neige, banquise, haut plateau"],
  [["#F0C878", "#C08A5A"], Cap(nom("desert", "le")), "sable, terre rouge, mesas"],
  [["#8A9A3A", "#8E98A8"], Cap(nom("montagne", "le")), "herbe et roche, en corniches"],
  [["#A8C048", "#5E8A2E"], Cap(nom("campagne", "le")), "prés, bois, rivière"],
];
const BLOB = ["48% 52% 46% 54% / 55% 45% 55% 45%", "56% 44% 50% 50% / 46% 58% 42% 54%", "44% 56% 58% 42% / 52% 48% 52% 48%"]; // hand-made swatches, none quite round
const swatch = (cols, k) => `<span class="pastille" style="border-radius:${BLOB[k % 3]};background:${cols.length > 1 ? `linear-gradient(${125 + k * 23}deg, ${cols.map((c, i) => `${c} ${Math.round((i * 100) / cols.length)}% ${Math.round(((i + 1) * 100) / cols.length)}%`).join(", ")})` : cols[0]}"></span>`;
const row = (icon, name, say) => `<div class="l">${icon}<span><b>${name}</b>${say}</span></div>`;
export const LEGENDE = `<section class="box"><h2>Les repères</h2>${MARKS.map(([i, n, t]) => row(`<span class="ico">${i}</span>`, n, t)).join("")}</section>
<section class="box"><h2>Le terrain</h2>${GROUNDS.map(([c, n, t], k) => row(swatch(c, k), n, t)).join("")}</section>
<section class="box"><h2>Les régions</h2>${LANDS.map(([c, n, t], k) => row(swatch(c, k + 1), n, t)).join("")}</section>`;
export const LEGENDE_CSS = `
.legende { display: grid; gap: 14px; align-content: start; }
.legende section { padding: 14px 16px 16px; display: grid; gap: 11px; }
.legende h2 { margin: 0 0 2px; font: 700 24px/1.1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 50, "INFM" 100; color: #fff; }
.legende .l { display: flex; align-items: center; gap: 12px; font-size: 13px; font-weight: 500; line-height: 1.3; color: #c9bfdc; }
.legende .l b { display: block; font-size: 14px; font-weight: 600; color: #f6f2ff; }
.legende .ico { flex: none; width: 26px; height: 26px; display: grid; place-items: center; }
.legende .ico svg { width: 22px; height: 22px; overflow: visible; }
.legende .ico .nom { font: 600 9px Fredoka, sans-serif; color: #e8e0f0; text-shadow: 0 0 2px #241a2c, 0 0 3px #241a2c; }
.legende .pastille { flex: none; width: 24px; height: 22px; margin: 0 1px; border: 1.5px solid #241a2c; box-shadow: inset 0 2px 3px #ffffff40; }
`;
