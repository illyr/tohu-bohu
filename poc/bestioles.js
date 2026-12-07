// The rat, the cat, the fennec and the frog with no polygon: signed distances melted together, sphere-traced per pixel (courbes.js's pipeline).
// Each beast faces +z in its own frame and sits in a bounding ball; colours are the game's (kit.js, especes.js). Plain WebGL2, no library.
const canvas = document.getElementById("vue"), gl = canvas.getContext("webgl2"), $ = (s) => document.querySelector(s);

// where each one sits and which way it looks (radians round y, + turns its nose to +x)
const BEASTS = { rat: [-2.7, 0.35, 0.35], chat: [-0.9, 0, 0.12], fennec: [0.9, 0, -0.12], grenouille: [2.7, 0.35, -0.35] };

const FS = /* glsl */ `#version 300 es
precision highp float;
uniform vec2 R; uniform vec3 eye; uniform mat3 cam; uniform float T, K, fov;
out vec4 o;
const vec3 SUN = normalize(vec3(-0.45, 0.75, 0.55));
const vec3 P_RAT = vec3(${BEASTS.rat[0]}, 0.0, ${BEASTS.rat[1]}), P_CAT = vec3(${BEASTS.chat[0]}, 0.0, ${BEASTS.chat[1]}.0), P_FEN = vec3(${BEASTS.fennec[0]}, 0.0, ${BEASTS.fennec[1]}.0), P_FROG = vec3(${BEASTS.grenouille[0]}, 0.0, ${BEASTS.grenouille[1]});

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vnoise(vec2 p) { vec2 i = floor(p), f = fract(p), u = f * f * (3.0 - 2.0 * f); return mix(mix(hash(i), hash(i + vec2(1, 0)), u.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), u.x), u.y); }
float smin(float a, float b, float k) { if (k <= 0.0) return min(a, b); float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }
float sdEll(vec3 p, vec3 r) { float k0 = length(p / r), k1 = length(p / (r * r)); return k0 * (k0 - 1.0) / k1; }
float sdCap(vec3 p, vec3 a, vec3 b, float r) { vec3 pa = p - a, ba = b - a; float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0); return length(pa - ba * h) - r; }
// a cone with a ball at each end, radius r1 at a and r2 at b (Inigo Quilez's exact one): tails, legs, ears
float sdRC(vec3 p, vec3 a, vec3 b, float r1, float r2) {
  vec3 ba = b - a; float l2 = dot(ba, ba), rr = r1 - r2, a2 = l2 - rr * rr, il2 = 1.0 / l2;
  vec3 pa = p - a; float y = dot(pa, ba), z = y - l2; vec3 xv = pa * l2 - ba * y;
  float x2 = dot(xv, xv), y2 = y * y * l2, z2 = z * z * l2, k = sign(rr) * rr * rr * x2;
  if (sign(z) * a2 * z2 > k) return sqrt(x2 + z2) * il2 - r2;
  if (sign(y) * a2 * y2 < k) return sqrt(x2 + y2) * il2 - r1;
  return (sqrt(x2 * a2 * il2) + y * rr) * il2 - r1;
}
float sdRBox(vec3 p, vec3 b, float r) { vec3 q = abs(p) - b + r; return length(max(q, 0.0)) + min(max(q.x, max(q.y, q.z)), 0.0) - r; }
vec3 yaw(vec3 q, float a) { float c = cos(a), s = sin(a); return vec3(c * q.x - s * q.z, q.y, s * q.x + c * q.z); }
vec3 roll(vec3 q, float a) { float c = cos(a), s = sin(a); return vec3(c * q.x - s * q.y, s * q.x + c * q.y, q.z); }
float blink(float ph) { return smoothstep(0.99, 1.0, sin(T * 1.1 + ph)); }
float twitch(float ph) { return pow(max(sin(T * 1.7 + ph), 0.0), 30.0); }
// the stage: a round meadow cushion with a stone side, top at y = 0
float plinth(vec3 p) { vec2 d = vec2(length(p.xz) - 4.3, abs(p.y + 0.18) - 0.06); return min(max(d.x, d.y), 0.0) + length(max(d, 0.0)) - 0.12; }

// the rat, sat up on its haunches, paws to its chest, nose sniffing in bursts, its bare tail curled on the ground
vec2 rat(vec3 p) {
  vec3 q = yaw(p - P_RAT, ${BEASTS.rat[2]});
  float bb = length(q - vec3(0.15, 0.4, -0.05)); if (bb > 1.15) return vec2(bb - 0.9, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z);
  float br = 1.0 + 0.03 * sin(T * 4.0);
  float torso = smin(sdEll(q - vec3(0.0, 0.27, -0.02), vec3(0.25, 0.28, 0.24) * br), sdEll(q - vec3(0.0, 0.5, 0.05), vec3(0.16, 0.2, 0.15) * br), K * 0.2);
  torso = smin(torso, sdEll(qs - vec3(0.16, 0.17, 0.0), vec3(0.11, 0.13, 0.17)), K * 0.1);
  vec3 h = q - vec3(0.0, 0.72 + 0.01 * sin(T * 2.0), 0.1), hs = vec3(abs(h.x), h.y, h.z);
  float sniff = 0.008 * sin(T * 22.0) * step(0.3, sin(T * 0.9));
  float head = smin(sdEll(h, vec3(0.13, 0.12, 0.14)), sdRC(h, vec3(0.0, -0.01, 0.04), vec3(0.0, -0.05, 0.25 + sniff), 0.095, 0.03), K * 0.12);
  vec3 e = hs - vec3(0.11, 0.12, -0.03);
  e.xy -= vec2(0.0, 0.02) * twitch(2.0) * step(0.0, h.x);
  float ear = max(sdEll(e, vec3(0.09, 0.09, 0.05)), abs(e.z) - 0.012) - 0.01;
  float arms = sdRC(qs, vec3(0.1, 0.52, 0.1), vec3(0.06, 0.43, 0.19), 0.042, 0.03);
  float fur = smin(smin(torso, head, K * 0.12), arms, K * 0.06);
  fur = smin(fur, ear, K * 0.03);
  float wag = 0.05 * sin(T * 1.3);
  float tail = min(min(sdRC(q, vec3(0.0, 0.08, -0.22), vec3(0.18, 0.035, -0.42), 0.045, 0.035), sdRC(q, vec3(0.18, 0.035, -0.42), vec3(0.45, 0.03, -0.43), 0.035, 0.027)),
                   min(sdRC(q, vec3(0.45, 0.03, -0.43), vec3(0.6, 0.025, -0.22), 0.027, 0.02), sdRC(q, vec3(0.6, 0.025, -0.22), vec3(0.58 + wag, 0.04, 0.0), 0.02, 0.011)));
  float pink = min(sdEll(qs - vec3(0.05, 0.415, 0.215), vec3(0.036, 0.03, 0.032)), sdEll(qs - vec3(0.14, 0.03, 0.12), vec3(0.06, 0.03, 0.12)));
  pink = min(min(pink, tail), length(h - vec3(0.0, -0.055, 0.277 + sniff)) - 0.028);
  float eyes = sdEll(hs - vec3(0.072, 0.04, 0.1), vec3(0.036, 0.04 * (1.0 - 0.9 * blink(1.0)), 0.03));
  float teeth = sdEll(hs - vec3(0.013, -0.1, 0.235), vec3(0.012, 0.025, 0.008));
  float d = min(smin(fur, pink, K * 0.03), min(eyes, teeth));
  float m = 10.0;
  if (sdEll(q - vec3(0.0, 0.33, 0.12), vec3(0.17, 0.25, 0.15)) < 0.0) m = 14.0; // the pale belly, an oval
  if (pink < fur + 0.004) m = 11.0;
  if (ear < fur + 0.004 && e.z > 0.0 && length(e.xy) < 0.065) m = 11.0;
  if (teeth < d + 0.002) m = 13.0;
  if (eyes < d + 0.002) m = 12.0;
  return vec2(d, m);
}

// the cat, a ginger tabby sat upright, cream chest and paws, head tilting, tail up behind in a question mark
vec2 cat(vec3 p) {
  vec3 q = yaw(p - P_CAT, ${BEASTS.chat[2]});
  float bb = length(q - vec3(0.1, 0.55, -0.08)); if (bb > 1.1) return vec2(bb - 0.85, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z);
  float br = 1.0 + 0.025 * sin(T * 2.6);
  float torso = smin(sdEll(q - vec3(0.0, 0.3, -0.06), vec3(0.27, 0.3, 0.32)), sdEll(q - vec3(0.0, 0.58, 0.07), vec3(0.19, 0.26, 0.17) * br), K * 0.2);
  torso = smin(torso, sdEll(qs - vec3(0.19, 0.22, -0.04), vec3(0.11, 0.17, 0.21)), K * 0.1);
  float legs = sdRC(qs, vec3(0.09, 0.5, 0.14), vec3(0.085, 0.07, 0.2), 0.06, 0.045);
  float paws = min(sdEll(qs - vec3(0.085, 0.035, 0.235), vec3(0.06, 0.04, 0.075)), sdEll(qs - vec3(0.2, 0.035, 0.12), vec3(0.055, 0.035, 0.11)));
  vec3 h = roll(q - vec3(0.0, 0.9, 0.12), 0.12 * sin(T * 0.6)), hs = vec3(abs(h.x), h.y, h.z);
  float head = smin(sdEll(h, vec3(0.19, 0.155, 0.165)), sdEll(hs - vec3(0.085, -0.045, 0.06), vec3(0.1, 0.08, 0.09)), K * 0.06);
  float muzzle = min(sdEll(hs - vec3(0.035, -0.06, 0.14), vec3(0.05, 0.045, 0.05)), sdEll(h - vec3(0.0, -0.1, 0.1), vec3(0.05, 0.035, 0.05)));
  vec3 eb = vec3(0.1, 0.1, 0.0), et = vec3(0.15, 0.27, -0.02) + vec3(0.04, -0.02, -0.04) * twitch(0.5) * step(0.0, h.x);
  float ear = max(sdRC(hs, eb, et, 0.065, 0.012), abs(hs.z + 0.01) - 0.02) - 0.008;
  float fur = smin(smin(torso, legs, K * 0.06), head, K * 0.1);
  fur = smin(fur, ear, K * 0.03);
  float s = sin(T * 1.2);
  float tail = min(min(sdRC(q, vec3(0.0, 0.1, -0.36), vec3(0.18, 0.06, -0.46), 0.055, 0.05), sdRC(q, vec3(0.18, 0.06, -0.46), vec3(0.34, 0.18, -0.44), 0.05, 0.048)),
                   min(sdRC(q, vec3(0.34, 0.18, -0.44), vec3(0.4, 0.42, -0.38), 0.048, 0.045), sdRC(q, vec3(0.4, 0.42, -0.38), vec3(0.36 + 0.05 * s, 0.62, -0.34), 0.045, 0.042)));
  tail = min(tail, sdRC(q, vec3(0.36 + 0.05 * s, 0.62, -0.34), vec3(0.27 + 0.09 * s, 0.7, -0.3), 0.042, 0.036));
  fur = smin(fur, tail, K * 0.05);
  float cream = smin(paws, muzzle, 0.0);
  float nose = sdEll(h - vec3(0.0, -0.03, 0.19), vec3(0.026, 0.016, 0.016));
  float eyes = sdEll(hs - vec3(0.072, 0.02, 0.13), vec3(0.042, 0.046 * (1.0 - 0.9 * blink(2.5)), 0.03));
  float d = min(smin(smin(fur, cream, K * 0.04), nose, K * 0.01), eyes);
  float m = 20.0;
  if (sdEll(q - vec3(0.0, 0.6, 0.16), vec3(0.1, 0.22, 0.1)) < 0.0) m = 21.0; // the cream bib
  if (cream < fur + 0.004) m = 21.0;
  if (ear < fur + 0.003 && hs.z > -0.005 && sdRC(hs, eb + vec3(0.0, 0.03, 0.0), et - vec3(0.0, 0.04, 0.0), 0.04, 0.005) < 0.0) m = 22.0;
  if (nose < d + 0.003) m = 22.0;
  if (eyes < d + 0.002) m = abs(hs.x - 0.072) < 0.011 ? 24.0 : 23.0;
  return vec2(d, m);
}

// the fennec, sat up: huge cupped ears that twitch, a black nose, violet scarf, belt with a gold buckle, boomerang tucked at the hip, bushy tail round its feet
vec2 fennec(vec3 p) {
  vec3 q = yaw(p - P_FEN, ${BEASTS.fennec[2]});
  float bb = length(q - vec3(0.05, 0.65, -0.02)); if (bb > 1.2) return vec2(bb - 0.95, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z);
  float br = 1.0 + 0.03 * sin(T * 3.2);
  float torso = smin(sdEll(q - vec3(0.0, 0.28, -0.05), vec3(0.23, 0.28, 0.28)), sdEll(q - vec3(0.0, 0.54, 0.06), vec3(0.16, 0.24, 0.14) * br), K * 0.18);
  torso = smin(torso, sdEll(qs - vec3(0.17, 0.2, -0.03), vec3(0.1, 0.16, 0.19)), K * 0.1);
  float legs = sdRC(qs, vec3(0.075, 0.46, 0.12), vec3(0.07, 0.06, 0.16), 0.05, 0.035);
  float paws = min(sdEll(qs - vec3(0.07, 0.03, 0.19), vec3(0.045, 0.03, 0.06)), sdEll(qs - vec3(0.18, 0.03, 0.1), vec3(0.045, 0.03, 0.1)));
  vec3 h = roll(q - vec3(0.0, 0.86, 0.09), 0.1 * sin(T * 0.5 + 1.0)), hs = vec3(abs(h.x), h.y, h.z);
  float head = smin(sdEll(h, vec3(0.145, 0.125, 0.135)), sdRC(h, vec3(0.0, -0.02, 0.06), vec3(0.0, -0.06, 0.24), 0.075, 0.022), K * 0.08);
  vec3 eb = vec3(0.08, 0.08, 0.0), et = vec3(0.27, 0.5, -0.04) + vec3(-0.04, -0.02, -0.1) * twitch(h.x > 0.0 ? 0.0 : 2.2);
  float ear = max(sdRC(hs, eb, et, 0.085, 0.02), abs(hs.z + 0.02) - 0.022) - 0.01;
  float fur = smin(smin(smin(torso, legs, K * 0.05), paws, K * 0.03), head, K * 0.08);
  fur = smin(fur, ear, K * 0.03);
  float s = sin(T * 0.9);
  vec3 tip = vec3(0.12 + 0.04 * s, 0.06, 0.33);
  float tail = min(min(sdRC(q, vec3(0.0, 0.14, -0.3), vec3(0.22, 0.1, -0.3), 0.06, 0.1), sdRC(q, vec3(0.22, 0.1, -0.3), vec3(0.33, 0.09, -0.05), 0.1, 0.11)),
                   min(sdRC(q, vec3(0.33, 0.09, -0.05), vec3(0.26, 0.075, 0.2), 0.11, 0.085), sdRC(q, vec3(0.26, 0.075, 0.2), tip, 0.085, 0.05)));
  fur = smin(fur, tail, K * 0.04);
  float nose = length(h - vec3(0.0, -0.058, 0.255)) - 0.024;
  float eyes = sdEll(hs - vec3(0.062, 0.028, 0.1), vec3(0.036, 0.042 * (1.0 - 0.9 * blink(4.0)), 0.026));
  vec3 sc = q - vec3(0.0, 0.7, 0.04); sc.yz = mat2(0.955, -0.296, 0.296, 0.955) * sc.yz;
  float scarf = length(vec2(length(sc.xz * vec2(1.0, 1.15)) - 0.13, sc.y)) - 0.045;
  scarf = smin(scarf, sdRC(q, vec3(0.07, 0.65, 0.15), vec3(0.1 + 0.01 * s, 0.5, 0.19), 0.04, 0.028), K * 0.02);
  float belt = max(torso - 0.022, abs(q.y - 0.36) - 0.035);
  float buckle = sdRBox(q - vec3(0.0, 0.36, 0.245), vec3(0.04, 0.032, 0.012), 0.008);
  vec3 bq = q - vec3(-0.27, 0.36, -0.02);
  float boom = max(min(sdCap(bq, vec3(0.0), vec3(0.0, 0.16, -0.1), 0.028), sdCap(bq, vec3(0.0), vec3(0.0, -0.04, -0.18), 0.028)), abs(bq.x) - 0.01) - 0.006;
  float gear = min(min(scarf, belt), min(buckle, boom));
  float d = min(min(smin(fur, nose, K * 0.01), eyes), gear);
  float m = 30.0;
  if (sdEll(h - vec3(0.0, -0.08, 0.13), vec3(0.09, 0.05, 0.15)) < 0.0 || sdEll(q - vec3(0.0, 0.56, 0.15), vec3(0.09, 0.18, 0.08)) < 0.0) m = 31.0; // cream muzzle and bib
  if (tail < fur + 0.005 && length(q - tip) < 0.11) m = 33.0;
  if (ear < fur + 0.003 && hs.z > -0.02 && sdRC(hs, eb + vec3(0.02, 0.05, 0.0), et - normalize(et - eb) * 0.06, 0.055, 0.008) < 0.0) m = 32.0;
  if (nose < d + 0.003) m = 33.0;
  if (eyes < d + 0.002) m = 33.0;
  if (gear < d + 0.002) m = scarf <= gear ? 34.0 : belt <= gear ? 35.0 : buckle <= gear ? 36.0 : 37.0;
  return vec2(d, m);
}

// the frog, crouched on its folded legs: wide flat head, eyes on top that blink under a lid, a smile from ear to ear, violet neckerchief, its gourd of acid
vec2 frog(vec3 p) {
  vec3 q = yaw(p - P_FROG, ${BEASTS.grenouille[2]});
  float bb = length(q - vec3(0.0, 0.35, 0.0)); if (bb > 1.15) return vec2(bb - 0.9, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z);
  float br = 1.0 + 0.04 * sin(T * 3.0);
  float body = sdEll(q - vec3(0.0, 0.33, -0.1), vec3(0.36 * br, 0.26 * br, 0.42));
  float head = sdEll(q - vec3(0.0, 0.42, 0.2), vec3(0.37, 0.19, 0.3));
  vec3 e = qs - vec3(0.19, 0.6, 0.22);
  float lid = max(length(e) - 0.108, mix(0.045, -0.11, blink(5.0)) - e.y);
  float bulge = sdEll(qs - vec3(0.19, 0.55, 0.2), vec3(0.12, 0.08, 0.11));
  float skin = smin(smin(body, head, K * 0.15), bulge, K * 0.06);
  float my = 0.385 + 0.35 * q.x * q.x;
  skin += 0.012 * (1.0 - smoothstep(0.0, 0.018, abs(q.y - my))) * step(0.05, q.z); // the smile, pressed in
  float arms = sdRC(qs, vec3(0.24, 0.28, 0.25), vec3(0.3, 0.05, 0.38), 0.065, 0.045);
  vec3 hd = vec3(0.3, 0.03, 0.4);
  float fingers = min(min(sdCap(qs, hd, vec3(0.2, 0.02, 0.5), 0.022), sdCap(qs, hd, vec3(0.31, 0.02, 0.54), 0.022)), sdCap(qs, hd, vec3(0.41, 0.02, 0.47), 0.022));
  fingers = min(fingers, min(min(length(qs - vec3(0.2, 0.025, 0.5)), length(qs - vec3(0.31, 0.025, 0.54))), length(qs - vec3(0.41, 0.025, 0.47))) - 0.032);
  float thigh = sdEll(qs - vec3(0.32, 0.2, -0.22), vec3(0.15, 0.13, 0.25));
  float shin = sdRC(qs, vec3(0.42, 0.12, -0.38), vec3(0.47, 0.08, 0.02), 0.075, 0.055);
  vec3 fd = vec3(0.52, 0.025, 0.22);
  float foot = sdRC(qs, vec3(0.47, 0.03, -0.02), fd, 0.05, 0.035);
  foot = min(foot, min(min(sdCap(qs, fd, vec3(0.46, 0.02, 0.34), 0.02), sdCap(qs, fd, vec3(0.55, 0.02, 0.36), 0.02)), sdCap(qs, fd, vec3(0.63, 0.02, 0.3), 0.02)));
  foot = min(foot, min(min(length(qs - vec3(0.46, 0.025, 0.34)), length(qs - vec3(0.55, 0.025, 0.36))), length(qs - vec3(0.63, 0.025, 0.3))) - 0.03);
  float limbs = smin(smin(arms, fingers, K * 0.03), smin(smin(thigh, shin, K * 0.06), foot, K * 0.04), K * 0.02);
  skin = smin(skin, limbs, K * 0.08);
  skin = smin(skin, lid, K * 0.015);
  float eyes = length(e) - 0.1;
  float kerchief = max(max(smin(body, head, K * 0.15) - 0.018, abs(q.y - 0.26 - 0.1 * q.z) - 0.035), 0.05 - q.z);
  kerchief = smin(kerchief, max(sdRC(q, vec3(0.0, 0.29, 0.44), vec3(0.0, 0.17, 0.48), 0.07, 0.018), abs(q.z - 0.46) - 0.025) - 0.006, K * 0.02);
  vec3 gq = q - vec3(-0.43, 0.17, -0.08);
  float gourd = smin(length(gq) - 0.09, length(gq - vec3(0.0, 0.1, 0.0)) - 0.06, 0.04);
  float cork = sdCap(gq, vec3(0.0, 0.14, 0.0), vec3(0.0, 0.19, 0.0), 0.024);
  float d = min(min(skin, eyes), min(kerchief, min(gourd, cork)));
  float m = 40.0;
  if (sdEll(q - vec3(0.0, 0.14, 0.12), vec3(0.3, 0.14, 0.36)) < 0.0 && skin < limbs) m = 42.0;
  if (abs(q.y - my) < 0.009 && q.z > 0.05 && skin < limbs) m = 46.0;
  if (eyes < d + 0.002) m = e.z > 0.05 && length(vec2(e.x / 0.05, (e.y - 0.01) / 0.024)) < 1.0 ? 44.0 : 43.0;
  if (kerchief < d + 0.002) m = 45.0;
  if (gourd < d + 0.002) m = 47.0;
  if (cork < d + 0.002) m = 48.0;
  return vec2(d, m);
}

vec2 map(vec3 p) {
  vec2 res = vec2(p.y + 0.45, 1.0);
  float pl = plinth(p); if (pl < res.x) res = vec2(pl, 2.0);
  vec2 b = rat(p); if (b.x < res.x) res = b;
  b = cat(p); if (b.x < res.x) res = b;
  b = fennec(p); if (b.x < res.x) res = b;
  b = frog(p); if (b.x < res.x) res = b;
  return res;
}

vec3 normal(vec3 p) { const vec2 e = vec2(1.0, -1.0) * 0.0015; return normalize(e.xyy * map(p + e.xyy).x + e.yyx * map(p + e.yyx).x + e.yxy * map(p + e.yxy).x + e.xxx * map(p + e.xxx).x); }
vec2 trace(vec3 ro, vec3 rd, float far) { float t = 0.05; for (int k = 0; k < 180; k++) { vec2 h = map(ro + rd * t); if (h.x < 0.0006 * t) return vec2(t, h.y); t += h.x; if (t > far) break; } return vec2(-1.0, 0.0); }
float shadow(vec3 ro, vec3 rd) { float s = 1.0, t = 0.02; for (int k = 0; k < 48; k++) { float h = map(ro + rd * t).x; s = min(s, 12.0 * h / t); t += clamp(h, 0.01, 0.4); if (s < 0.01 || t > 8.0) break; } return clamp(s, 0.0, 1.0); }
// only what is nearer than h counts: the beasts' bounding balls must not ring the grass
float occlusion(vec3 p, vec3 n) { float o = 0.0, w = 1.0; for (int k = 1; k <= 5; k++) { float h = 0.04 * float(k); o += max(h - map(p + n * h).x, 0.0) * w; w *= 0.7; } return clamp(1.0 - 3.0 * o, 0.0, 1.0); }

vec3 sky(vec3 d) {
  vec3 c = mix(vec3(0.85, 0.9, 0.86), vec3(0.22, 0.5, 0.88), sqrt(max(d.y, 0.0)));
  float s = max(dot(d, SUN), 0.0);
  return c + vec3(1.0, 0.9, 0.7) * pow(s, 8.0) * 0.25;
}
vec3 C(float r, float g, float b) { return pow(vec3(r, g, b) / 255.0, vec3(2.2)); }
vec3 albedo(float m, vec3 p) {
  int k = int(m + 0.5);
  float n = vnoise(p.xz * 3.0) * 0.6 + vnoise(p.xz * 11.0) * 0.4;
  switch (k) {
    case 1: return mix(C(48.0, 82.0, 30.0), C(80.0, 112.0, 40.0), n);
    case 2: return p.y > -0.05 ? mix(C(90.0, 128.0, 50.0), C(120.0, 150.0, 62.0), n) : mix(C(120.0, 112.0, 104.0), C(150.0, 140.0, 128.0), vnoise(p.xy * 6.0 + p.z));
    case 10: return C(122.0, 106.0, 96.0);
    case 11: return C(232.0, 160.0, 160.0);
    case 12: return C(42.0, 30.0, 58.0);
    case 13: return C(250.0, 236.0, 200.0);
    case 14: return C(184.0, 168.0, 156.0);
    case 20: return mix(C(217.0, 138.0, 58.0), C(168.0, 92.0, 34.0), smoothstep(0.35, 0.8, sin(p.y * 30.0 + sin(p.x * 9.0 + p.z * 5.0) * 1.8)));
    case 21: return C(242.0, 232.0, 216.0);
    case 22: return C(232.0, 160.0, 160.0);
    case 23: return C(200.0, 224.0, 74.0);
    case 24: return C(20.0, 16.0, 24.0);
    case 30: return C(221.0, 170.0, 102.0);
    case 31: return C(246.0, 230.0, 200.0);
    case 32: return C(232.0, 168.0, 144.0);
    case 33: return C(42.0, 30.0, 58.0);
    case 34: return C(110.0, 90.0, 138.0);
    case 35: return C(106.0, 64.0, 40.0);
    case 36: return C(232.0, 192.0, 80.0);
    case 37: return C(122.0, 74.0, 42.0);
    case 40: return mix(C(110.0, 160.0, 64.0), C(62.0, 106.0, 42.0), smoothstep(0.55, 0.7, vnoise(p.xz * 9.0 + p.y * 5.0)));
    case 42: return C(230.0, 222.0, 158.0);
    case 43: return C(216.0, 224.0, 96.0);
    case 44: return C(20.0, 16.0, 24.0);
    case 45: return C(110.0, 90.0, 138.0);
    case 46: return C(58.0, 42.0, 48.0);
    case 47: return C(176.0, 128.0, 72.0);
    case 48: return C(106.0, 64.0, 40.0);
  }
  return vec3(1.0, 0.0, 1.0);
}
// how glossy: eyes and noses shine, the frog is wet, the buckle is gold
float gloss(int k) { return (k == 12 || k == 23 || k == 24 || k == 33 || k == 43 || k == 44) ? 1.0 : (k == 40 || k == 42 || k == 36) ? 0.6 : (k == 11 || k == 22) ? 0.25 : 0.0; }
bool furry(int k) { return k == 10 || k == 14 || (k >= 20 && k <= 21) || (k >= 30 && k <= 31); }
vec3 shade(vec3 p, vec3 rd, float m) {
  int k = int(m + 0.5);
  vec3 n = normal(p), a = albedo(m, p);
  float nl = dot(n, SUN), dif = furry(k) ? clamp((nl + 0.35) / 1.35, 0.0, 1.0) : max(nl, 0.0); // fur lets light wrap round a little
  float sh = dif > 0.0 ? shadow(p + n * 0.006, SUN) : 0.0, ao = occlusion(p, n);
  vec3 c = a * (vec3(1.0, 0.92, 0.8) * 2.3 * dif * sh + vec3(0.45, 0.6, 0.85) * (0.55 + 0.45 * n.y) * ao * 0.95 + vec3(0.3, 0.35, 0.15) * max(-n.y, 0.0) * ao * 0.4);
  float rim = pow(1.0 - max(dot(n, -rd), 0.0), 3.0);
  c += (furry(k) ? a * 0.9 + 0.15 : vec3(0.5, 0.6, 0.7)) * rim * ao * 0.3; // soft light round the edges: a fuzz on fur
  float g = gloss(k);
  if (g > 0.0) c += vec3(1.0) * pow(max(dot(reflect(rd, n), SUN), 0.0), 30.0 + 50.0 * g) * sh * g * 1.4;
  return c;
}

void main() {
  vec2 uv = (gl_FragCoord.xy * 2.0 - R) / R.y;
  vec3 rd = normalize(cam * vec3(uv * fov, -1.0)), ro = eye;
  vec2 h = trace(ro, rd, 60.0);
  vec3 c = h.x > 0.0 ? mix(shade(ro + rd * h.x, rd, h.y), sky(normalize(vec3(rd.x, 0.02, rd.z))), 1.0 - exp(-h.x * h.x * 0.0006)) : sky(rd);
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

// an orbit round a target; the buttons glide it to one beast, face on
const ALL = { x: 0, y: 0.5, z: 0, yaw: 0, pitch: 0.2, dist: 6.6 };
const goal = { ...ALL }, view = { ...ALL };
document.querySelectorAll("[data-f]").forEach((b) => b.addEventListener("click", () => {
  document.querySelectorAll("[data-f]").forEach((o) => o.classList.toggle("on", o === b));
  const f = BEASTS[b.dataset.f];
  Object.assign(goal, f ? { x: f[0], y: 0.45, z: f[1], yaw: f[2] + 0.35, pitch: 0.18, dist: 2.1 } : ALL);
}));
let drag = null;
canvas.addEventListener("pointerdown", (e) => { drag = [e.clientX, e.clientY]; canvas.setPointerCapture(e.pointerId); canvas.style.cursor = "grabbing"; });
canvas.addEventListener("pointerup", () => { drag = null; canvas.style.cursor = "grab"; });
canvas.addEventListener("pointermove", (e) => {
  if (!drag) return;
  goal.yaw -= (e.clientX - drag[0]) * 0.006; goal.pitch = Math.max(-0.05, Math.min(1.2, goal.pitch + (e.clientY - drag[1]) * 0.004));
  drag = [e.clientX, e.clientY];
});
canvas.addEventListener("wheel", (e) => { e.preventDefault(); goal.dist = Math.max(0.9, Math.min(12, goal.dist * Math.exp(e.deltaY * 0.001))); }, { passive: false });

const size = () => { const k = +$("#def").value; canvas.width = Math.round(canvas.clientWidth * devicePixelRatio * k); canvas.height = Math.round(canvas.clientHeight * devicePixelRatio * k); gl.viewport(0, 0, canvas.width, canvas.height); };
addEventListener("resize", size);
$("#def").addEventListener("change", size);
size();

const place = () => {
  const cp = Math.cos(view.pitch), back = [Math.sin(view.yaw) * cp, Math.sin(view.pitch), Math.cos(view.yaw) * cp];
  const right = [back[2], 0, -back[0]].map((v) => v / Math.hypot(back[0], back[2])), up = [back[1] * right[2] - back[2] * right[1], back[2] * right[0] - back[0] * right[2], back[0] * right[1] - back[1] * right[0]];
  gl.uniformMatrix3fv(u.cam, false, [...right, ...up, ...back]);
  gl.uniform3f(u.eye, view.x + back[0] * view.dist, view.y + back[1] * view.dist, view.z + back[2] * view.dist);
};
let last = performance.now(), avg = 16, T = 0;
const frame = (now) => {
  const dt = Math.min(0.05, (now - last) / 1000); last = now; T += dt;
  const k = 1 - Math.exp(-dt * 6);
  for (const key in view) view[key] += (goal[key] - view[key]) * k;
  place();
  gl.uniform2f(u.R, canvas.width, canvas.height);
  gl.uniform1f(u.T, T); gl.uniform1f(u.K, +$("#fondu").value); gl.uniform1f(u.fov, Math.tan((40 * Math.PI) / 360));
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  avg += (dt * 1000 - avg) * 0.05;
  $("#ms").textContent = `${canvas.width}×${canvas.height} px · ${avg.toFixed(1)} ms par image · ${Math.round(1000 / avg)} i/s`;
  requestAnimationFrame(frame);
};
requestAnimationFrame(frame);
// for the tests: one frame, the GPU waited for; snap() jumps the camera to its goal at once
window.bench = (n = 30) => { const px = new Uint8Array(4), t0 = performance.now(); for (let k = 0; k < n; k++) { gl.drawArrays(gl.TRIANGLES, 0, 3); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); } return (performance.now() - t0) / n; };
window.snap = (g) => { Object.assign(goal, g); Object.assign(view, goal); };
window.goal = goal;
