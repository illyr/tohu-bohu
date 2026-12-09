#version 300 es
#ifndef GAME
#define GAME 0
#endif
#ifndef GRIN
#define GRIN 0
#endif
#ifndef SP
#define SP -1
#endif
precision highp float;
uniform vec2 R, OFF; uniform vec3 eye; uniform mat3 cam; uniform float T, K, fov;
uniform int LIVE; // which heroes are alive (a bit each): the living program draws them, the dying one the others (DEAD)
uniform vec3 LO, LX, LY; uniform float LT; uniform highp sampler2D SM; // the sun's view (smPass): its origin, its half box across, its texel in m (0: nothing in it)
uniform float SK; // the stumps' size, 1 in the world (unset, 0, reads as 1), bigger on the HUD doll to be seen
uniform int lost[8], hN[8], npud, pickMode, ZERO; uniform vec4 die[8], pud[12], pq[12]; uniform float ua[8]; uniform vec3 pro, prd; uniform highp sampler2D HT;
uniform int hR[48]; uniform vec4 HS[48]; // per hero and piece: its hits' range in the row (start | end << 8), and a ball round what sticks out of them
uniform vec4 CB[8], CE[8]; uniform highp sampler3D SDF; uniform int bakeI, bakeZ; // the settled dead, measured once: per hero the grid's centre and half size in its frame, and the margin to take off (0: no grid)
uniform vec3 KD[8]; // per dying hero: toward its killer, in its frame (0: none; the eyes left behind stare at it)
uniform vec4 KB[8], FL[8], BT[48]; uniform int pk[12]; // per hero: its lean (direction x z, angle), its flash (colour, strength), where a blast throws each piece (x y z, height); per puddle: 1 blood
uniform vec4 EC[8], FH[8], FW[8]; // per hero: its region colour (display), its fire's middle (world) and seed, its fire's width, height, strength and beam's height
uniform mat3x4 F[48], HM[8]; // per hero and piece: from the hero's frame (its units) to the piece's, rows [M | t] (its pose); per hero: from the world to its frame (metres)
uniform vec4 HB[32]; // the heroes' balls in the world, four a hero (its parts, as they fall), radius 0 if unused
out vec4 o;
#if GAME
uniform float FPW; // the weapon's scale in the paws in the eye (0, unset, reads as 1)
uniform int fly[8]; // the cut pieces flying off, thrown by the game where it likes (a bit a piece, 1..5; their frames in F); 64: the player's paws in the first person, nothing else
uniform vec3 SUN; uniform vec3 FOGC; uniform vec2 FOGR; uniform float CN, CF; // in the game (jeu/heros.js): its sun, its fog (colour, near, far), its camera's near and far
vec3 tone(vec3 c); // and its film curve, written by the game
#else
const vec3 SUN = normalize(vec3(-0.45, 0.75, 0.55));
#endif
const vec3 PAL[@NPAL@] = vec3[](@PAL@);
const vec3 PROP[@NPAL@] = vec3[](@PROP@);
@NOMS@
// ZERO stays 0: a loop bounded by it is not unrolled, so map is written once per caller
bool FPV = false; float WS = 1.0; // drawing the player's paws in the eye, and their weapon's scale there (flung)
int HI, HN; float UT; bool XE = false; float XG = 0.0; // the hero being drawn: its row of hits, its clock, dead or not; XG: 1e3 once its eyes have popped out (no X left on the face)
#if DEAD
float SUR = 0.0; // the surprise at the end of the stun (user 03/12: underreaction, then it understands): its eyes 30 % bigger, an « o » mouth, kept as it falls
#define EYEUP(d, x) ((d) - SUR * (x))
#else
#define EYEUP(d, x) (d)
#endif
// which heroes map looks at: only those whose balls the ray (or the point) comes near, the others cannot change what it sees
uint MASK = 255u;
const float CT = 0.03; // under this distance (world), the grid is not trusted: the body is measured. Above every hit test
// pen: how wide round a ball still counts, along the ray (a soft shadow's penumbra)
#if SP >= 0
const int HB0 = SP * 4, HBN = 4; // one species a program (heros.js): its own four balls alone
#else
const int HB0 = 0, HBN = 32;
#endif
uint sel(uint m) {
#if SP >= 0
  m &= 1u << uint(SP);
#endif
#if DEAD
  return m & ~uint(LIVE) & 255u;
#else
  return m & uint(LIVE);
#endif
}
uint rayMask(vec3 ro, vec3 rd, float far, float pen) {
  uint m = 0u;
  for (int k = HB0 + ZERO; k < HB0 + HBN; k++) { vec4 b = HB[k]; if (b.w <= 0.0) continue; vec3 oc = b.xyz - ro; float tc = clamp(dot(oc, rd), 0.0, far); if (length(oc - rd * tc) < b.w + (tc + b.w) * pen) m |= 1u << uint(k >> 2); }
  return sel(m);
}
uint pointMask(vec3 p, float r) { uint m = 0u; for (int k = HB0 + ZERO; k < HB0 + HBN; k++) { vec4 b = HB[k]; if (b.w > 0.0 && length(p - b.xyz) < b.w + r) m |= 1u << uint(k >> 2); } return sel(m); }

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vnoise(vec2 p) { vec2 i = floor(p), f = fract(p), u = f * f * (3.0 - 2.0 * f); return mix(mix(hash(i), hash(i + vec2(1, 0)), u.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), u.x), u.y); }
float smin(float a, float b, float k) { if (k <= 0.0) return min(a, b); float h = max(k - abs(a - b), 0.0) / k; return min(a, b) - h * h * k * 0.25; }
float smax(float a, float b, float k) { return -smin(-a, -b, k); }
float sq(float x) { return x * x; }
vec2 S(vec2 a, float d, float m, float k) { return vec2(smin(a.x, d, k), d < a.x ? m : a.y); }
vec2 S2(vec2 a, vec2 b, float k) { return vec2(smin(a.x, b.x, k), b.x < a.x ? b.y : a.y); }
float sdEll(vec3 p, vec3 r) { float k0 = length(p / r), k1 = length(p / (r * r)); return k0 * (k0 - 1.0) / k1; }
float sdRBox(vec3 p, vec3 b, float r) { vec3 q = abs(p) - b + r; return length(max(q, 0.0)) + min(max(q.x, max(q.y, q.z)), 0.0) - r; }
float sdRC(vec3 p, vec3 a, vec3 b, float r1, float r2) {
  vec3 ba = b - a; float l2 = dot(ba, ba), rr = r1 - r2, a2 = l2 - rr * rr, il2 = 1.0 / l2;
  vec3 pa = p - a; float y = dot(pa, ba), z = y - l2; vec3 xv = pa * l2 - ba * y;
  float x2 = dot(xv, xv), y2 = y * y * l2, z2 = z * z * l2, k = sign(rr) * rr * rr * x2;
  if (sign(z) * a2 * z2 > k) return sqrt(x2 + z2) * il2 - r2;
  if (sign(y) * a2 * y2 < k) return sqrt(x2 + y2) * il2 - r1;
  return (sqrt(x2 * a2 * il2) + y * rr) * il2 - r1;
}
// a cylinder or a cone frustum, half height h, radius r1 at the bottom and r2 at the top (Inigo Quilez's)
float sdCCone(vec3 p, float h, float r1, float r2) {
  vec2 q = vec2(length(p.xz), p.y), k1 = vec2(r2, h), k2 = vec2(r2 - r1, 2.0 * h);
  vec2 ca = vec2(q.x - min(q.x, (q.y < 0.0) ? r1 : r2), abs(q.y) - h), cb = q - k1 + k2 * clamp(dot(k1 - q, k2) / dot(k2, k2), 0.0, 1.0);
  float s = (cb.x < 0.0 && ca.y < 0.0) ? -1.0 : 1.0;
  return s * sqrt(min(dot(ca, ca), dot(cb, cb)));
}
#if GRIN
// the feats' leer (grinCode): v turned by -a
vec2 rot2(vec2 v, float a) { float c = cos(a), s = sin(a); return vec2(c * v.x + s * v.y, -s * v.x + c * v.y); }
// a lid: the cap of the ellipsoid (centre c, radii r) round the eye above the line at k·r.y, in the eye turned by tilt; lidLo: below -k·r.y
vec2 lid(vec3 q, vec2 a, vec3 c, vec3 r, float tilt, float k, float m) { vec3 e = q - c; return S(a, max(sdEll(e, r), k * r.y - rot2(e.xy, tilt).y), m, 0.012); }
vec2 lidLo(vec3 q, vec2 a, vec3 c, vec3 r, float tilt, float k, float m) { vec3 e = q - c; return S(a, max(sdEll(e, r), rot2(e.xy, tilt).y + k * r.y), m, 0.012); }
// a brow 12 mm proud of the skin (hx: the head there, z0: only on its front): middle c, half length l, half thickness th at its thick end (toward the nose), arch A, turned by tilt
vec2 brow(vec3 q, vec2 a, float hx, vec2 c, float l, float th, float A, float tilt, float side, float z0, float m) {
  vec2 p = rot2(q.xy - c, tilt); float s = clamp(side * p.x / l, -1.0, 1.0);
  float d2 = max(abs(p.y - A * (1.0 - s * s)) - th * mix(1.0, 0.15, s * 0.5 + 0.5), abs(p.x) - l) * 0.7;
  return S(a, max(d2, max(hx - 0.012, z0 - q.z)), m, 0.0);
}
// the mouth's edges across it (s: -1 left corner, 1 right corner, the right one higher)
float gU(float s, float h, float up) { float t = s * 0.5 + 0.5; return -0.3 * t * (1.0 - t) * h + t * t * up; }
float gL(float s, float h, float up) { float t = s * 0.5 + 0.5; return t * t * up - 0.85 * h * (1.0 - s * s) * (1.0 + 0.2 * s); }
// a wide lopsided mouth dug 3 cm into the skin (in its normal's way, so it follows the face), uneven white teeth hanging from its upper edge flush with the lips, a tongue low in it
vec2 grinMouth(vec3 q, vec2 a, float hx, vec2 M, float W, float z0, float dark) {
  float h = min(W * 0.34, 0.075), up = h * 0.53, D = 0.03; vec2 p = q.xy - M; float s = clamp(p.x / (W * 0.5), -1.0, 1.0), front = z0 - q.z;
  float m2 = max(max(max(gL(s, h, up) - p.y, p.y - gU(s, h, up)) * 0.6, abs(p.x) - W * 0.5), front);
  float cut = min(-m2, hx + D); if (cut > a.x) a = vec2(cut, dark);
  float n = max(8.0, floor(W / 0.026 + 0.5)), sp = 0.8 * W / n, i = clamp(floor(((s * 0.5 + 0.5) - 0.1) / 0.8 * n), 0.0, n - 1.0); // one tooth every ~2.6 cm
  float sc = (0.1 + 0.8 * (i + 0.5) / n) * 2.0 - 1.0, top = gU(sc, h, up), th = min(sp * (1.25 + 0.3 * sin(i * 2.7)), (top - gL(sc, h, up)) * 0.7); // never hanging out of a thin corner
  vec2 b = abs(p - vec2(sc * W * 0.5, top - th * 0.5 + 0.002)) - vec2(sp * 0.45, th * 0.5) + 0.003;
  a = S(a, max(max(length(max(b, 0.0)) + min(max(b.x, b.y), 0.0) - 0.003, hx + 0.003), front), TEETH, 0.0);
  vec2 g = (p - vec2(W * 0.06, -h * 0.52)) / vec2(W * 0.15, h * 0.2);
  return S(a, max(max((length(g) - 1.0) * min(W * 0.15, h * 0.2), hx + D * 0.6), front), TONGUE, 0.0);
}
#endif
// a dead eye: two crossed bars in the xy plane
float sdX(vec3 p, float s) { vec2 r = vec2(p.x + p.y, p.x - p.y) * 0.7071; vec3 h = vec3(s, s * 0.24, s * 0.4); return min(sdRBox(vec3(r, p.z), h, s * 0.18), sdRBox(vec3(r.y, r.x, p.z), h, s * 0.18)); }
vec3 yaw(vec3 q, float a) { float c = cos(a), s = sin(a); return vec3(c * q.x - s * q.z, q.y, s * q.x + c * q.z); }
vec3 roll(vec3 q, float a) { float c = cos(a), s = sin(a); return vec3(c * q.x - s * q.y, s * q.x + c * q.y, q.z); }
vec3 rx(vec3 q, float a) { float c = cos(a), s = sin(a); return vec3(q.x, c * q.y - s * q.z, s * q.y + c * q.z); }
float plinth(vec3 p) { vec2 d = vec2(length(p.xz * vec2(@PLINTH@, 1.6)) - 5.6, abs(p.y + 0.18) - 0.06); return (min(max(d.x, d.y), 0.0) + length(max(d, 0.0)) - 0.12) * 0.6; }
// a cartoon bone sticking out of a cut: a shaft from inside the flesh along d, ending in two knobs
float boneOut(vec3 l, vec3 d, float r) {
  vec3 tip = d * r, s = normalize(cross(d, abs(d.y) > 0.9 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0))) * r * 0.24;
  return min(sdRC(l, -d * r * 0.4, tip, r * 0.25, r * 0.21), min(length(l - tip - s), length(l - tip + s)) - r * 0.21);
}
// the flesh round it: a round cushion bulging out of the cut
float fleshOut(vec3 l, vec3 d, float r) { return sdRC(l, -d * r * 0.3, d * r * 0.15, r * 0.62, r * 0.5); }
float stump(int c, bool core) { return c == 1 ? (core ? BONE : WOUND) : c == 2 ? (core ? BONE : ICE) : c == 3 ? (core ? BONE : ACIDB) : (core ? EMBER : CHAR); }

// the wounds on one piece, l in that piece's frame. Holes and cuts carve, things stuck add, burns and frost paint.
// Long things stuck in (quills, shards, harpoons) are always measured exactly: a rough bound round them darkened the ground in rings, through the shadows.
// Small ones (blisters, crystals) only shorten the step by their reach when far.
// the owl's tattoo quill (user 05/12): a pictogram per piece, in a 2-unit box, strokes as 2D distances
float sg(vec2 p, vec2 a, vec2 b) { vec2 pa = p - a, ba = b - a; return length(pa - ba * clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0)); }
float eo(vec2 p, vec2 r) { return abs((length(p / r) - 1.0) * min(r.x, r.y)); } // an ellipse's outline
float picto(int pc, vec2 p) {
  if (pc == 1) { vec2 m = vec2(abs(p.x), p.y); // the head: a handlebar moustache and one brow across both eyes
    float d = min(min(sg(m, vec2(0.0, -0.3), vec2(0.42, -0.44)), sg(m, vec2(0.42, -0.44), vec2(0.76, -0.36))), min(sg(m, vec2(0.76, -0.36), vec2(0.9, -0.1)), sg(m, vec2(0.9, -0.1), vec2(0.76, 0.0))));
    d -= 0.06 * max(0.0, 1.0 - m.x * 2.5); // fat in its middle
    return min(d, max(abs(p.y - 0.95 - 0.08 * sin(p.x * 7.0) + 0.1 * p.x * p.x) - 0.05, abs(p.x) - 0.82)); }
  if (pc == 0) { float r = length(p); return min(min(abs(r - 0.85), abs(r - 0.5)), max(r - 0.18, 0.0)); } // the torso: a target
  if (pc == 3) return min(min(eo(p - vec2(0.0, -0.58), vec2(0.66, 0.22)), eo(p - vec2(0.04, -0.24), vec2(0.46, 0.18))), min(min(eo(p - vec2(0.08, 0.04), vec2(0.28, 0.15)), sg(p, vec2(0.18, 0.16), vec2(0.06, 0.34))), // the left arm: a heap of dung, steaming
    min(max(abs(p.x + 0.3 - 0.07 * sin(p.y * 13.0)), abs(p.y - 0.7) - 0.22), max(abs(p.x - 0.42 - 0.07 * sin(p.y * 13.0 + 2.0)), abs(p.y - 0.66) - 0.2))));
  if (pc == 2) { float r = length(p - vec2(0.18, 0.08)); // the right arm: a snail, its shell rolled up, its feelers out
    float d = min(min(abs(r - 0.5), abs(r - 0.26)), max(r - 0.07, 0.0));
    d = min(d, min(sg(p, vec2(-0.82, -0.45), vec2(0.8, -0.45)), sg(p, vec2(-0.82, -0.45), vec2(-0.72, -0.12))));
    return min(d, min(min(sg(p, vec2(-0.72, -0.12), vec2(-0.9, 0.24)), sg(p, vec2(-0.72, -0.12), vec2(-0.56, 0.26))), min(length(p - vec2(-0.9, 0.24)), length(p - vec2(-0.56, 0.26))) - 0.05)); }
  if (pc == 5) { vec2 b = abs(p - vec2(0.06, 0.28)) - vec2(0.38, 0.3); // the left leg: a thumb down
    float d = abs(length(max(b, 0.0)) + min(max(b.x, b.y), 0.0) - 0.08);
    d = min(d, abs(sg(p, vec2(-0.2, -0.05), vec2(-0.2, -0.78)) - 0.13));
    return min(d, min(sg(p, vec2(0.02, 0.4), vec2(0.4, 0.4)), sg(p, vec2(0.02, 0.18), vec2(0.4, 0.18)))); }
  vec2 m = vec2(abs(p.x), p.y) - vec2(0.36, 0.12); m = vec2(m.x * 0.97 - m.y * 0.24, m.x * 0.24 + m.y * 0.97); // the right leg: a dunce's donkey ears
  return min(min(eo(m, vec2(0.22, 0.72)), eo(m + vec2(0.0, 0.08), vec2(0.08, 0.44))), sg(p, vec2(-0.62, -0.72), vec2(0.62, -0.72)));
}
vec2 hurt(vec2 a, vec3 l, int pc, float off) {
  int rg = hR[HI * 6 + pc];
  for (int s = rg & 255; s < (rg >> 8); s++) { // the row is sorted by piece; i, the hit's rank among all, seeds its noise
    vec4 A = texelFetch(HT, ivec2(s * 3, HI), 0);
    int code = int(A.w + 0.5), kind = (code / 8) % 16, i = code / 128;
    vec4 B = texelFetch(HT, ivec2(s * 3 + 1, HI), 0), C3 = texelFetch(HT, ivec2(s * 3 + 2, HI), 0);
    vec3 P = A.xyz, D = B.xyz, U = C3.xyz, W = cross(D, U), r = l - P;
    float age = T - B.w, sz = C3.w, e = length(r), al = dot(r, D), pd = length(r - D * al);
    if (kind == 0 || kind == 8 || kind == 9) { // a hole right through, along the shot
      float rad = kind == 0 ? 0.022 : kind == 9 ? 0.03 : sz;
      if (pd < rad + 0.05) { a.x = max(a.x, rad - pd); if (pd < rad * 1.5 + 0.006) a.y = off + (kind == 8 ? FROST : WOUND);
        if (kind == 8 && pc == 0 && pd < rad) { vec3 Wr = normalize(cross(D, vec3(0.0, 1.0, 0.0)) + 1e-4), Ur = cross(Wr, D); // the ribs across the gape, level, just under the skin, broken off at its rim
          for (int k = 0; k < 4; k++) { float v = (float(k) - 1.5) * rad * 0.46, hw = sqrt(max(rad * rad - v * v, 0.0)) * (k == 1 ? 0.55 : 1.0); vec3 c = P + Ur * v + D * 0.035;
            a = S(a, sdRC(l, c - Wr * hw, c + Wr * (k == 2 ? hw * 0.4 : hw), 0.012, 0.01), off + BONE, 0.004); } } }
      if (kind == 0) { float rr = 0.025 * clamp(1.0 - age / 5.0, 0.0, 1.0); // the shard, stuck, melting away
        if (rr > 0.002) a = S(a, sdRC(l, P - D * 0.09, P + D * 0.04, rr, rr * 0.15), off + ICE, 0.0); }
      if (kind == 8) { // the harpoon through the gape, its ice head out the back
        a = S(a, sdRC(l, P - D * 0.9, P + D * 0.85, 0.025, 0.025), off + WOODC, 0.0); a = S(a, sdRC(l, P + D * 0.82, P + D * 1.1, 0.06, 0.006), off + ICE, 0.0); }
    } else if (kind == 1) { // a quill stuck in, a ring of blood round it
      if (e < 0.028) a.y = off + WOUND; a = S(a, sdRC(l, P - D * 0.3, P + D * 0.03, 0.02, 0.003), off + QUILLC, 0.0); // as thick as the shot itself (0.012 went under a pixel on the HUD doll, audit 03/12)
    } else if (kind == 2) { // a slit, across the side axis
      if (e < 0.1 * sz + 0.03) { float h = sdEll(vec3(dot(r, U), dot(r, W), al), vec3(0.09, 0.014, 0.04) * sz); a.x = max(a.x, -h); if (h < 0.012) a.y = off + (al > 0.022 * sz && (pc != 0 || fract(l.y * 18.0) < 0.45) ? BONE : WOUND); } // at its bottom, the bone (on the chest, ribs)
    } else if (kind == 3) { // a burn spreading, embers glowing in it a while
      float rb = (0.05 + 0.1 * clamp(age / 1.5, 0.0, 1.0)) * sz;
      if (e < rb * 1.3) { float n = vnoise(l.xy * 30.0 + l.z * 11.0 + float(i)); if (e < rb * (0.75 + 0.5 * n)) a.y = off + (n > 0.7 && age < 8.0 ? EMBER : CHAR); }
    } else if (kind == 4) { // a dent, bruised
      float Rr = 0.06 * sz;
      if (e < Rr * 1.6) { a.x = smax(a.x, -(length(r + D * Rr * 0.55) - Rr), 0.015); if (e < Rr * 1.3) a.y = off + BRUISE; }
    } else if (kind == 5) { // acid digging a pit down to the bone, blisters bubbling round
      float rp = mix(0.03, 0.06, clamp(age, 0.0, 1.0)) * sz;
      if (e < rp + 0.06) {
        a.x = max(a.x, rp - e); if (e < rp + 0.015) a.y = off + (al > rp * 0.45 ? BONE : ACIDB);
        for (int k = 0; k < 3; k++) { float an = float(k) * 2.094 + float(i); a = S(a, length(l - P - (U * cos(an) + W * sin(an)) * (rp + 0.022) + D * 0.004) - 0.012 * (1.0 + 0.3 * sin(T * 6.0 + an * 3.0)), off + ACID, 0.01); }
      } else a.x = min(a.x, e - rp - 0.04);
    } else if (kind == 6) { // frost spreading, three ice crystals out of the wound
      float rf = 0.22 * clamp(age / 0.8, 0.0, 1.0) * sz;
      if (e < rf * 1.2 && e < rf * (0.8 + 0.4 * vnoise(l.xy * 18.0 + l.z * 7.0))) a.y = off + FROST; // paint only: no bound needed
      if (e < 0.14) for (int k = 0; k < 3; k++) { float an = float(k) * 2.094; vec3 s = U * cos(an) + W * sin(an), c = P + s * 0.03; a = S(a, sdRC(l, c + D * 0.01, c + normalize(s * 0.8 - D) * 0.08 * min(age / 0.3 + 0.2, 1.0), 0.018, 0.002), off + ICE, 0.0); }
      else a.x = min(a.x, e - 0.12);
    } else if (kind == 10) { // the voodoo doll's pin (user 05/12): a third of it in the body, a round head, a ring of blood round it, a drop running down
      float ring = 0.026 + 0.012 * vnoise(vec2(dot(r, U), dot(r, W)) / max(e, 1e-4) * 1.7 + float(i) * 3.1), run = 0.075 * clamp(age / 2.5, 0.0, 1.0);
      vec3 dn = normalize(vec3(0.0, -1.0, 0.0) + D * D.y + 1e-4); float dl = dot(r, dn), dw = length(r - dn * dl - D * al);
      if (e < ring) a.y = off + (e < 0.016 ? BLOODP : WOUND);
      if (abs(al) < 0.03 && ((dl > 0.0 && dl < run && dw < 0.007 * (1.0 - 0.4 * dl / 0.075)) || (run > 0.01 && length(r - dn * run - D * al) < 0.0095))) a.y = off + WOUND;
      a = S(a, sdRC(l, P - D * 0.107, P + D * 0.053, 0.0055, 0.0035), off + PINSTEEL, 0.0); a = S(a, length(l - P + D * 0.117) - 0.019, off + PINHEAD, 0.0);
    } else if (kind == 11) { // the rabid squirrel's bite (user 05/12): a chunk of flesh torn out, the teeth's scallops round its rim, raw meat inside, blood round it and running
      if (e < 0.11) {
        vec3 q = vec3(dot(r, U), dot(r, W), al);
        float h = sdEll(q - vec3(0.0, 0.0, 0.008), vec3(0.04, 0.028, 0.026));
        for (int k = 0; k < 6; k++) { float an = float(k) * 1.0472 + float(i) * 0.7; h = min(h, length(q - vec3(cos(an) * 0.037, sin(an) * 0.027, 0.002)) - 0.0085 - 0.003 * hash(vec2(float(k), float(i)))); } // the tooth marks, uneven
        a.x = max(a.x, -h);
        float n = vnoise(vec2(dot(r, U), dot(r, W)) / max(e, 1e-4) * 1.9 + float(i) * 2.3), run = 0.09 * clamp(age / 3.0, 0.0, 1.0);
        vec3 dn = normalize(vec3(0.0, -1.0, 0.0) + D * D.y + 1e-4); float dl = dot(r, dn), dw = length(r - dn * dl - D * al);
        if (h < 0.004) a.y = off + (al > 0.02 ? BLOODP : al > 0.009 ? WOUND : GUTS); // the meat, darker deep in
        else if (h < 0.01 + 0.012 * n) a.y = off + BLOODP; // a smear round the rim
        if (abs(al) < 0.03 && h > 0.0 && ((dl > 0.0 && dl < run && dw < 0.009 * (1.0 - 0.4 * dl / 0.09)) || (run > 0.012 && length(r - dn * run - D * al) < 0.011))) a.y = off + WOUND;
      }
    } else if (kind == 12) { // the walrus' wind-up dentures (user 05/12): its two tusks' deep holes side by side, the small teeth's arc under them, bruised round, blood running from each hole
      if (e < 0.11) {
        vec2 s2 = vec2(dot(r, U), dot(r, W)); float n = vnoise(s2 / max(e, 1e-4) * 1.6 + float(i) * 1.9), h = 1e3;
        for (int k = 0; k < 2; k++) h = min(h, max(length(s2 - vec2(k == 0 ? -0.026 : 0.024, 0.014)) - 0.011, al - 0.06)); // the tusks, 6 cm in
        for (int k = 0; k < 5; k++) { float an = (float(k) - 2.0) * 0.36; h = min(h, length(vec3(s2 - vec2(sin(an) * 0.05, 0.036 - cos(an) * 0.05), al)) - 0.0075); } // the little teeth
        a.x = max(a.x, -h);
        if (h < 0.003) a.y = off + (al > 0.012 ? BLOODP : WOUND); else if (h < 0.009) a.y = off + WOUND; else if (e < 0.05 + 0.015 * n) a.y = off + BRUISE;
        vec3 dn = normalize(vec3(0.0, -1.0, 0.0) + D * D.y + 1e-4); float run = 0.08 * clamp(age / 2.5, 0.0, 1.0);
        for (int k = 0; k < 2; k++) { vec3 r2 = r - U * (k == 0 ? -0.026 : 0.024) - W * 0.014; float dl = dot(r2, dn), dw = length(r2 - dn * dl - D * dot(r2, D));
          if (abs(al) < 0.03 && ((dl > 0.0 && dl < run && dw < 0.006) || (run > 0.01 && length(r2 - dn * run - D * dot(r2, D)) < 0.008))) a.y = off + WOUND; }
      }
    } else if (kind == 13) { // the owl's tattoo (user 05/12): a pictogram for an insult, its own per piece, cut as a red groove with dark lips, drawn left to right in half a second, a drop running
      float g = 0.05 * (pc == 0 ? 2.0 : pc == 1 ? 1.4 : FPV ? 0.65 : 1.05), w = FPV ? 0.14 : 0.11; // in the eye smaller and bolder, wrapping round the edges: Glagla's flippers are thin (user 05/12) // big enough to read across the arena (face shots 05/12)
      vec3 up = normalize(vec3(0.0, 1.0, 0.0) - D * D.y + 1e-4) * (FPV ? -1.0 : 1.0), rt = cross(D, up); vec2 p2 = vec2(dot(r, rt), dot(r, up)) / g; // in the eye the forearm points away, its shoulder down the screen: a half turn, or the snail and the dung read upside down (user 05/12)
      if (al > (FPV ? -0.05 : -0.02) && al < (FPV ? 0.1 : 0.045) && max(abs(p2.x), abs(p2.y)) < 1.4 && p2.x < age * 4.4 - 1.1) {
        float d = picto(pc, p2);
        if (d < w * 2.2 && d >= w) a.y = off + TRAW; // raw skin round the lines, bleeding (user 05/12: the outline red for the blood, not a white canvas)
        if (d < w) { a.x = max(a.x, -max((d - w) * g, al - 0.0025)); a.y = off + (d < w * 0.7 ? (pc == 1 ? TMOUST : pc == 0 ? TTARGET : pc == 3 ? TDUNG : pc == 2 ? TSNAIL : pc == 5 ? TTHUMB : TEARS) : BLOODP); } // each drawing in its own colour, its groove's lips dark blood
      }
      vec3 dn = -up, r2 = r + up * g * 0.85; float dl = dot(r2, dn), dw = length(r2 - dn * dl - D * dot(r2, D)), run = 0.06 * clamp((age - 0.5) / 2.5, 0.0, 1.0);
      if (abs(al) < 0.03 && ((dl > 0.0 && dl < run && dw < 0.005) || (run > 0.01 && length(r2 - dn * run - D * dot(r2, D)) < 0.0075))) a.y = off + WOUND;
    } else if (kind == 7) { // the harpoon's shaft, stuck
      a = S(a, sdRC(l, P + D * 0.04, P - D * 0.85, 0.02, 0.02), off + WOODC, 0.0);
    }
  }
  return a;
}

// ---- deaths. A dead body in up to three parts: each part is the body seen through a move (falling, rolling, squashed), kept to its side of a cut.
// G = (height, back, front, the height to cut in two), G2 = (half width, a third of the torso)
float squash(int dk, float t) { return dk == 8 ? 1.0 - 0.88 * smoothstep(0.0, 2.0, t) : dk == 9 ? 1.0 - 0.9 * clamp(t / 0.12, 0.0, 1.0) : 1.0; }
// falling on its back (dir 1) or face (-1) round a pivot on the ground at z
vec3 fallq(vec3 q, float t, float dir, float z, float delay, float dur) { vec3 P = vec3(0.0, 0.0, z); return rx(q - P, dir * 1.5708 * sq(clamp((t - delay) / dur, 0.0, 1.0))) + P; }
vec3 dpart(vec3 q, int dk, float t, int j, vec4 G, vec2 G2, out float clip, out float ks) {
  clip = -1e3; ks = 1.0;
  if (dk == 1) return fallq(q, t, -1.0, G.z, 0.1, 0.7);
  if (dk == 2) return fallq(q, t, 1.0, -G.y, 0.05, 0.35);
  if (dk == 3 || dk == 10) return fallq(q, t, 1.0, -G.y, dk == 3 ? 0.2 : 0.35, 0.7);
  if (dk == 5) { // in two at the waist: the legs topple forward, the top folds back and drops
    if (j == 0) { vec3 r = fallq(q, t, -1.0, G.z, 0.9, 0.6); clip = r.y - G.w; return r; }
    vec3 P = vec3(0.0, G.w, -G.y), r = rx(q + vec3(0.0, G.w * sq(clamp((t - 0.3) / 0.35, 0.0, 1.0)), 0.0) - P, 1.5 * smoothstep(0.05, 0.5, t)) + P;
    clip = G.w - r.y; return r;
  }
  if (dk == 6) { // in three slices: the middle falls back, the sides roll away
    if (j == 1) { vec3 r = fallq(q, t, 1.0, -G.y, 0.15, 0.6); clip = abs(r.x) - G2.y; return r; }
    float sg = j == 0 ? 1.0 : -1.0; vec3 P = vec3(sg * G2.x, 0.0, 0.0), r = roll(q - P, sg * 1.55 * sq(clamp((t - 0.05) / 0.55, 0.0, 1.0))) + P;
    clip = G2.y - sg * r.x; return r;
  }
  if (dk == 8 || dk == 9) { // melting or flattened: shorter, wider, wobbling while it melts
    float kk = squash(dk, t), w = 1.0 + (1.0 - kk) * (dk == 8 ? 0.9 : 0.6); ks = kk * (dk == 8 ? 0.8 : 1.0);
    vec3 r = vec3(q.x / w, q.y / kk, q.z / w); if (dk == 8) r.x += sin(q.y * 9.0 + t * 5.0) * 0.03 * (1.0 - kk); return r;
  }
  return q;
}
vec2 dpaint(vec2 b, vec3 qj, float clip, int dk, float t, vec4 G, vec2 G2) {
  if (clip > b.x) b = vec2(clip, vnoise(qj.xy * 17.0 + qj.z * 13.0) > 0.62 ? GUTS : WOUND); // the cut face (its bones: cutBones)
  if (dk == 4) { // ice climbs up, then cracks
    float n = vnoise(qj.xy * 7.0 + qj.z * 3.0);
    if (qj.y < G.x * 1.15 * smoothstep(0.0, 0.5, t) + (n - 0.5) * 0.1) { b = vec2(b.x - 0.012, ICE); if (t > 1.0 && abs(vnoise(qj.xy * 13.0 + qj.z * 5.0 + 3.0) - 0.5) < 0.035 * smoothstep(1.0, 1.6, t)) b.y = CRACK; }
  }
  if (dk == 7) { // charred from the feet up, then crumbling from the top
    float n = vnoise(qj.xy * 16.0 + qj.z * 7.0), top = G.x * 1.1 * (1.0 - smoothstep(1.3, 2.6, t)) + (vnoise(qj.xz * 9.0) - 0.5) * 0.15;
    if (qj.y < G.x * 1.15 * smoothstep(0.0, 0.6, t)) b.y = n > 0.7 ? EMBER : CHAR;
    if (qj.y - top > b.x) b = vec2(qj.y - top, n > 0.5 ? EMBER : CHAR);
  }
  if (dk == 8 && vnoise(qj.xy * 9.0 + qj.z * 4.0) < smoothstep(0.0, 1.6, t) * 0.9) b.y = GOO;
  return b;
}
// what a melted hero leaves: a skull, two crossed bones, two eyes, the scarf, rising out of the puddle
vec2 remains(vec3 q, float t) {
  vec3 r = q - vec3(0.0, mix(-0.25, 0.0, smoothstep(1.0, 2.2, t)), 0.0);
  float bd = length(r) - 0.42; if (bd > 0.1) return vec2(bd, 0.0);
  vec3 s = r - vec3(0.02, 0.08, 0.02), se = vec3(abs(s.x) - 0.038, s.y - 0.005, s.z - 0.085);
  float d = smin(sdEll(s, vec3(0.1, 0.085, 0.11)), sdRBox(s - vec3(0.0, -0.06, 0.06), vec3(0.055, 0.03, 0.04), 0.02), 0.03);
  d = max(d, 0.026 - length(se));
  vec2 a = vec2(d, length(se) < 0.034 ? XEYE : BONE);
  for (int k = 0; k < 2; k++) { vec3 ax = vec3(sin(k == 0 ? 0.7 : -0.7), 0.0, cos(0.7)) * 0.15, c = vec3(0.0, 0.03, -0.1); // two crossed bones behind
    a = S(a, min(sdRC(r, c - ax, c + ax, 0.017, 0.017), min(length(r - c - ax) - 0.028, length(r - c + ax) - 0.028)), BONE, 0.015); }
  for (int k = 0; k < 2; k++) { vec3 c = k == 0 ? vec3(0.2, 0.035, 0.12) : vec3(-0.16, 0.035, 0.17), e = r - c; // the eyes, rolled away, looking up
    a = S(a, length(e) - 0.035, length(e.xz) < 0.016 && e.y > 0.0 ? XEYE : EYEWHITE, 0.0); }
  a = S(a, sdEll(r - vec3(-0.15, 0.012, -0.12), vec3(0.13, 0.018, 0.08)), SCARF, 0.0);
  return a;
}
// thrown h over its start, landing on P1 and bouncing twice; s: the share of the way done (heroBalls has the same)
vec3 toss(vec3 P0, vec3 P1, float h, float t, out float s) {
  t = max(t, 0.0); float vy = sqrt(19.6 * h), t1 = (vy + sqrt(vy * vy + 19.6 * max(P0.y - P1.y, 0.0))) / 9.8, y;
  if (t < t1) { y = P0.y + vy * t - 4.9 * t * t; s = 0.8 * t / t1; }
  else if (t < t1 + 0.35) { float k = (t - t1) / 0.35; y = P1.y + 0.6 * k * (1.0 - k); s = 0.8 + 0.15 * k; }
  else if (t < t1 + 0.52) { float k = (t - t1 - 0.35) / 0.17; y = P1.y + 0.14 * k * (1.0 - k); s = 0.95 + 0.05 * k; }
  else { y = P1.y; s = 1.0; }
  return vec3(mix(P0.x, P1.x, s), y, mix(P0.z, P1.z, s));
}
// two eyeballs left alone, ex apart from c, the pupils looking along dir; open: how far the lids are open (they blink by flattening)
vec2 eyePair(vec3 q, vec3 c, float ex, float r, vec3 dir, float open) {
  vec2 a = vec2(1e3, 0.0); float o = max(open, 0.08);
  for (int k = 0; k < 2; k++) { vec3 e = q - c - vec3(k == 0 ? ex : -ex, 0.0, 0.0); a = S(a, (length(e / vec3(1.0, o, 1.0)) - r) * o, dot(normalize(e), dir) > 0.8 ? XEYE : EYEWHITE, 0.0); }
  return a;
}
// popped out (user 03/12 « les deux yeux sautent ») : squashed, they squirt out sideways from under the stone; blown up, they fly high and land further,
// each its own way, bouncing twice; the pupils on dir. poc/joueurs.js popEyesV has the same (the POC's balls round them)
vec2 popEyes(int i, vec4 e, vec3 q, float t, int dk, vec4 G, vec2 G2, vec3 dir) { // e: its EYE (declared after)
  vec2 a = vec2(1e3, 0.0); float r = max(e.w * 1.6, 0.05); // bigger out of the head, to be seen on the ground
  for (int k = 0; k < 2; k++) {
    float sg = k == 0 ? 1.0 : -1.0, hz = fract(float(i * 2 + k) * 0.618034 + 0.3) - 0.5, sv; // shortcut: the same throw for a species every time, a per-death seed if it shows
    vec3 c = dk == 9 ? toss(vec3(sg * e.x * 1.54, e.y * 0.1 + r, e.z * 1.54), vec3(sg * (G2.x * 1.15 + G.x * (0.3 + 0.15 * hz)), r, e.z + G.x * 0.5 * hz), G.x * 0.35, t - 0.12, sv)
      : toss(e.xyz * vec3(sg, 1.0, 1.0), vec3(sg * G.x * (0.6 + 0.5 * hz), r, e.z + G.x * (0.2 + 0.9 * hz)), G.x * 0.9, t, sv);
    vec3 d = q - c; a = S(a, length(d) - r, dot(normalize(d), dir) > 0.8 ? XEYE : EYEWHITE, 0.0);
  }
  return a;
}
// vanished: the body burns white from the edges in and is gone in 0.4 s
vec2 vanish(vec2 b, vec3 q, float t) {
  float off = b.y - mod(b.y, 1000.0), n = vnoise(q.xy * 14.0 + q.z * 9.0) * 0.7 + vnoise(q.zy * 31.0) * 0.3, thr = smoothstep(0.05, 0.4, t) * 1.05;
  b.x = max(b.x, (thr - n) * 0.03);
  if (t < 0.07 || n - thr < 0.12) b.y = off + VANISH;
  return b;
}
// the stone that flattens: it drops in 0.12 s and stays
vec2 stone(vec3 q, float t, vec4 G, vec2 G2) {
  float y0 = G.x + 0.2, H0 = G.x + 1.7; // its bottom on the head, and where it hangs at first
  float y = (t < 0.0 ? H0 - (H0 - y0) * sq(clamp(t / 0.8000 + 1.0, 0.0, 1.0)) : mix(y0, G.x * 0.1 + 0.2, clamp(t / 0.12, 0.0, 1.0))) + sq(max(t - 1.2, 0.0)) * 9.0; // user 03/12 « beaucoup trop rapide »: it falls the whole stun (the victim looking up at it), crushes in 0.12 s, stays, then flies off: the pancake shows
  return vec2(sdRBox(q - vec3(0.0, y, (G.z - G.y) * 0.5), vec3(G2.x * 1.15, 0.2, (G.y + G.z) * 0.65), 0.07), STONEC);
}

@WHO@

// ---- one body code for all eight, reading each hero's numbers from these tables: the shader stays small enough to run fast
@TABLES@
vec2 alive(int si, vec3 q, float u) {
@ALIVE@
  return vec2(1e3, 0.0);
}
// if, not ?: : a GPU may work out both sides of a ?:, here five pieces for one
vec2 pieceOf(int si, int pc, vec3 l, float u) {
@PIECEOF@
  return vec2(1e3, 0.0);
}
// a lost arm or leg: its upper half still on, the cut face by how it was lost (flesh and bone, ice, acid, char), a cushion and the bone out of it (user 05/12: stumps seen from afar, and in the eye);
// the right arm as the left one mirrored (its own carries the weapon); sh slides it on toward the hand (in the eye, the cut where the paw was)
// body() reads the arm's (or leg's) own piece at moiAt, b, then moignon cuts it (one pieceOf a body: each copy of it cost the weak GPUs' compilers seconds)
vec3 moiAt(int si, int pc, vec3 l, float sh) { return (pc == 2 ? vec3(-l.x, l.y, l.z) : l) + CUTD[si * 2 + (pc < 4 ? 0 : 1)] * sh; }
vec2 moignon(vec2 b, int si, int pc, vec3 lm, int c, float off) {
  int k = si * 2 + (pc < 4 ? 0 : 1); vec4 P = CUT[k]; vec3 n = normalize(CUTD[k]), e = lm - P.xyz; float r = P.w, h = dot(e, n);
  if (h > b.x) b = vec2(h, off + (length(e - n * h) < r * 0.32 ? (c == 4 ? EMBER : BONE) : stump(c, false)));
  if (length(e) - r * 2.6 > b.x) return b;
  b = S(b, sdRC(e, -n * r * 0.2, n * r * 0.5, r * 1.12, r * 0.92), off + stump(c, false), 0.03);
  if (c != 4) b = S(b, boneOut(e + n * r * 0.3, n, r * 1.75), off + BONE, 0.006);
  return b;
}
// the frame of standing piece pc: its pose
vec3 frameOf(int si, int pc, vec3 q) { return vec4(q, 1.0) * F[si * 6 + pc]; }
// standing whole but hit: the living body written out straight, each piece's wounds carved on it (the shared code below is 6 times slower)
// pivots: the arm and leg ones are the stump centres, ST (legs measured at the hip's height)
bool FAST = false; // all its limbs on, in one piece: body() takes the living body written out straight (alive()), then only its wounds piece by piece
float TB = -1.0; // blown up (dk 11): its time; body() then throws each piece still on by toss, tumbling, the torso on its back
vec2 body(int si, vec3 q, int L, float u, bool laid) {
  vec4 rg = RIG[si]; vec3 wr = WRv[si];
  vec3 qt = frameOf(si, 0, q), l; // the torso's frame (with no leg left, it sits lower: the pose says)
  vec2 a = vec2(1e3, 0.0), b;
#if GAME
  // in the game the pieces off the body are the ones it throws (fly: a bit a piece, their frames in F; 64: the player's paws in the eye, whole, no cut face), not the POC's lying ones
  int FY = fly[si]; bool fpv = FY >= 64; if (laid) { FPV = fpv; WS = fpv && FPW > 0.0 ? FPW : 1.0; }
#else
  const int FY = 0; const bool fpv = false;
#endif
#if DEAD
  bool bl = TB >= 0.0;
#else
  const bool bl = false;
#endif
  if (FAST) { a = alive(si, q, u); if (HN == 0) return a; }
  // standing pieces (0..5), or the cut ones lying on the ground (6..10; in the game, flung)
  for (int j = laid ? 6 : 0; j < (laid ? 11 : 6); j++) {
    int pc = j < 6 ? j : j - 5, c = pc == 0 ? 0 : (L >> (3 * (pc - 1))) & 7;
    bool mo = j < 6 && pc > 1 && c != 0 && c != 7 && !bl, fl = GAME == 1 && j >= 6; // a lost arm or leg: its stump
    if (fl) { if (((FY >> pc) & 1) == 0) continue; mo = ((FY >> (8 + pc)) & 1) != 0; c = 1; } // in the eye, a lost arm: its stump where the paw was
    else if (!mo && (j < 6 ? c != 0 : c != 1)) continue;
    if (FAST) { int hr = hR[si * 6 + pc]; if ((hr & 255) >= (hr >> 8)) continue; } // no wound on that piece
    // far from the ball round this piece's pivot (and from what sticks out of its wounds): that distance is enough, no need to turn it
    float s = 1.0; vec4 bt = BT[si * 6 + pc];
    vec3 pv = bl ? q - toss(STC[si * 6 + pc] + vec3(0.0, rg.x, 0.0), bt.xyz, bt.w, TB, s) : fl ? frameOf(si, pc, q) : j >= 6 ? q - OFS[si * 6 + pc] : pc < 4 ? qt - STC[si * 6 + pc] : q - STC[si * 6 + pc] - vec3(0.0, rg.x, 0.0);
    float pr = AR[si * 6 + pc]; if (HN > 0 && !fl) { vec4 hs = HS[si * 6 + pc]; if (hs.w > 0.0) pr = max(pr, length(hs.xyz) + hs.w); }
    float pb = length(pv) - pr; if (pb > 0.3) { if (!FAST) a.x = min(a.x, pb); continue; }
    float kk = K * 0.02;
    if (bl) { float sp = (1.0 - s) * (7.0 + float(pc) * 1.3); l = rx(roll(pv, sp), sp * 0.7); l = pc == 0 ? rx(l, 1.5) : pc == 1 ? vec3(-l.y, l.x, l.z) : vec3(l.x, -l.z, l.y); if (pc == 4) l.x = -l.x; kk = 0.0; }
    else if (fl) { l = pv; kk = 0.0; }
    else if (j >= 6) { l = q - OFS[si * 6 + pc]; l = pc == 1 ? vec3(-l.y, l.x, l.z) : vec3(l.x, -l.z, l.y); if (pc == 4) l.x = -l.x; kk = 0.0; }
    else { l = frameOf(si, pc, q); if (pc < 2) kk = pc == 0 ? 0.0 : K * 0.03; }
    float off = j < 6 || fl ? float(1000 * (pc + 1)) : 7000.0, r = pc == 1 ? wr.x : pc < 4 ? wr.y : wr.z;
    // a stump reads its arm's or leg's lower half: at its joint, hanging (its F is the cut piece's now, lying on the ground), or in the eye slid on to where the paw was
    vec3 lm = mo ? moiAt(si, pc, fl ? l : pc == 4 ? vec3(-pv.x, pv.yz) : pv, fl ? 0.45 : 0.0) : l;
    if (FAST) b = a; else { b = pieceOf(si, mo ? (pc < 4 ? 3 : 5) : pc, lm, u); b.y += off; }
    if (mo) { a = S2(a, moignon(b, si, pc, lm, c, off), kk); continue; }
    // far from the piece (holes, cuts and paint cannot matter) and from what sticks out of its wounds: nothing to do
    if (HN > 0) { vec4 hs = HS[si * 6 + pc]; if (b.x < 0.15 || length(l - hs.xyz) - hs.w < b.x) b = hurt(b, l, pc, off); }
    if (bl) for (int k = pc == 0 ? 1 : 0; k <= (pc == 0 ? 5 : 0); k++) { // the torn joints: the limb's root, or the torso's five
      int cc = pc == 0 ? k : pc; float w = length(l - (pc == 0 ? STC[si * 6 + k] : vec3(0.0))), rr = cc == 1 ? wr.x : cc < 4 ? wr.y : wr.z;
      if (w < rr) b.y = off + (w < rr * 0.22 ? BONE : vnoise(l.xy * 31.0 + l.z * 17.0) > 0.55 ? GUTS : WOUND);
    }
    if (j >= 6 && !fpv) { float w = length(l); if (w < r) b.y = off + (w < r * 0.35 ? BONE : WOUND); if (w - r * 1.3 < b.x) { vec3 d = vec3(0.0, pc == 1 ? -1.0 : 1.0, 0.0); b = S(b, fleshOut(l, d, r), off + WOUND, 0.02); b = S(b, boneOut(l, d, r), off + BONE, 0.006); } }
    a = FAST ? b : S2(a, b, kk);
  }
  // the stumps, by how the piece was lost: red flesh and bone, ice, acid burn, char
  if (!laid && !bl && L != 0) for (int pc = 1; pc <= 1; pc++) { // the neck: the limbs have their stumps (moignon)
    int c = (L >> (3 * (pc - 1))) & 7; float w = length(qt - STC[si * 6 + pc]), r = (pc == 1 ? wr.x : pc < 4 ? wr.y : wr.z) * max(SK, 1.0);
    if (c == 0 || c == 7) continue; // 7: hidden (the HUD doll draws each piece apart), no stump
    if (w < r) a.y = 1000.0 + stump(c, w < r * 0.35);
    if (w - r * 1.3 < a.x) { // the cushion and the bone stay within 1.3 r of the joint
      vec3 P = STC[si * 6 + pc], d = pc == 1 ? vec3(0.0, 1.0, 0.0) : pc < 4 ? normalize(vec3(sign(P.x), -0.7, 0.0)) : vec3(0.0, -1.0, 0.0);
      a = S(a, fleshOut(qt - P, d, r), 1000.0 + stump(c, false), 0.02);
      if (c != 4) a = S(a, boneOut(qt - P, d, r), 1000.0 + BONE, 0.006); // burnt off: no bone left
    }
  }
  FPV = false; WS = 1.0;
  return a;
}
// electrocuted: flickering into an x-ray (a cage of glowing rings round the bones), a black silhouette, then ash crumbling from the top
vec2 xray(vec2 b, vec3 q, float t, int i) {
  float off = b.y - mod(b.y, 1000.0);
  if (t < 1.3 && (t > 0.85 || fract(t * 8.0) < 0.6)) {
    float y0 = RIG[i].x, y1 = y0 + STC[i * 6 + 1].y, ring = max(abs(b.x) - 0.003, abs(fract(q.y * 13.0) - 0.5) / 13.0 - 0.0035);
    // the bones, from the rig: the head worn down to a skull, hollow ribs in slices, the pelvis, the spine, a rod down each limb from its pivot
    float core = b.x + 0.04, bone = max(core, y1 - q.y);
    bone = min(bone, max(max(max(core, -(b.x + 0.075)), abs(fract(q.y * 16.0) - 0.5) / 16.0 - 0.012), max(max(y0 + 0.04 - q.y, q.y - y1 + 0.04), abs(q.x) - GD2[i].y * 2.6)));
    bone = min(bone, max(core, abs(q.y - y0) - 0.05));
    bone = min(bone, sdRC(q, vec3(0.0, y0 - 0.05, -GD[i].y * 0.35), vec3(0.0, y1, -GD[i].y * 0.2), 0.03, 0.025));
    for (int pc = 2; pc < 6; pc++) { vec3 P = STC[i * 6 + pc] + vec3(0.0, y0, 0.0); bone = min(bone, max(min(max(length(q.xz - P.xz) - 0.026, q.y - P.y), length(q - P) - 0.045), b.x + 0.012)); }
    return S(vec2(ring, off + XRAY), bone, off + BONEX, 0.0);
  }
  if (t < 1.3) return b;
  float top = GD[i].x * 1.1 * (1.0 - smoothstep(1.8, 2.6, t)) + (vnoise(q.xz * 9.0) - 0.5) * 0.15, n = vnoise(q.xy * 16.0 + q.z * 7.0);
  b.y = off + (n > 0.8 && t < 1.8 ? XRAY : CHAR);
  if (q.y - top > b.x) b = vec2(q.y - top, off + (n > 0.5 ? ASH : CHAR));
  return b;
}
// the bones on a cut face, by the piece cut and how deep under its skin (b: the body there, before the cut): the skull a shell, the torso's ribs in a dashed
// band under the skin and its pelvis at the hip, a limb's bone at its core, the spine in a cut across the waist
float cutBones(int i, vec3 qj, vec2 b, int dk, vec4 G, float m) {
  float dep = -b.x, h = qj.y - RIG[i].x, y1 = STC[i * 6 + 1].y; int pc = int(b.y / 1000.0) - 1;
  if (pc == 1) return dep > 0.012 && dep < 0.04 ? BONE : m;
  if (pc >= 2) return dep > (pc < 4 ? WRv[i].y : WRv[i].z) * 0.55 ? BONE : m;
  if (pc != 0) return m;
  if (dk == 5 && length(qj.xz - vec2(0.0, -G.y * 0.5)) < 0.045) return BONE;
  if (abs(h) < 0.05 && dep > 0.015 && dep < 0.05) return BONE; // the pelvis
  float dash = dk == 5 ? fract(atan(qj.x, qj.z + G.y * 0.5) * 1.3) : fract(h * 10.0); // across, eight ribs go round; along, they stack up 10 cm apart
  return h > 0.35 * y1 && h < 0.9 * y1 && dep > 0.02 && dep < 0.05 && dash < 0.4 ? BONE : m; // thick and few: thin ones read as stitches
}
// burning away (ce s since it started): cut from the top down to the ground in EDUR s, from die.w (the body's top, at most 0.7 of its height: a harpoon sticking up goes at once, in the flame's start), a glowing rim in its region's colour, charred and smouldering under it
float burnTop(int i, vec3 q, float ce) { return mix(die[i].w + 0.05, -0.08, smoothstep(0.0, 0.8000, ce)) + (vnoise(q.xz * 9.0 + ce * 0.7) - 0.5) * 0.08; }
vec2 burnAway(vec2 a, vec3 q, int i, float ce) {
  float top = burnTop(i, q, ce), d = (q.y - top) * 0.8; // its noisy edge: shorter steps
  float n = vnoise(q.xz * 14.0 + q.y * 9.0 - ce * 1.5);
  if (d > a.x) return vec2(d, 7000.0 + (n > 0.42 ? ESS : CHAR)); // the eaten face: glowing veins in the char
  float dep = top - q.y;
  if (dep < 0.02) a.y = 7000.0 + ESS; else if (dep < 0.22) a.y = 7000.0 + (n > 0.55 + dep * 1.5 ? ESS : CHAR);
  return a;
}
// a dying hero's body as it stood (CB.w 1), measured once in its own frame as it starts to fall: each moving part of a cut body reads it there, far from its skin
// (not the one-part deaths: the read in their fast path cost the living more than it saved).
// Less 1.5 cm: what the deaths add on (the ice coat, the x-ray's rings) and the crossed eyes. -1e3: none, or out of its box
float poseGrid(int i, vec3 qj) {
  if (CB[i].w < 0.5 || CE[i].w <= 0.0) return -1e3;
  vec3 g = (qj - CB[i].xyz) / CE[i].xyz; if (max(abs(g.x), max(abs(g.y), abs(g.z))) >= 1.0) return -1e3;
  vec3 c = (g * 0.5 + 0.5) * (63.0 / 64.0) + 0.5 / 64.0; return texture(SDF, vec3(c.xy, (c.z + float(i)) / 8.0)).r - CE[i].w - 0.015;
}
// leaning by k.z toward the direction k.xy (x, z), round the feet
vec3 lean(vec3 q, vec4 k) { float al = dot(q.xz, k.xy), c = cos(k.z), s = sin(k.z), d = al * c - q.y * s - al; return vec3(q.x + k.x * d, al * s + q.y * c, q.z + k.y * d); }
vec2 who(int i, vec3 p) {
  float s = SC[i].x; vec3 q = p / s;
#if DEAD
  vec4 D = die[i]; int dk = int(D.x + 0.5); float t = D.y, ce = D.z; // ce: s since it began to burn away (< 0: not yet)
  bool pose = pickMode == 2 && CB[i].w > 0.5; if (pose) { dk = 0; ce = -1.0; } // measuring the body as it stood, before the death moves it (poseGrid)
  if (ce > 0.8000) return vec2(1e3, 0.0); // burnt away: only its essence is left
  // a settled dead hero's grid: the distances at its corners, less half the cell's diagonal, cannot be more than the true one
  if (CE[i].w > 0.0 && CB[i].w < 0.5) { vec3 g = (q - CB[i].xyz) / CE[i].xyz; if (max(abs(g.x), max(abs(g.y), abs(g.z))) < 1.0) { vec3 c = (g * 0.5 + 0.5) * (63.0 / 64.0) + 0.5 / 64.0; float d = (texture(SDF, vec3(c.xy, (c.z + float(i)) / 8.0)).r - CE[i].w) * s; if (ce >= 0.0) d = max(d, (q.y - burnTop(i, q, ce)) * 0.8 * s); if (d > CT) return vec2(d, 0.0); } }
#else
  const int dk = 0; const float t = 0.0, ce = -1.0; const bool pose = false; // the living: no death code built at all
#endif
  if (KB[i].z != 0.0 && !pose) q = lean(q, KB[i]); // hit, it reels back; about to fall, it rears up
  // alive, one ball holds it all; dead, each part has its own ball, moved with it (one big ball round where they could fall gave too short steps: rings and facets in the shadows)
  float bb = length(q - BND[i].xyz);
#if GAME
  // far from its body, its flung pieces still (body()'s last pass); the player's own paws in the first person: those alone
  int FY = fly[i]; bool alone = FY >= 64 || (dk == 0 && bb > BND[i].w + 0.3);
  if (alone && FY == 0) return vec2((bb - BND[i].w) * s, 0.0);
#else
  const int FY = 0; const bool alone = false;
  if (dk == 0 && bb > BND[i].w + 0.3) return vec2((bb - BND[i].w) * s, 0.0);
#endif
  int L = lost[i]; HI = i; HN = hN[i]; UT = ua[i]; XE = (dk != 0 || pose) && t > 0.0; // the eyes cross when it starts to fall, not while it stands stunned
#if DEAD
  XG = (dk == 9 && t > 0.12) || (dk == 11 && t > 0.0) ? 1e3 : 0.0;
  SUR = dk != 0 ? smoothstep(-0.4000, -0.2000, t) : 0.0; // a stun (t < 0) stays blank, then the penny drops; no stun: at once
  vec3 kd = dot(KD[i], KD[i]) > 0.0 ? normalize(KD[i] + vec3(0.0, 0.25, 0.0)) : normalize(vec3(0.0, 0.6, 1.0)); // the eyes left behind look at the killer, a little up
#else
  vec3 kd = normalize(vec3(0.0, 0.6, 1.0));
#endif
  float u = UT + RIG[i].w;
  vec4 G = GD[i]; vec2 G2 = GD2[i];
  vec2 a = vec2(1e3, 0.0);
  int n = dk == 5 ? 2 : dk == 6 ? 3 : 1; // blown up: part 0 is the pieces thrown (body() by TB)
  if ((dk == 4 && t > 1.8) || (dk == 8 && t > 2.2) || (dk == 12 && t > 2.7) || (dk == 13 && t > 0.4)) n = 0;
  // all its limbs on and in one part (alive, or dying by a fall, a squash, a paint): the death only moves the point, then the living body written out straight (body() by FAST: 6 times faster than piece by piece)
  bool fast = !alone && L == 0 && n == 1 && dk != 11;
  if (alone) { if (FY < 64) a.x = bb - BND[i].w; n = 0; }
  bool laidAny = GAME == 1 ? FY != 0 : ((L & 7) == 1 || ((L >> 3) & 7) == 1 || ((L >> 6) & 7) == 1 || ((L >> 9) & 7) == 1 || ((L >> 12) & 7) == 1);
  // the body, in one to three parts as the death cuts it, then the pieces lying on the ground
  for (int j = 0; j <= n; j++) {
    bool laid = j == n;
    if (laid && (!laidAny || pose)) continue;
    float clip = -1e3, ks = 1.0; vec3 qj = q;
    bool bl = !laid && dk == 11;
    if (!laid && !bl) qj = dpart(q, dk, t, j, G, G2, clip, ks);
    // each part keeps the living body's ball round it: far from it, the ball's distance is enough (the moves keep lengths, a squash scales them by ks)
    // squashed flat (melted, crushed), the ball becomes a low wide drum; a cut part also stays its side of the cut
    float kk = squash(dk, t), w = 1.0 + (1.0 - kk) * (dk == 8 ? 0.9 : 0.6);
    float bj = laid ? (GAME == 1 ? -1e3 : length(q - BL[i].xyz) - BL[i].w) : dk == 8 || dk == 9 ? max(q.y - G.x * kk * 1.05, length(q.xz - BS[i].xz * w) - BS[i].w * w) : max(length(qj - BS[i].xyz) - BS[i].w, clip);
    if (bl) bj = -1e3; // its pieces fly far from the ball: each has its own (body())
    if (bj > 0.3) { a.x = min(a.x, bj); continue; }
#if DEAD
    float gd = laid || bl || ks <= 0.5 ? -1e3 : max(poseGrid(i, qj) * ks, clip); if (gd > CT / s) { a.x = min(a.x, gd); continue; }
#endif
#if DEAD
    TB = bl ? t : -1.0;
#endif
    FAST = fast && !laid;
    vec2 b = body(i, qj, L, u, laid);
    if (!laid && !bl) { b.x *= ks; if (dk == 12) b = xray(b, qj, t, i); if (dk == 13) b = vanish(b, qj, t); vec2 b0 = b; b = dpaint(b, qj, clip, dk, t, G, G2); if (clip > b0.x && (dk == 5 || dk == 6)) b.y = cutBones(i, qj, b0, dk, G, b.y); }
    a = S2(a, b, 0.0);
  }
  if (dk == 8) a = S2(a, remains(q, t), 0.0);
  if (dk == 9) a = S2(a, stone(q, t, G, G2), 0.0);
  vec4 e = EYE[i];
#if DEAD
  if (XG > 0.0) a = S2(a, popEyes(i, e, q, t, dk, G, G2, kd), 0.0);
#endif
  if (dk == 12 && t > 2.0) a = S2(a, eyePair(q, vec3(0.0, mix(0.04, 0.15 + e.w * 0.4 + min(e.w, 0.045) * 0.75, smoothstep(2.2, 3.8, t)), 0.1), min(e.x, 0.08), min(e.w, 0.045), kd,
    pickMode == 2 ? 1.0 : 1.0 - 0.92 * step(0.93, fract(T * 0.45 + float(i) * 0.31))), 0.0); // on the ash, the eyes still blink (measured open: the grid must not be bigger than them)
  if (dk == 12 && t > 1.7) { // what the thunder leaves (user 03/12): a little cone of ash where it stood, growing as the body crumbles; the eyes come up out of it and sit on top, whole (user 03/12: « remonte-les … faudrait les voir en entier »)
    float R = clamp(GD2[i].x * 0.9, 0.2, 0.4), ye = 0.15 + e.w * 0.4, H = (ye - 0.3 * e.w) / max(1.0 - e.x / R, 0.3), g = smoothstep(1.7, 2.7, t);
    R *= g; H *= g; vec3 c = q - vec3(0.0, 0.0, 0.1); vec2 w = vec2(length(c.xz), c.y);
    float d = max((w.x * H + w.y * R - R * H) / length(vec2(H, R)), -c.y - 0.01) + (vnoise(c.xz * 14.0 + c.y * 9.0) - 0.5) * 0.025 * g;
    float n = vnoise(c.xz * 95.0 + c.y * 70.0), m = vnoise(c.xz * 11.0 + 4.0); // mostly black char, fine grey ash flecks thickening to a dusted top, a few embers at first (big patches read as cow spots)
    a = S2(a, vec2(d * 0.8, 1000.0 + (n > 0.8 && m > 0.6 && t < 3.4 ? EMBER : n > 0.72 - 0.5 * smoothstep(0.55, 0.95, c.y / max(H, 0.01)) ? ASH : CHAR)), 0.0);
  }
  if (dk == 13) { float sv; vec3 c = toss(vec3(0.0, e.yz), vec3(0.0, e.w, e.z + 0.12), 0.0, t - 0.9, sv); // the eyes hang there a moment, then drop
    a = S2(a, eyePair(q, c, e.x * (1.0 + 0.7 * sv), e.w, normalize(mix(vec3(0.0, 0.0, 1.0), kd, sv)), 1.0), 0.0); }
  if (ce >= 0.0) a = burnAway(a, q, i, ce);
  return vec2(a.x * s, a.y);
}

vec2 map(vec3 p) {
#if DEAD || GAME
  vec2 res = vec2(1e3, 0.0), b; // the dying alone: the stage and the puddles are in the living's picture, the depth test sorts them
#else
  vec2 res = vec2(p.y + 0.45, 1.0), b;
  float pl = plinth(p); if (pl < res.x) res = vec2(pl, 2.0);
#endif
#if SP >= 0
  if (MASK != 0u) { b = who(SP, vec4(p, 1.0) * HM[SP]); if (b.x < res.x) res = vec2(b.x, b.y + float(SP) * 10000.0); } // one species a program: its hero alone
#else
  for (int i = ZERO; i < 8; i++) { if (((MASK >> uint(i)) & 1u) == 0u) continue; b = who(i, vec4(p, 1.0) * HM[i]); if (b.x < res.x) res = vec2(b.x, b.y + float(i) * 10000.0); }
#endif
#if !DEAD && !GAME
  // puddles: goo flat (radius > 0), ash in a mound (< 0), growing for 2 s. After the heroes: one farther than the nearest thing so far is skipped
  for (int i = 0; i < npud; i++) {
    vec4 P = pud[i]; vec3 d3 = p - vec3(P.x, 0.0, P.y);
    if (0.56 * (length(d3) - abs(P.z) * 1.2 - 0.01) > res.x) continue; // under the true distance of any of them (blood is a squat cylinder scaled 0.8)
    if (pk[i] == 1) { // blood: spreading out from under the body, fast then slower, with a wavy rim
      float r = P.z * max(1.0 - exp(-2.5 * (T - P.w)), 0.02), an = atan(d3.z, d3.x), d = max(length(d3.xz) - r * (1.0 + 0.1 * sin(an * 5.0 + P.x * 7.0) + 0.05 * sin(an * 9.0 + P.y * 5.0)), abs(d3.y) - 0.007) * 0.8;
      if (d < res.x) res = vec2(d, BLOODP); continue;
    }
    float r = abs(P.z) * max(smoothstep(0.0, 2.5000, T - P.w), 0.02); // goo and ash come only from deaths: at their pace
    float d = P.z > 0.0 ? sdEll(d3, vec3(r, 0.02, r)) : sdEll(d3, vec3(r, r * 0.4, r)); if (d < res.x) res = vec2(d, P.z > 0.0 ? GOO : ASH);
  }
#endif
#if GAME && DEAD
  // the blood of the dying (heros.js pools): wet and flat on the ground's slope, a wavy rim and a few splashes round it.
  // A liquid has no relief (user 03/12): every stain merges into ONE outline in the ground's plane, then ONE thin sheet over it, so a stain never lies on another
  float E = 1e3, H = 0.0;
  for (int i = 0; i < npud; i++) {
    vec4 P = pud[i], Q = pq[i]; vec3 d3 = p - P.xyz; d3.y -= Q.y * d3.x + Q.z * d3.z;
    if (P.w <= 0.0 || 0.8 * (length(d3) - P.w * 1.5 - 0.03) > res.x) continue;
    float an = atan(d3.z, d3.x), e = length(d3.xz) / (1.0 + 0.13 * sin(an * 3.0 + Q.x * 6.3) + 0.07 * sin(an * 7.0 + Q.x * 2.1) + 0.04 * sin(an * 13.0 + Q.x)) - P.w;
    for (int k = 0; k < 4; k++) { // the splashes, growing with it
      float fk = float(k), a = Q.x * 7.0 + fk * 1.9 + hash(vec2(Q.x, fk)) * 1.2, at = P.w * (1.05 + 0.4 * hash(vec2(Q.x + 3.0, fk)));
      e = smin(e, length(d3.xz - vec2(cos(a), sin(a)) * at) - P.w * (0.06 + 0.1 * hash(vec2(fk, Q.x))), 0.05);
    }
    H = mix(H, d3.y, clamp(0.5 + 0.5 * (E - e) / 0.06, 0.0, 1.0)); E = smin(E, e, 0.06); // the sheet's height follows the nearest stain (one death's stains share a plane)
  }
  float bd = E < 1e2 ? 0.85 * (length(vec2(max(E + 0.01, 0.0), H)) - 0.01) : 1e3;
  if (bd < res.x) res = vec2(bd, BLOODP);
#endif
  return res;
}

// one map() call in the whole shader: the normal's four taps run on in trace's loop once it hits (each copy of map cost the weak GPUs' compilers tens of seconds)
vec3 NRM = vec3(0.0, 1.0, 0.0); bool WANTN = true; // the normal at the last hit; the picks need none
vec3 tetra(int i) { return 0.5773 * (2.0 * vec3(float(((i + 3) >> 1) & 1), float((i >> 1) & 1), float(i & 1)) - 1.0); }
vec2 trace(vec3 ro, vec3 rd, float far) {
  MASK = rayMask(ro, rd, far, 0.0); float t = 0.05; vec2 hit = vec2(-1.0, 0.0); vec3 hp = ro, n = vec3(0.0); int j = -1;
  for (int k = ZERO; k < 204; k++) {
    if (j < 0 && k >= 200) break;
    vec2 h = map(j < 0 ? ro + rd * t : hp + tetra(j) * 0.0012);
    if (j >= 0) { n += tetra(j) * h.x; if (++j == 4) { NRM = normalize(n); break; } continue; }
    if (h.x < 0.0005 * t) { hit = vec2(t, h.y); if (!WANTN) break; hp = ro + rd * t; MASK = pointMask(hp, 0.01); j = 0; continue; }
    t += h.x; if (t > far) break;
  }
  return hit;
}
vec3 normal(vec3 p) { return NRM; } // at trace's last hit
// the shadows: the sun's view of the heroes, traced once a frame (smPass, pickMode 3), read here: lit where nothing is nearer the sun than the point.
// Soft as the sun's own blur, wider the farther the blocker (the old traced shadows' 12 h / t), each tap read between its 4 texels (no stairs)
float smLit(vec2 st, float tp) {
  st -= 0.5; vec2 f = fract(st); ivec2 i = ivec2(floor(st)), mx = textureSize(SM, 0) - 1;
  vec4 b = vec4(texelFetch(SM, clamp(i, ivec2(0), mx), 0).r, texelFetch(SM, clamp(i + ivec2(1, 0), ivec2(0), mx), 0).r, texelFetch(SM, clamp(i + ivec2(0, 1), ivec2(0), mx), 0).r, texelFetch(SM, clamp(i + ivec2(1, 1), ivec2(0), mx), 0).r);
  vec4 l = step(vec4(tp), b);
  return mix(mix(l.x, l.y, f.x), mix(l.z, l.w, f.x), f.y);
}
float shadow(vec3 p, vec3 n) {
  if (LT <= 0.0) return 1.0;
  p += n * LT * (1.0 + 2.0 * (1.0 - abs(dot(n, SUN)))); // off the surface by a texel or so, more where the sun grazes it
  vec3 d = p - LO; vec2 g = vec2(dot(d, LX) / dot(LX, LX), dot(d, LY) / dot(LY, LY));
  vec2 sz = vec2(textureSize(SM, 0)), st = (g * 0.5 + 0.5) * sz; float tp = dot(d, -SUN) - LT * 1.5, tb = 0.0, nb = 0.0;
  if (any(lessThan(st, vec2(8.0))) || any(greaterThan(st, sz - 8.0))) return 1.0; // its rim: the box hugs the balls, nothing casts there
  // the blockers, searched as wide as the widest blur (else the blur stops short of them: saw teeth)
  for (int k = ZERO; k < 16; k++) { float b = texelFetch(SM, ivec2(st + (vec2(float(k % 4), float(k / 4)) - 1.5) * 4.0), 0).r; if (b < tp) { tb += b; nb += 1.0; } }
  if (nb == 0.0) return 1.0;
  float pen = clamp((tp - tb / nb) / 12.0 / LT, 1.5, 8.0), s = 0.0; // the blur's width in texels, ±4 at most: inside the search
  for (int k = ZERO; k < 16; k++) s += smLit(st + (vec2(float(k % 4), float(k / 4)) - 1.5) * pen * 0.33, tp);
  return s / 16.0;
}

vec3 sky(vec3 d) { vec3 c = mix(vec3(0.85, 0.9, 0.86), vec3(0.22, 0.5, 0.88), sqrt(max(d.y, 0.0))); return c + vec3(1.0, 0.9, 0.7) * pow(max(dot(d, SUN), 0.0), 8.0) * 0.25; }
vec3 C(float r, float g, float b) { return pow(vec3(r, g, b) / 255.0, vec3(2.2)); }
vec3 albedo(int k, vec3 p) {
  float n = vnoise(p.xz * 3.0) * 0.6 + vnoise(p.xz * 11.0) * 0.4;
  if (k == 1) return mix(C(48.0, 82.0, 30.0), C(80.0, 112.0, 40.0), n);
  if (k == 2) return p.y > -0.05 ? mix(C(90.0, 128.0, 50.0), C(120.0, 150.0, 62.0), n) : mix(C(120.0, 112.0, 104.0), C(150.0, 140.0, 128.0), vnoise(p.xy * 6.0 + p.z));
  if (k == int(EMBER)) return PAL[k] * (0.4 + 1.2 * vnoise(p.xy * 40.0 + vec2(T * 3.0, p.z * 30.0)));
  return PAL[k];
}
float AMB = 0.0;
vec3 shade(vec3 p, vec3 rd, float m) {
  int k = int(m + 0.5) % 1000; // above 1000: which hero and which piece, for aiming
  vec3 n = normal(p), a = albedo(k, p), pr = PROP[k];
  if (k == int(ESS)) a = pow(EC[int(m) / 10000].rgb, vec3(2.2)) * (0.25 + 0.9 * vnoise(p.xy * 40.0 + vec2(T * 4.0, p.z * 30.0)));
  float nl = dot(n, SUN), dif = mix(max(nl, 0.0), clamp((nl + 0.35) / 1.35, 0.0, 1.0), pr.y); // fur lets light wrap round a little
  float sh = dif > 0.0 ? shadow(p, n) : 1.0;
  // the sky's light and the rim: what the occlusion darkens, later, on the screen (AMB: their share of the colour)
  float rim = pow(1.0 - max(dot(n, -rd), 0.0), 3.0);
  vec3 amb = a * (vec3(0.45, 0.6, 0.85) * (0.55 + 0.45 * n.y) * 0.95 + vec3(0.3, 0.35, 0.15) * max(-n.y, 0.0) * 0.4) + mix(vec3(0.5, 0.6, 0.7), a * 0.9 + 0.15, pr.y) * rim * 0.3; // rim: a fuzz on fur
  if (m == 2.0) amb *= 0.69; // the stage keeps the shade it always had: the old occlusion read its distance (× 0.6) as 31 % shut
  vec3 c = a * vec3(1.0, 0.92, 0.8) * 2.3 * dif * sh + amb;
  if (pr.x > 0.0) c += vec3(1.0) * pow(max(dot(reflect(rd, n), SUN), 0.0), 30.0 + 50.0 * pr.x) * sh * pr.x * 1.4;
  if (m >= 1000.0) { vec4 fl = FL[int(m) / 10000]; c += fl.rgb * fl.w; } // just hit: the damage's colour flashes on the whole body
  c += a * pr.z * 3.0; // fire, ice and acid glow
  AMB = clamp(dot(amb, vec3(0.3, 0.6, 0.1)) / max(dot(c, vec3(0.3, 0.6, 0.1)), 1e-4), 0.0, 1.0);
  return c;
}

// the fires: the fire walls' halo (voxelfx.js HALO), standing up and turned to the eye, laid over the picture where nothing nearer hides it
float FT = 1e9; // the nearest fire laid on the picture (its plane's distance along the ray): the game writes its depth there
float fbm(vec2 p) { return 0.55 * vnoise(p) + 0.3 * vnoise(p * 2.1 + 3.7) + 0.15 * vnoise(p * 4.3 + 9.1); }
vec4 fires(vec3 ro, vec3 rd, float hit) {
  vec4 acc = vec4(0.0); vec3 nz = normalize(vec3(cam[2].x, 0.0, cam[2].z) + vec3(1e-5, 0.0, 0.0)), rx = vec3(nz.z, 0.0, -nz.x);
  for (int i = SP < 0 ? ZERO : SP + ZERO; i < (SP < 0 ? 8 : SP + 1); i++) {
    vec4 F = FH[i], W = FW[i]; float dn = dot(rd, nz); if (W.z <= 0.0 || abs(dn) < 1e-3) continue;
    float tb = dot(F.xyz + nz * W.x * 0.3 - ro, nz) / dn; // its plane a little before the body: burning on it, not behind it
    if (tb < 0.0 || (hit > 0.0 && hit < tb)) continue;
    float a0 = acc.a;
    vec3 P = ro + rd * tb - F.xyz; vec2 p = vec2(dot(P, rx) / (W.x * 0.5), P.y / (W.y * 0.5));
    // its beam, to the sky, up to W.w over it: the dead on its way to the beyond, seen from afar; a thread beside its flame (user 03/12: the beam dwarfed it), a pixel or two far off
    float bw = max(0.03, tb * 0.0018), bx = dot(P, rx) / bw, by = P.y - W.y * 0.15;
    if (abs(bx) < 4.0 && by > 0.0 && by < W.w) {
      float sn = fbm(vec2(bx * 0.8 + F.w * 9.0, by * 0.35 - T * 2.4)), core = exp(-bx * bx * 2.0), gl = exp(-abs(bx) * 1.2);
      float ba = (core * 0.85 + gl * 0.3) * (0.55 + 0.6 * sn) * smoothstep(0.0, W.y * 0.4, by) * smoothstep(W.w, W.w * 0.7, by) * W.z;
      ba = min(ba, 0.7);
      acc += vec4(mix(EC[i].rgb, vec3(1.0, 0.96, 0.88), 0.85 * core) * ba, ba) * (1.0 - acc.a);
    }
    if (acc.a > a0) FT = min(FT, tb);
    if (max(abs(p.x), abs(p.y)) > 1.0) continue;
    float y = p.y * 0.5 + 0.5, sd = F.w, n = fbm(vec2(p.x * 2.5 + sd * 17.0, p.y * 2.0 - T * 1.2 + sd * 5.0)), m = fbm(vec2(p.x * 5.0 + sd * 3.0, p.y * 4.0 - T * 2.2));
    float x = (p.x + (n - 0.5) * 0.35 * y) / mix(0.95, 0.3, pow(y, 0.9)); // a plump will-o'-the-wisp (user 03/12: rounder, like the world), narrowing, licking sideways higher up
    float d = length(vec2(x, max(0.0, 0.15 - y) * 6.0)) + (m - 0.5) * 0.2; // smooth as the world, licking gently
    float flame = smoothstep(1.0, 0.35, d) * smoothstep(1.0, 0.7, y + (n - 0.5) * 0.35), core = smoothstep(0.5, 0.0, d) * (1.0 - y);
    float ob = smoothstep(0.13, 0.08, length(vec2(p.x * W.x, (p.y + 0.45) * W.y) * 0.5)); flame = max(flame, ob); core = max(core, ob); // the essence itself: a round light at its foot, the flame its wisp
    float glow = exp(-2.6 * length(vec2(p.x, (p.y + 0.25) * 0.75))) * smoothstep(1.0, 0.75, max(abs(p.x), abs(p.y)));
    float a = min(flame * 0.9 + glow * 0.45, 0.95) * W.z;
    vec3 soul = mix(vec3(1.0, 0.9, 0.74), vec3(1.0, 0.99, 0.95), core), c = mix(EC[i].rgb * (0.7 + 0.4 * m), soul, smoothstep(0.85, 0.4, d) * flame); // a soul's cream for all, its region's colour on its rim (user 03/12)
    acc += vec4(c * a, a) * (1.0 - acc.a);
    if (acc.a > a0) FT = min(FT, tb);
  }
  return acc;
}

void main() {
#if !GAME
  WANTN = pickMode == 0;
  if (pickMode == 1) { vec2 h = trace(pro, prd, 60.0); if (DEAD == 1 && h.x < 0.0) discard; o = h.x > 0.0 ? vec4(pro + prd * h.x, h.y) : vec4(0.0, 0.0, 0.0, -1.0); gl_FragDepth = h.x > 0.0 ? h.x / 60.0 : 1.0; return; } // one ray, for aiming
  if (pickMode == 2) { vec3 g = vec3(ivec2(gl_FragCoord.xy), bakeZ) / 63.0 * 2.0 - 1.0; float s = SC[bakeI].x; o = vec4(who(bakeI, (CB[bakeI].xyz + g * CE[bakeI].xyz) * s).x / s, 0.0, 0.0, 1.0); return; } // one layer of a hero's grid
  if (pickMode == 3) { vec2 g = gl_FragCoord.xy / R * 2.0 - 1.0; vec3 so = LO + LX * g.x + LY * g.y; vec2 h = rayMask(so, -SUN, 30.0, 0.0) == 0u ? vec2(-1.0) : trace(so, -SUN, 30.0); if (DEAD == 1 && h.x < 0.0) discard; o = vec4(h.x > 0.0 ? h.x : 1e3, 0.0, 0.0, 1.0); gl_FragDepth = h.x > 0.0 ? h.x / 30.0 : 1.0; return; } // the sun's view: only the heroes cast (the ground and the stage, left out, are most of it)
#endif
  vec2 uv = ((gl_FragCoord.xy + OFF) * 2.0 - R) / R.y; // OFF: baking a piece of the screen into its own picture (the paws, 06/12)
  vec3 rd = normalize(cam * vec3(uv * fov, -1.0)), ro = eye;
  vec2 h = trace(ro, rd, 60.0);
#if GAME
  // in the game: only the heroes, over the world three.js drew (the depth test hides them behind it), in its fog and its film curve
  vec4 fg = vec4(0.0);
#if DEAD
  fg = fires(ro, rd, h.x); // the dead's essences: their fire and their beam, blended over the world (and over their body)
#endif
  if (h.x < 0.0 && fg.a <= 0.0) discard;
  float zg = (h.x > 0.0 ? h.x : FT) * -dot(rd, cam[2]);
  o = h.x > 0.0 ? vec4(tone(mix(shade(ro + rd * h.x, rd, h.y), FOGC, smoothstep(FOGR.x, FOGR.y, zg))) * (1.0 - fg.a) + fg.rgb, 1.0) : fg;
  gl_FragDepth = h.x > 0.0 && h.y != BLOODP && fly[int(h.y) / 10000] >= 64 ? 0.0 : clamp(((CF + CN) / (CF - CN) - 2.0 * CF * CN / (CF - CN) / zg) * 0.5 + 0.5, 0.0, 1.0); // the paws in the eye: in front of all, even a wall at arm's length (drawn k× farther, they went behind it)
  return;
#endif
  if (DEAD == 1 && h.x < 0.0) discard;
  float fog = 1.0 - exp(-h.x * h.x * 0.0006);
  vec3 c = h.x > 0.0 ? mix(shade(ro + rd * h.x, rd, h.y), sky(normalize(vec3(rd.x, 0.02, rd.z))), fog) : sky(rd);
  c *= 0.7;
  c = c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14); // ACES's fit
  o = vec4(pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2)), 1.0);
  vec4 fl = fires(ro, rd, h.x); o.rgb = o.rgb * (1.0 - fl.a) + fl.rgb;
  o.a = (h.x > 0.0 ? floor(min(h.x, 59.0) * 1000.0) : 60000.0) + min(AMB * (1.0 - fog) * (1.0 - fl.a), 0.999); // for the occlusion pass: the distance in mm, and the share it darkens
  float z = h.x * -dot(rd, cam[2]); // the depth, as a camera would write it, so the flying bits hide behind bodies
  gl_FragDepth = h.x > 0.0 ? clamp((1.0005 - 0.1000 / z) * 0.5 + 0.5, 0.0, 1.0) : 1.0;
}