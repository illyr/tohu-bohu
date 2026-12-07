// A world with no polygon at all: signed distance functions, sphere-traced per pixel in one fragment shader (as Inigo Quilez's, Dreams, Claybook).
// Meadow, pond, round trees, pebbles melted into the ground, a frog; soft shadows, ambient occlusion, a curved mirror on the pond. Plain WebGL2, no library.
const canvas = document.getElementById("vue"), gl = canvas.getContext("webgl2"), $ = (s) => document.querySelector(s);

// the ground's height: the shader's formula, for walking
const POND = [0, -14], WY = -0.7;
const ground = (x, z) => {
  let h = 1.1 * Math.sin(x * 0.07 + 0.3) * Math.cos(z * 0.06) + 0.5 * Math.sin(x * 0.17 + z * 0.11) + 0.25 * Math.sin(x * 0.31 - z * 0.27);
  const d = Math.hypot(x - POND[0], (z - POND[1]) * 1.3), t = Math.min(1, Math.max(0, (13 - d) / 8));
  return h - 2.6 * t * t * (3 - 2 * t);
};

const FS = /* glsl */ `#version 300 es
precision highp float;
uniform vec2 R; uniform vec3 eye; uniform mat3 cam; uniform float T, K, fov;
out vec4 o;
const vec2 POND = vec2(0.0, -14.0); const float WY = -0.7;
const vec3 SUN = normalize(vec3(-0.5, 0.55, -0.35));

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vnoise(vec2 p) { vec2 i = floor(p), f = fract(p), u = f * f * (3.0 - 2.0 * f); return mix(mix(hash(i), hash(i + vec2(1, 0)), u.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), u.x), u.y); }
// the smooth union: two shapes melt into one over a width k, no crease where they meet
float smin(float a, float b, float k) { if (k <= 0.0) return min(a, b); float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }
float sdEll(vec3 p, vec3 r) { float k0 = length(p / r), k1 = length(p / (r * r)); return k0 * (k0 - 1.0) / k1; }
float sdCap(vec3 p, vec3 a, vec3 b, float r) { vec3 pa = p - a, ba = b - a; float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0); return length(pa - ba * h) - r; }

float ground(vec2 q) {
  float h = 1.1 * sin(q.x * 0.07 + 0.3) * cos(q.y * 0.06) + 0.5 * sin(q.x * 0.17 + q.y * 0.11) + 0.25 * sin(q.x * 0.31 - q.y * 0.27);
  float d = length((q - POND) * vec2(1.0, 1.3));
  return h - 2.6 * smoothstep(13.0, 5.0, d);
}

// a tree per 9 m cell where the dice say, not in the pond nor on the frog's bank: a trunk and a crown of three balls melted together, swaying
vec2 tree(vec3 p, vec2 cell) {
  float r = hash(cell);
  vec2 c = (cell + 0.5) * 9.0 + (vec2(hash(cell + 7.1), hash(cell + 3.3)) - 0.5) * 4.0 + vec2(sin(cell.y * 1.7), cos(cell.x * 1.3)) * 1.0; // rows broken up
  if (r < 0.45 || length((c - POND) * vec2(1.0, 1.3)) < 17.0 || length(c - vec2(4.0, 2.0)) < 8.0) return vec2(1e3, 0.0);
  float s = 0.8 + r * 0.6, b = ground(c);
  vec3 q = p - vec3(c.x, b, c.y);
  if (length(q - vec3(0.0, 3.5 * s, 0.0)) > 4.5 * s + 1.0) return vec2(length(q - vec3(0.0, 3.5 * s, 0.0)) - 4.5 * s, 0.0); // far: its bounding ball
  vec2 sway = vec2(sin(T * 1.3 + r * 9.0), cos(T * 1.1 + r * 5.0)) * 0.06 * max(q.y, 0.0);
  q.xz -= sway;
  float trunk = sdCap(q, vec3(0.0, -0.6, 0.0), vec3(0.0, 3.0 * s, 0.0), 0.28 * s - q.y * 0.03);
  float crown = sdEll(q - vec3(0.0, 4.0 * s, 0.0), vec3(1.9, 1.6, 1.9) * s);
  crown = smin(crown, sdEll(q - vec3(1.1, 3.4, 0.4) * s, vec3(1.2) * s), K * 1.5);
  crown = smin(crown, sdEll(q - vec3(-0.8, 3.2, -0.7) * s, vec3(1.1) * s), K * 1.5);
  crown += 0.06 * sin(q.x * 3.0 + T) * sin(q.z * 3.0) * sin(q.y * 3.0); // leaves' gentle lumps, still round
  float d = smin(trunk, crown, K * 0.6);
  return vec2(d, crown < trunk ? 4.0 + r : 3.0);
}

// the frog on the bank: a body, a head, two eyes, four legs, melted into one; it breathes
vec2 frog(vec3 p) {
  vec3 base = vec3(4.0, ground(vec2(4.0, -4.0)), -4.0), q = p - base;
  if (length(q) > 3.0) return vec2(length(q) - 2.5, 0.0);
  float br = 1.0 + 0.04 * sin(T * 3.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z);
  float body = sdEll(q - vec3(0.0, 0.55, 0.0), vec3(0.75 * br, 0.5 * br, 0.85));
  float head = sdEll(q - vec3(0.0, 0.95, 0.55), vec3(0.6, 0.38, 0.45));
  float eyes = length(qs - vec3(0.3, 1.28, 0.6)) - 0.2;
  float legs = min(sdCap(qs, vec3(0.5, 0.45, -0.4), vec3(0.9, 0.12, 0.2), 0.17), sdCap(qs, vec3(0.45, 0.45, 0.5), vec3(0.6, 0.1, 0.85), 0.13));
  float d = smin(smin(body, head, K * 0.5), legs, K * 0.4);
  d = smin(d, eyes, K * 0.15);
  float pupil = length(qs - vec3(0.33, 1.32, 0.77)) - 0.07;
  float m = 6.0;
  if (eyes < d + 0.01) m = 7.0;
  if (pupil < 0.01) m = 8.0;
  if (q.y < 0.55 && q.z > 0.0 && abs(q.x) < 0.5 && body < 0.02) m = 9.0; // a pale belly
  return vec2(d, m);
}

// the whole world: the ground with its pebbles melted in, the trees, the frog. y: what it is
vec2 map(vec3 p) {
  float g = (p.y - ground(p.xz)) * 0.6;
  vec2 res = vec2(g, 1.0);
  for (int k = 0; k < 6; k++) { // pebbles round the pond, half sunk
    float a = float(k) * 1.05 + 0.4;
    vec2 c = POND + vec2(cos(a) * 11.0, sin(a) * 8.5);
    float s = 0.7 + hash(vec2(float(k), 3.0)) * 0.9, rk = sdEll(p - vec3(c.x, ground(c) + 0.1, c.y), vec3(1.3, 0.8, 1.0) * s);
    float m = smin(res.x, rk, K * 1.2);
    if (rk < res.x) res.y = 2.0;
    res.x = m;
  }
  vec2 cell = floor(p.xz / 9.0 - 0.5);
  for (int i = 0; i < 2; i++) for (int j = 0; j < 2; j++) { vec2 t = tree(p, cell + vec2(i, j)); if (t.x < res.x) res = vec2(smin(res.x, t.x, K * 0.8), t.y); else res.x = smin(res.x, t.x, K * 0.8); }
  vec2 f = frog(p); if (f.x < res.x) res = f;
  return res;
}

vec3 normal(vec3 p) { const vec2 e = vec2(1.0, -1.0) * 0.003; return normalize(e.xyy * map(p + e.xyy).x + e.yyx * map(p + e.yyx).x + e.yxy * map(p + e.yxy).x + e.xxx * map(p + e.xxx).x); }
vec2 trace(vec3 ro, vec3 rd, float far) { float t = 0.05; for (int k = 0; k < 200; k++) { vec2 h = map(ro + rd * t); if (h.x < 0.0015 * t) return vec2(t, h.y); t += h.x; if (t > far) break; } return vec2(-1.0, 0.0); }
float shadow(vec3 ro, vec3 rd) { float s = 1.0, t = 0.08; for (int k = 0; k < 48; k++) { float h = map(ro + rd * t).x; s = min(s, 10.0 * h / t); t += clamp(h, 0.05, 1.5); if (s < 0.01 || t > 30.0) break; } return clamp(s, 0.0, 1.0); }
float occlusion(vec3 p, vec3 n) { float o = 0.0, w = 1.0; for (int k = 1; k <= 5; k++) { float h = 0.12 * float(k); o += (h - map(p + n * h).x) * w; w *= 0.7; } return clamp(1.0 - 1.6 * o, 0.0, 1.0); }

vec3 sky(vec3 d) {
  vec3 c = mix(vec3(0.85, 0.92, 0.88), vec3(0.18, 0.5, 0.92), sqrt(max(d.y, 0.0)));
  if (d.y > 0.01) { vec2 q = d.xz / d.y * 30.0 + T * vec2(0.6, 0.3); float v = vnoise(q * 0.05) * 0.6 + vnoise(q * 0.13) * 0.3 + vnoise(q * 0.31) * 0.1; c = mix(c, vec3(1.0), smoothstep(0.5, 0.75, v) * smoothstep(0.01, 0.15, d.y) * 0.85); }
  float s = max(dot(d, SUN), 0.0);
  return c + vec3(1.0, 0.9, 0.7) * (pow(s, 8.0) * 0.25 + pow(s, 600.0) * 2.0);
}
vec3 albedo(float m, vec3 p) {
  if (m < 1.5) { float n = vnoise(p.xz * 0.35) * 0.6 + vnoise(p.xz * 1.7) * 0.4; return mix(vec3(0.16, 0.32, 0.07), vec3(0.34, 0.48, 0.12), n) * mix(0.8, 1.0, smoothstep(WY - 0.4, WY + 0.8, p.y)) + vec3(0.2, 0.15, 0.05) * (1.0 - smoothstep(WY - 0.3, WY + 0.3, p.y)); }
  if (m < 2.5) return vec3(0.42, 0.34, 0.36);
  if (m < 3.5) return vec3(0.33, 0.2, 0.12);
  if (m < 5.5) return mix(vec3(0.16, 0.38, 0.1), vec3(0.36, 0.55, 0.14), fract(m)) * (0.85 + 0.3 * vnoise(p.xz * 2.0 + p.y));
  if (m < 6.5) return vec3(0.25, 0.55, 0.15);
  if (m < 7.5) return vec3(0.95, 0.92, 0.8);
  if (m < 8.5) return vec3(0.02);
  return vec3(0.8, 0.82, 0.5);
}
vec3 shade(vec3 p, vec3 rd, float m) {
  vec3 n = normal(p), a = albedo(m, p);
  float dif = max(dot(n, SUN), 0.0), sh = dif > 0.0 ? shadow(p + n * 0.02, SUN) : 0.0, ao = occlusion(p, n);
  vec3 c = a * (vec3(1.0, 0.92, 0.78) * 2.2 * dif * sh + vec3(0.45, 0.6, 0.85) * (0.55 + 0.45 * n.y) * ao * 0.9 + vec3(0.3, 0.35, 0.15) * max(-n.y, 0.0) * ao * 0.4);
  float rim = pow(1.0 - max(dot(n, -rd), 0.0), 3.0);
  c += vec3(0.5, 0.6, 0.7) * rim * ao * 0.25; // the soft light round the edges that sells the roundness
  if (m > 5.5 && m < 8.5) c += vec3(1.0) * pow(max(dot(reflect(rd, n), SUN), 0.0), 40.0) * sh * 0.8; // the frog is wet
  return c;
}
vec3 fogged(vec3 c, vec3 rd, float t) { return mix(c, sky(normalize(vec3(rd.x, 0.02, rd.z))), 1.0 - exp(-t * t * 0.00008)); }

void main() {
  vec2 uv = (gl_FragCoord.xy * 2.0 - R) / R.y;
  vec3 rd = normalize(cam * vec3(uv * fov, -1.0)), ro = eye;
  vec2 h = trace(ro, rd, 220.0);
  float tw = rd.y < 0.0 ? (WY - ro.y) / rd.y : -1.0;
  vec3 c;
  if (tw > 0.0 && (h.x < 0.0 || tw < h.x) && ground((ro + rd * tw).xz) < WY) { // the pond: a curved world in it too, rippled
    vec3 p = ro + rd * tw;
    vec3 n = normalize(vec3(0.04 * sin(p.x * 2.1 + T * 1.7) * cos(p.z * 1.6 - T * 1.2), 1.0, 0.04 * cos(p.x * 1.5 - T * 1.4) * sin(p.z * 2.3 + T)));
    vec3 r = reflect(rd, n);
    vec2 hr = trace(p + r * 0.02, r, 120.0);
    vec3 refl = hr.x > 0.0 ? fogged(shade(p + r * hr.x, r, hr.y), r, hr.x) : sky(r);
    vec3 bottom = h.x > 0.0 ? shade(ro + rd * h.x, rd, h.y) : vec3(0.0);
    float depth = h.x > 0.0 ? h.x - tw : 10.0;
    bottom = mix(bottom * vec3(0.5, 0.75, 0.7), vec3(0.08, 0.2, 0.2), 1.0 - exp(-depth * 0.6));
    float f = 0.04 + 0.96 * pow(1.0 - max(dot(-rd, n), 0.0), 5.0);
    c = fogged(mix(bottom, refl, max(f, 0.3)), rd, tw);
  } else if (h.x > 0.0) c = fogged(shade(ro + rd * h.x, rd, h.y), rd, h.x);
  else c = sky(rd);
  c *= 0.7;
  c = c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14); // ACES's fit
  o = vec4(pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2)), 1.0);
}`;

const sh = (type, src) => { const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s)); return s; };
const prog = gl.createProgram();
gl.attachShader(prog, sh(gl.VERTEX_SHADER, "#version 300 es\nin vec2 a; void main() { gl_Position = vec4(a, 0.0, 1.0); }"));
gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, FS));
gl.linkProgram(prog);
if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog));
gl.useProgram(prog);
gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
gl.enableVertexAttribArray(0);
gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
const u = Object.fromEntries(["R", "eye", "cam", "T", "K", "fov"].map((n) => [n, gl.getUniformLocation(prog, n)]));

// the eye: by the pond's north bank, looking at the frog and the water
const me = { x: 8, z: 6, y: 0, yaw: 0.35, pitch: -0.12, fly: false };
const keys = new Set();
addEventListener("keydown", (e) => { keys.add(e.code); if (e.code === "KeyF") { me.fly = !me.fly; } });
addEventListener("keyup", (e) => keys.delete(e.code));
let drag = null;
canvas.addEventListener("pointerdown", (e) => { drag = [e.clientX, e.clientY]; canvas.setPointerCapture(e.pointerId); canvas.style.cursor = "grabbing"; });
canvas.addEventListener("pointerup", () => { drag = null; canvas.style.cursor = "grab"; });
canvas.addEventListener("pointermove", (e) => { if (!drag) return; me.yaw -= (e.clientX - drag[0]) * 0.004; me.pitch = Math.max(-1.4, Math.min(1.4, me.pitch - (e.clientY - drag[1]) * 0.004)); drag = [e.clientX, e.clientY]; });

const size = () => { const k = +$("#def").value; canvas.width = Math.round(innerWidth * devicePixelRatio * k); canvas.height = Math.round(innerHeight * devicePixelRatio * k); gl.viewport(0, 0, canvas.width, canvas.height); };
addEventListener("resize", size);
$("#def").addEventListener("change", size);
size();
me.y = ground(me.x, me.z) + 1.7;

let last = performance.now(), avg = 16, T = 0;
const frame = (now) => {
  const dt = Math.min(0.05, (now - last) / 1000); last = now; T += dt;
  const sp = (keys.has("ShiftLeft") || keys.has("ShiftRight") ? 14 : 5) * dt, f = (keys.has("KeyW") || keys.has("KeyZ") ? 1 : 0) - (keys.has("KeyS") ? 1 : 0), s = (keys.has("KeyD") ? 1 : 0) - (keys.has("KeyA") || keys.has("KeyQ") ? 1 : 0);
  me.x += (-Math.sin(me.yaw) * f + Math.cos(me.yaw) * s) * sp; me.z += (-Math.cos(me.yaw) * f - Math.sin(me.yaw) * s) * sp;
  if (me.fly) me.y += ((keys.has("Space") ? 1 : 0) - (keys.has("KeyC") ? 1 : 0)) * sp; else me.y = ground(me.x, me.z) + 1.7;
  me.y = Math.max(me.y, Math.max(ground(me.x, me.z), -0.7) + 0.4);
  const cy = Math.cos(me.yaw), sy = Math.sin(me.yaw), cp = Math.cos(me.pitch), spi = Math.sin(me.pitch); // columns: right, up, back
  gl.uniformMatrix3fv(u.cam, false, [cy, 0, -sy, sy * spi, cp, cy * spi, sy * cp, -spi, cy * cp]);
  gl.uniform3f(u.eye, me.x, me.y, me.z);
  gl.uniform2f(u.R, canvas.width, canvas.height);
  gl.uniform1f(u.T, T); gl.uniform1f(u.K, +$("#fondu").value); gl.uniform1f(u.fov, Math.tan((60 * Math.PI) / 360));
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  avg += (dt * 1000 - avg) * 0.05;
  $("#ms").textContent = `${canvas.width}×${canvas.height} px · ${avg.toFixed(1)} ms par image · ${Math.round(1000 / avg)} i/s`;
  requestAnimationFrame(frame);
};
requestAnimationFrame(frame);
// for the tests: one frame, the GPU waited for
window.bench = (n = 30) => { const px = new Uint8Array(4), t0 = performance.now(); for (let k = 0; k < n; k++) { gl.drawArrays(gl.TRIANGLES, 0, 3); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); } return (performance.now() - t0) / n; };
window.me = me;
