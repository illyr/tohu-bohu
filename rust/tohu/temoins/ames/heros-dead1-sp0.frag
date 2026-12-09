#version 300 es
#define GAME 1
#define DEAD 1
#define SP 0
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
const vec3 PAL[121] = vec3[](vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.0000, 0.0000), vec3(0.3297, 0.0090, 0.0210), vec3(0.8751, 0.7969, 0.6388), vec3(0.5295, 0.8671, 1.0000), vec3(0.7969, 0.9240, 1.0000), vec3(0.0385, 0.0254, 0.0478), vec3(0.0078, 0.0041, 0.0029), vec3(1.0000, 0.1011, 0.0023), vec3(0.1011, 0.0303, 0.1390), vec3(0.1975, 0.2590, 0.0170), vec3(0.3297, 0.8751, 0.1166), vec3(0.1975, 0.0658, 0.0189), vec3(0.1573, 0.5356, 0.0278), vec3(0.1113, 0.0963, 0.0824), vec3(0.2758, 0.3297, 0.4313), vec3(0.5860, 0.0781, 0.1113), vec3(0.9075, 0.8913, 0.8592), vec3(0.0066, 0.0037, 0.0104), vec3(0.0189, 0.1011, 0.2195), vec3(0.1573, 0.1011, 0.2590), vec3(0.0385, 0.0046, 0.0104), vec3(0.9240, 0.9075, 0.8592), vec3(0.3993, 0.0619, 0.1166), vec3(0.3297, 0.0231, 0.0546), vec3(0.1011, 0.0008, 0.0046), vec3(0.7299, 0.7667, 0.8277), vec3(0.6456, 0.0097, 0.0415), vec3(0.5605, 0.0189, 0.0278), vec3(0.0658, 0.0210, 0.0055), vec3(0.6941, 0.0254, 0.0189), vec3(0.2011, 0.0658, 0.0119), vec3(0.7519, 0.3297, 0.0356), vec3(0.8913, 0.5480, 0.0254), vec3(0.3392, 0.3297, 0.4313), vec3(1.0000, 0.6941, 0.0385), vec3(0.9075, 0.9658, 1.0000), vec3(0.8751, 0.7227, 1.0000), vec3(1.0000, 1.0000, 1.0000), vec3(0.3297, 0.1701, 0.1220), vec3(0.1573, 0.0738, 0.0546), vec3(0.5605, 0.3297, 0.2428), vec3(0.8913, 0.8277, 0.6800), vec3(0.1573, 0.1011, 0.2590), vec3(0.8913, 0.8122, 0.6941), vec3(0.0658, 0.0303, 0.0170), vec3(0.1975, 0.0658, 0.0189), vec3(0.3297, 0.7227, 0.8751), vec3(0.0189, 0.0090, 0.0385), vec3(0.0385, 0.0135, 0.0104), vec3(0.0090, 0.0066, 0.0189), vec3(0.9075, 0.8913, 0.8592), vec3(0.8122, 0.2428, 0.0385), vec3(0.1573, 0.1011, 0.2590), vec3(0.4878, 0.8434, 0.9406), vec3(0.0189, 0.0090, 0.0385), vec3(0.8122, 0.7818, 0.7227), vec3(0.7299, 0.4098, 0.1332), vec3(0.9240, 0.7969, 0.5860), vec3(0.8122, 0.3993, 0.2845), vec3(0.0189, 0.0090, 0.0385), vec3(0.1573, 0.1011, 0.2590), vec3(0.1450, 0.0478, 0.0170), vec3(0.8122, 0.5356, 0.0781), vec3(0.1975, 0.0658, 0.0189), vec3(0.1011, 0.0303, 0.0055), vec3(0.2120, 0.2590, 0.1011), vec3(0.0738, 0.1011, 0.0385), vec3(0.6388, 0.5860, 0.3021), vec3(0.8913, 0.8122, 0.6941), vec3(0.1573, 0.1011, 0.2590), vec3(0.8122, 0.5356, 0.0478), vec3(0.0189, 0.0090, 0.0385), vec3(0.6941, 0.1166, 0.1905), vec3(0.3993, 0.0170, 0.0000), vec3(0.5356, 0.1390, 0.0005), vec3(0.0119, 0.0152, 0.0066), vec3(0.3587, 0.2271, 0.1220), vec3(0.1573, 0.0869, 0.0478), vec3(0.8671, 0.7667, 0.5860), vec3(0.6941, 0.5860, 0.3587), vec3(0.0385, 0.0254, 0.0254), vec3(0.1573, 0.1011, 0.2590), vec3(0.1450, 0.0478, 0.0170), vec3(0.5860, 0.3993, 0.0619), vec3(0.0189, 0.0090, 0.0385), vec3(0.0658, 0.0356, 0.0170), vec3(0.2590, 0.1450, 0.0781), vec3(0.1113, 0.0582, 0.0329), vec3(0.8277, 0.7445, 0.5860), vec3(0.6941, 0.5732, 0.3889), vec3(0.6941, 0.3993, 0.0619), vec3(0.8913, 0.4423, 0.0254), vec3(0.1573, 0.1011, 0.2590), vec3(0.6941, 0.4423, 0.1166), vec3(0.0385, 0.0254, 0.0254), vec3(0.5860, 0.6388, 0.7083), vec3(0.0189, 0.0090, 0.0385), vec3(0.0658, 0.0329, 0.0170), vec3(0.1573, 0.3587, 0.0478), vec3(0.0446, 0.1450, 0.0189), vec3(0.7969, 0.7372, 0.3489), vec3(0.6941, 0.7519, 0.1166), vec3(0.0385, 0.0189, 0.0254), vec3(0.1573, 0.1011, 0.2590), vec3(0.4423, 0.2195, 0.0619), vec3(0.1975, 0.0658, 0.0189), vec3(0.3297, 0.8751, 0.1166), vec3(0.0189, 0.0090, 0.0385), vec3(0.0231, 0.0781, 0.0104), vec3(0.8122, 0.7519, 0.6661), vec3(0.3993, 0.3204, 0.2508), vec3(0.8122, 0.3587, 0.3993), vec3(0.1573, 0.1011, 0.2590), vec3(0.8122, 0.5356, 0.0781), vec3(0.1450, 0.0478, 0.0170), vec3(0.0385, 0.0254, 0.0478), vec3(1.0000, 1.0000, 1.0000), vec3(0.0189, 0.0090, 0.0385), vec3(0.1975, 0.1450, 0.1062));
const vec3 PROP[121] = vec3[](vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.0000, 0.0000), vec3(0.7000, 0.0000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.9000, 0.0000, 0.2500), vec3(0.5000, 0.3000, 0.1200), vec3(0.4000, 0.0000, 0.0000), vec3(0.1000, 0.0000, 0.0000), vec3(0.0000, 0.0000, 1.2000), vec3(0.2000, 0.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(0.6000, 0.0000, 0.8000), vec3(0.1000, 0.0000, 0.0000), vec3(0.8000, 0.0000, 0.1500), vec3(0.0000, 0.6000, 0.0000), vec3(0.1000, 0.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(0.6000, 0.0000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.6000, 0.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.2000, 0.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.9000, 0.0000, 0.0000), vec3(1.0000, 0.0000, 0.0000), vec3(0.7500, 0.0000, 0.0000), vec3(0.6000, 0.0000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.4000, 0.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(0.4000, 0.0000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.0000, 0.0000, 0.6000), vec3(0.3000, 0.0000, 0.9000), vec3(0.0000, 0.0000, 2.2000), vec3(0.0000, 0.0000, 0.7000), vec3(0.1500, 0.0000, 0.0000), vec3(0.1500, 0.0000, 0.0000), vec3(0.1000, 0.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.2000, 0.0000, 0.0000), vec3(0.1000, 0.0000, 0.0000), vec3(0.9000, 0.0000, 0.5000), vec3(1.0000, 0.0000, 0.0000), vec3(0.0000, 0.5000, 0.0000), vec3(0.2500, 0.0000, 0.0000), vec3(0.1000, 0.5000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.9000, 0.0000, 0.5000), vec3(1.0000, 0.0000, 0.0000), vec3(0.0000, 0.5000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.1000, 0.5000, 0.0000), vec3(1.0000, 0.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.2000, 0.0000, 0.0000), vec3(0.9000, 0.0000, 0.0000), vec3(0.1500, 0.0000, 0.0000), vec3(0.0000, 0.5000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.2000, 0.0000, 0.0000), vec3(0.4000, 0.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(1.0000, 0.0000, 0.2000), vec3(1.0000, 0.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(0.0000, 0.0000, 0.3500), vec3(0.0000, 0.0000, 0.3500), vec3(0.0000, 0.5000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.4000, 0.0000, 0.0000), vec3(0.0000, 0.6000, 0.0000), vec3(0.2000, 0.0000, 0.0000), vec3(0.1000, 0.0000, 0.4500), vec3(1.0000, 0.0000, 0.0000), vec3(0.0000, 0.5000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(1.0000, 0.0000, 0.1500), vec3(0.0000, 1.0000, 0.0000), vec3(0.2000, 0.0000, 0.0000), vec3(0.5000, 0.0000, 0.0000), vec3(1.0000, 0.0000, 0.0000), vec3(1.0000, 0.0000, 0.0000), vec3(0.0000, 0.5000, 0.0000), vec3(0.6000, 0.0000, 0.0000), vec3(0.6000, 0.0000, 0.0000), vec3(0.4000, 0.0000, 0.0000), vec3(1.0000, 0.0000, 0.0000), vec3(0.2000, 0.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.3000, 0.0000, 0.0000), vec3(0.1000, 0.0000, 0.0000), vec3(0.6000, 0.0000, 1.2000), vec3(1.0000, 0.0000, 0.0000), vec3(0.0000, 0.5000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(0.2000, 0.4000, 0.0000), vec3(0.0500, 0.5000, 0.0000), vec3(0.9000, 0.0000, 0.0000), vec3(0.2000, 0.0000, 0.0000), vec3(0.4000, 0.0000, 0.0000), vec3(0.0000, 1.0000, 0.0000), vec3(1.0000, 0.0000, 0.0000), vec3(0.0000, 0.5000, 0.0000));
const float WOUND = 3.0;
const float BONE = 4.0;
const float ICE = 5.0;
const float FROST = 6.0;
const float QUILLC = 7.0;
const float CHAR = 8.0;
const float EMBER = 9.0;
const float BRUISE = 10.0;
const float ACIDB = 11.0;
const float ACID = 12.0;
const float WOODC = 13.0;
const float GOO = 14.0;
const float ASH = 15.0;
const float STONEC = 16.0;
const float GUTS = 17.0;
const float EYEWHITE = 18.0;
const float XEYE = 19.0;
const float CRACK = 20.0;
const float SCARF = 21.0;
const float SNARL = 22.0;
const float TEETH = 23.0;
const float TONGUE = 24.0;
const float MOUTHR = 25.0;
const float BLOODP = 26.0;
const float PINSTEEL = 27.0;
const float PINHEAD = 28.0;
const float TRAW = 29.0;
const float TMOUST = 30.0;
const float TTARGET = 31.0;
const float TDUNG = 32.0;
const float TSNAIL = 33.0;
const float TTHUMB = 34.0;
const float TEARS = 35.0;
const float XRAY = 36.0;
const float BONEX = 37.0;
const float VANISH = 38.0;
const float ESS = 39.0;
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
float plinth(vec3 p) { vec2 d = vec2(length(p.xz * vec2(0.7761, 1.6)) - 5.6, abs(p.y + 0.18) - 0.06); return (min(max(d.x, d.y), 0.0) + length(max(d, 0.0)) - 0.12) * 0.6; }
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

vec2 morse_head(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.1882, 0.0188)); if (bd > 0.7852) return vec2(bd - 0.5352, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.1400, 0.0000)), vec3(0.2625, 0.2375, 0.2500)); a = S(a, d, 40.0, K * 0.0300);
  
#if GRIN
  d = sdEll((qs - vec3(0.0600, 0.1050, 0.2000)), vec3(0.0800, 0.0600, 0.0800)); a = S(a, d, 42.0, K * 0.0300);
#else
  d = sdEll((qs - vec3(0.0750, 0.0600, 0.2000)), vec3(0.1100, 0.0935, 0.0990)); a = S(a, d, 42.0, K * 0.0300);
#endif

  
#if GRIN
  d = sdRC(qs, vec3(0.1700, 0.0300, 0.1500), vec3(0.2700, -0.2200, 0.2200), 0.0300, 0.0060); a = S(a, d, 43.0, K * 0.0000);
#else
  d = sdRC(qs, vec3(0.0700, 0.0400, 0.2500), vec3(0.0700, -0.2400, 0.2500), 0.0300, 0.0060); a = S(a, d, 43.0, K * 0.0000);
#endif

  d = sdEll((q - vec3(0.0000, 0.1300, 0.2700)), vec3(0.0400, 0.0400, 0.0400)); a = S(a, d, 49.0, K * 0.0050);
  if (XE) { d = sdX((qs - vec3(0.1200, 0.2200, 0.2000)), 0.0440) + XG; a = S(a, d, 19.0, 0.0); } else { d = EYEUP(sdEll((qs - vec3(0.1200, 0.2200, 0.2000)), vec3(0.0300, 0.0400, 0.0350)), 0.0132); a = S(a, d, 49.0, K * 0.0000); }
  d = sdCCone((q - vec3(0.0000, 0.3600, -0.0100)), 0.0800, 0.2500, 0.2100) - 0.006; a = S(a, d, 44.0, K * 0.0000);
  d = sdEll((q - vec3(0.0000, 0.4800, -0.0100)), vec3(0.0700, 0.0700, 0.0700)); a = S(a, d, 44.0, K * 0.0200);
  d = sdCCone((q - vec3(0.0000, 0.2900, -0.0100)), 0.0250, 0.2600, 0.2550) - 0.006; a = S(a, d, 45.0, K * 0.0000);
#if DEAD
  if (SUR > 0.0) { vec2 p = (q.xy - vec2(0.0000, -0.0400)) / vec2(0.8, 1.0); float m2 = max(length(p) - 0.1000 * SUR, 0.0200 - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, SNARL); } // the « o »: dug in the skin, as the leer's mouth
#endif
#if GRIN
  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2(0.0000, 0.0000), 0.2600, 0.0200, SNARL);
  a = lid(q, a, vec3(-0.1200, 0.2200, 0.2000), vec3(0.0405, 0.0520, 0.0483), -0.1500, 0.5900, 40.0);
  a = brow(q, a, h0.x, vec2(-0.1170, 0.2800), 0.0672, 0.0160, 0.0192, -0.1200, -1.0000, 0.0200, 50.0);
  a = lid(q, a, vec3(0.1200, 0.2200, 0.2000), vec3(0.0405, 0.0520, 0.0483), 0.4000, 0.0000, 40.0); a = lidLo(q, a, vec3(0.1200, 0.2200, 0.2000), vec3(0.0405, 0.0520, 0.0483), -0.1000, 0.6, 40.0);
  a = brow(q, a, h0.x, vec2(0.1230, 0.2640), 0.0672, 0.0160, 0.0080, 0.4500, 1.0000, 0.0200, 50.0);
#endif
  return a;
}
vec2 morse_torso(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.4000, 0.0440)); if (bd > 0.7605) return vec2(bd - 0.5105, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.4000, 0.0000)), vec3(0.4200, 0.4620, 0.3570)); a = S(a, d, 40.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.3600, 0.2200)), vec3(0.3000, 0.3300, 0.1650)); a = S(a, d, 42.0, K * 0.0300);
  { vec3 L = (mat3(0.8253, -0.5646, 0.0000, 0.5646, 0.8253, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(0.0000, 0.4500, 0.0000))); d = max(a.x - 0.0200, abs(L.y) - 0.0350); } a = S(a, d, 46.0, 0.0);
  return a;
}
vec2 morse_arm(vec3 q) {
  float bd = length(q - vec3(0.0450, -0.3000, 0.0750)); if (bd > 0.6873) return vec2(bd - 0.4373, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0600, -0.2200, 0.0300), 0.1200, 0.1025); a = S(a, d, 40.0, K * 0.0300);
  d = sdRC(q, vec3(0.0600, -0.2200, 0.0300), vec3(0.0600, -0.4200, 0.1000), 0.1025, 0.0850); a = S(a, d, 40.0, K * 0.0300);
  d = sdEll((q - vec3(0.0600, -0.5600, 0.1200)), vec3(0.1150, 0.1500, 0.0500)); a = S(a, d, 41.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, -0.6200, 0.1300), vec3(-0.0060, -0.6800, 0.1500), 0.0200, 0.0150); a = S(a, d, 41.0, K * 0.0100);
  d = sdRC(q, vec3(-0.0060, -0.6800, 0.1500), vec3(-0.0098, -0.7178, 0.1626), 0.0140, 0.0021); a = S(a, d, 43.0, K * 0.0000);
  d = sdRC(q, vec3(0.0400, -0.6200, 0.1300), vec3(0.0380, -0.6800, 0.1500), 0.0200, 0.0150); a = S(a, d, 41.0, K * 0.0100);
  d = sdRC(q, vec3(0.0380, -0.6800, 0.1500), vec3(0.0367, -0.7179, 0.1626), 0.0140, 0.0021); a = S(a, d, 43.0, K * 0.0000);
  d = sdRC(q, vec3(0.0800, -0.6200, 0.1300), vec3(0.0820, -0.6800, 0.1500), 0.0200, 0.0150); a = S(a, d, 41.0, K * 0.0100);
  d = sdRC(q, vec3(0.0820, -0.6800, 0.1500), vec3(0.0833, -0.7179, 0.1626), 0.0140, 0.0021); a = S(a, d, 43.0, K * 0.0000);
  d = sdRC(q, vec3(0.1200, -0.6200, 0.1300), vec3(0.1260, -0.6800, 0.1500), 0.0200, 0.0150); a = S(a, d, 41.0, K * 0.0100);
  d = sdRC(q, vec3(0.1260, -0.6800, 0.1500), vec3(0.1298, -0.7178, 0.1626), 0.0140, 0.0021); a = S(a, d, 43.0, K * 0.0000);
  return a;
}
vec2 morse_leg(vec3 q) {
  float bd = length(q - vec3(0.0249, -0.2699, 0.0449)); if (bd > 0.5634) return vec2(bd - 0.3134, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, -0.1600, 0.0000)), vec3(0.1600, 0.1920, 0.1760)); a = S(a, d, 40.0, K * 0.0300);
  d = sdRBox((q - vec3(0.0300, -0.3600, 0.0700)), vec3(0.1200, 0.0400, 0.1700), 0.0200); a = S(a, d, 41.0, K * 0.0200);
  return a;
}
vec2 morse_weapon(vec3 q) {
  float bd = length(q - vec3(0.0000, -0.0295, 0.0000)); if (bd > 1.2455) return vec2(bd - 0.9955, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, -1.0000, 0.0000), vec3(0.0000, 0.7000, 0.0000), 0.0250, 0.0250); a = S(a, d, 47.0, K * 0.0000);
  d = sdCCone((q - vec3(0.0000, 0.6800, 0.0000)), 0.0400, 0.0350, 0.0350) - 0.006; a = S(a, d, 46.0, K * 0.0000);
  d = sdRC(q, vec3(0.0000, 0.7300, 0.0000), vec3(0.0000, 0.9600, 0.0000), 0.0600, 0.0060); a = S(a, d, 48.0, K * 0.0000);
  d = sdRBox((mat3(0.8253, 0.5646, 0.0000, -0.5646, 0.8253, 0.0000, 0.0000, 0.0000, 1.0000) * (qs - vec3(0.0500, 0.7600, 0.0000))), vec3(0.0700, 0.0150, 0.0150), 0.0075); a = S(a, d, 48.0, K * 0.0000);
  return a;
}
vec2 morse_armg(vec3 q) {
  float bd = length(q - vec3(0.0213, -0.1925, 0.0325)); if (bd > 0.5754) return vec2(bd - 0.3254, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0600, -0.2200, 0.0300), 0.1200, 0.1025); a = S(a, d, 40.0, K * 0.0300);
  d = sdRC(q, vec3(0.0600, -0.2200, 0.0300), vec3(0.0600, -0.4200, 0.1000), 0.1025, 0.0850); a = S(a, d, 40.0, K * 0.0300);
  return a;
}
vec2 morse_fist(vec3 q) {
  float bd = length(q - vec3(-0.0613, -0.4880, 0.1468)); if (bd > 0.3864) return vec2(bd - 0.1364, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(-0.0600, -0.4312, 0.0693), vec3(-0.0600, -0.4344, 0.2049), 0.0286, 0.0442); a = S(a, d, 41.0, K * 0.0200);
  d = sdRC(q, vec3(-0.0430, -0.4480, 0.0549), vec3(-0.0121, -0.4813, 0.0523), 0.0260, 0.0247); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0121, -0.4813, 0.0523), vec3(-0.0213, -0.5257, 0.0487), 0.0247, 0.0234); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0213, -0.5257, 0.0487), vec3(-0.0579, -0.5440, 0.0473), 0.0234, 0.0221); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0579, -0.5440, 0.0473), vec3(-0.0937, -0.5620, 0.0459), 0.0140, 0.0021); a = S(a, d, 43.0, K * 0.0000);
  d = sdRC(q, vec3(-0.0430, -0.4516, 0.1008), vec3(-0.0121, -0.4849, 0.0981), 0.0260, 0.0247); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0121, -0.4849, 0.0981), vec3(-0.0213, -0.5293, 0.0946), 0.0247, 0.0234); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0213, -0.5293, 0.0946), vec3(-0.0579, -0.5477, 0.0931), 0.0234, 0.0221); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0579, -0.5477, 0.0931), vec3(-0.0937, -0.5656, 0.0917), 0.0140, 0.0021); a = S(a, d, 43.0, K * 0.0000);
  d = sdRC(q, vec3(-0.0430, -0.4553, 0.1466), vec3(-0.0121, -0.4886, 0.1440), 0.0260, 0.0247); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0121, -0.4886, 0.1440), vec3(-0.0213, -0.5329, 0.1405), 0.0247, 0.0234); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0213, -0.5329, 0.1405), vec3(-0.0579, -0.5513, 0.1390), 0.0234, 0.0221); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0579, -0.5513, 0.1390), vec3(-0.0937, -0.5693, 0.1376), 0.0140, 0.0021); a = S(a, d, 43.0, K * 0.0000);
  d = sdRC(q, vec3(-0.0430, -0.4589, 0.1925), vec3(-0.0121, -0.4922, 0.1898), 0.0260, 0.0247); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0121, -0.4922, 0.1898), vec3(-0.0213, -0.5366, 0.1863), 0.0247, 0.0234); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0213, -0.5366, 0.1863), vec3(-0.0579, -0.5550, 0.1849), 0.0234, 0.0221); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0579, -0.5550, 0.1849), vec3(-0.0937, -0.5729, 0.1834), 0.0140, 0.0021); a = S(a, d, 43.0, K * 0.0000);
  d = sdRC(q, vec3(-0.0600, -0.4470, 0.2373), vec3(-0.1009, -0.4766, 0.2349), 0.0312, 0.0290); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1009, -0.4766, 0.2349), vec3(-0.1084, -0.5202, 0.2315), 0.0290, 0.0269); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1084, -0.5202, 0.2315), vec3(-0.0856, -0.5514, 0.2290), 0.0269, 0.0247); a = S(a, d, 41.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0856, -0.5514, 0.2290), vec3(-0.0621, -0.5836, 0.2264), 0.0140, 0.0021); a = S(a, d, 43.0, K * 0.0000);
  return a;
}
vec2 morse_arm0(vec3 l) { vec2 a = S2(morse_armg(vec3(-l.x, l.y, l.z)), morse_fist(l), K * 0.02); vec2 w = morse_weapon(mat3(1.0000, 0.0000, 0.0000, 0.0000, -0.0791, -0.9969, 0.0000, 0.9969, -0.0791) * (l - vec3(-0.0600, -0.5000, 0.1200)) / WS); a = S2(a, vec2(w.x * WS, w.y), 0.0); return a; }
vec2 morse_trunk(vec3 l, float u) { vec2 b = morse_torso(l); return b; }
vec2 morse_alive(vec3 q, float u) {
  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)
  vec2 a = morse_trunk(Q * F[0], u) + vec2(0.0, 1000.0);
  a = S2(a, morse_head(Q * F[1]) + vec2(0.0, 2000.0), K * 0.03);
  a = S2(a, morse_arm0(Q * F[2]) + vec2(0.0, 3000.0), K * 0.02);
  a = S2(a, morse_arm(Q * F[3]) + vec2(0.0, 4000.0), K * 0.02);
  a = S2(a, morse_leg(Q * F[4]) + vec2(0.0, 5000.0), K * 0.02);
  a = S2(a, morse_leg(Q * F[5]) + vec2(0.0, 6000.0), K * 0.02);
  return a;
}

vec2 manchot_head(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.1200, 0.0690)); if (bd > 0.5122) return vec2(bd - 0.2622, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.1200, 0.0000)), vec3(0.1900, 0.1900, 0.1900)); a = S(a, d, 51.0, K * 0.0300);
  d = sdEll((qs - vec3(0.0800, 0.1500, 0.1550)), vec3(0.0600, 0.0600, 0.0300)); a = S(a, d, 52.0, K * 0.0000);
  if (XE) { d = sdX((qs - vec3(0.0800, 0.1500, 0.1800)), 0.0330) + XG; a = S(a, d, 19.0, 0.0); } else { d = EYEUP(sdEll((qs - vec3(0.0800, 0.1500, 0.1800)), vec3(0.0300, 0.0300, 0.0300)), 0.0099); a = S(a, d, 56.0, K * 0.0000); }
  d = sdRC(q, vec3(0.0000, 0.0800, 0.1650), vec3(0.0000, 0.0800, 0.3200), 0.0500, 0.0080); a = S(a, d, 53.0, K * 0.0100);
#if DEAD
  if (SUR > 0.0) { vec2 p = (q.xy - vec2(0.0000, 0.0200)) / vec2(0.8, 1.0); float m2 = max(length(p) - 0.1000 * SUR, 0.0200 - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, MOUTHR); } // the « o »: dug in the skin, as the leer's mouth
#endif
#if GRIN
  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2(0.0000, 0.0600), 0.2600, 0.0200, MOUTHR);
  a = lid(q, a, vec3(-0.0800, 0.1500, 0.1550), vec3(0.0750, 0.0750, 0.0540), -0.1500, 0.5900, 51.0);
  a = brow(q, a, h0.x, vec2(-0.0740, 0.2400), 0.0840, 0.0150, 0.0180, -0.1200, -1.0000, 0.0200, 57.0);
  a = lid(q, a, vec3(0.0800, 0.1500, 0.1550), vec3(0.0750, 0.0750, 0.0540), 0.4000, 0.0000, 51.0); a = lidLo(q, a, vec3(0.0800, 0.1500, 0.1550), vec3(0.0750, 0.0750, 0.0540), -0.1000, 0.6, 51.0);
  a = brow(q, a, h0.x, vec2(0.0860, 0.2160), 0.0840, 0.0150, 0.0075, 0.4500, 1.0000, 0.0200, 57.0);
#endif
  return a;
}
vec2 manchot_torso(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.4696, 0.0000)); if (bd > 0.8266) return vec2(bd - 0.5766, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.4000, 0.0000)), vec3(0.2800, 0.4340, 0.2520)); a = S(a, d, 51.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.3600, 0.0900)), vec3(0.2208, 0.3360, 0.1680)); a = S(a, d, 52.0, K * 0.0200);
  d = sdCCone((q - vec3(0.0000, 0.7800, 0.0000)), 0.0350, 0.1900, 0.1500) - 0.006; a = S(a, d, 54.0, K * 0.0000);
  d = sdRBox((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.8776, -0.4794, 0.0000, 0.4794, 0.8776) * (q - vec3(0.0000, 0.0800, -0.2600))), vec3(0.0700, 0.0200, 0.0800), 0.0100); a = S(a, d, 51.0, K * 0.0300);
  return a;
}
vec2 manchot_arm(vec3 q) {
  float bd = length(q - vec3(0.0358, -0.1968, 0.0000)); if (bd > 0.4614) return vec2(bd - 0.2114, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((mat3(0.9838, -0.1790, 0.0000, 0.1790, 0.9838, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(0.0358, -0.1968, 0.0000))), vec3(0.0320, 0.2100, 0.0850)); a = S(a, d, 51.0, K * 0.0200);
  d = sdEll((mat3(0.9838, -0.1790, 0.0000, 0.1790, 0.9838, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(0.0238, -0.2091, -0.0200))), vec3(0.0200, 0.1850, 0.0620)); a = S(a, d, 52.0, K * 0.0100);
  return a;
}
vec2 manchot_leg(vec3 q) {
  float bd = length(q - vec3(0.0000, -0.0951, 0.0551)); if (bd > 0.3987) return vec2(bd - 0.1487, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdCCone((q - vec3(0.0000, -0.0400, 0.0000)), 0.0500, 0.0500, 0.0400) - 0.006; a = S(a, d, 53.0, K * 0.0000);
  d = sdRBox((q - vec3(0.0000, -0.1000, 0.0600)), vec3(0.0650, 0.0200, 0.1000), 0.0100); a = S(a, d, 53.0, K * 0.0200);
  return a;
}
vec2 manchot_weapon(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.0000, 0.0000)); if (bd > 0.4090) return vec2(bd - 0.1590, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.1540, 0.0000), 0.0500, 0.0050); a = S(a, d, 55.0, K * 0.0000);
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, -0.1540, 0.0000), 0.0500, 0.0050); a = S(a, d, 55.0, K * 0.0000);
  return a;
}
vec2 manchot_arm0(vec3 l) { vec2 a = manchot_arm(vec3(-l.x, l.y, l.z)); vec2 w = manchot_weapon(mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9211, -0.3894, 0.0000, 0.3894, 0.9211) * (l - vec3(-0.0700, -0.4000, 0.0500)) / WS); a = S2(a, vec2(w.x * WS, w.y), 0.0); return a; }
vec2 manchot_trunk(vec3 l, float u) { vec2 b = manchot_torso(l); return b; }
vec2 manchot_alive(vec3 q, float u) {
  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)
  vec2 a = manchot_trunk(Q * F[6], u) + vec2(0.0, 1000.0);
  a = S2(a, manchot_head(Q * F[7]) + vec2(0.0, 2000.0), K * 0.03);
  a = S2(a, manchot_arm0(Q * F[8]) + vec2(0.0, 3000.0), K * 0.02);
  a = S2(a, manchot_arm(Q * F[9]) + vec2(0.0, 4000.0), K * 0.02);
  a = S2(a, manchot_leg(Q * F[10]) + vec2(0.0, 5000.0), K * 0.02);
  a = S2(a, manchot_leg(Q * F[11]) + vec2(0.0, 6000.0), K * 0.02);
  return a;
}

vec2 fennec_ear(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.1475, 0.0000)); if (bd > 0.4775) return vec2(bd - 0.2275, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = max(sdRC(q, vec3(0.0000, 0.0200, 0.0000), vec3(0.0000, 0.3600, 0.0000), 0.1000, 0.0150), abs(q.z - 0.0000) - 0.0250) - 0.006; a = S(a, d, 58.0, K * 0.0000);
  d = max(sdRC(q, vec3(0.0000, 0.0500, 0.0220), vec3(0.0000, 0.3000, 0.0220), 0.0650, 0.0100), abs(q.z - 0.0220) - 0.0120) - 0.006; a = S(a, d, 60.0, K * 0.0000);
  return a;
}
vec2 fennec_head(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.2921, 0.0875)); if (bd > 0.6747) return vec2(bd - 0.4247, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  float tw = max(0.0, sin(UT * 1.3) - 0.85) * 2.0;
  d = sdEll((q - vec3(0.0000, 0.1600, 0.0000)), vec3(0.2090, 0.1805, 0.1900)); a = S(a, d, 58.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, 0.1000, 0.1300), vec3(0.0000, 0.1000, 0.3500), 0.0850, 0.0300); a = S(a, d, 59.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.0900, 0.1100)), vec3(0.1300, 0.0800, 0.0900)); a = S(a, d, 59.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.1150, 0.3500)), vec3(0.0340, 0.0340, 0.0340)); a = S(a, d, 61.0, K * 0.0050);
  if (XE) { d = sdX((qs - vec3(0.0850, 0.2000, 0.1500)), 0.0644) + XG; a = S(a, d, 19.0, 0.0); } else { d = EYEUP(sdEll((qs - vec3(0.0850, 0.2000, 0.1500)), vec3(0.0405, 0.0585, 0.0350)), 0.0193); a = S(a, d, 61.0, K * 0.0000); }
  a = S2(a, fennec_ear(roll(rx(qs - vec3(0.1000, 0.2800, -0.0200), tw), 0.3500)), K * 0.0200);
#if DEAD
  if (SUR > 0.0) { vec2 p = (q.xy - vec2(0.0000, 0.0280)) / vec2(0.8, 1.0); float m2 = max(length(p) - 0.1000 * SUR, 0.0200 - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, SNARL); } // the « o »: dug in the skin, as the leer's mouth
#endif
#if GRIN
  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2(0.0000, 0.0680), 0.2100, 0.0200, SNARL);
  a = lid(q, a, vec3(-0.0850, 0.2000, 0.1500), vec3(0.0526, 0.0733, 0.0483), -0.1500, 0.5900, 58.0);
  a = brow(q, a, h0.x, vec2(-0.0810, 0.2878), 0.0567, 0.0146, 0.0175, -0.1200, -1.0000, 0.0200, 66.0);
  a = lid(q, a, vec3(0.0850, 0.2000, 0.1500), vec3(0.0526, 0.0733, 0.0483), 0.4000, 0.0000, 58.0); a = lidLo(q, a, vec3(0.0850, 0.2000, 0.1500), vec3(0.0526, 0.0733, 0.0483), -0.1000, 0.6, 58.0);
  a = brow(q, a, h0.x, vec2(0.0891, 0.2644), 0.0567, 0.0146, 0.0073, 0.4500, 1.0000, 0.0200, 66.0);
#endif
  return a;
}
vec2 fennec_torso(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.2823, 0.0027)); if (bd > 0.5770) return vec2(bd - 0.3270, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.2100, 0.0000)), vec3(0.2000, 0.2200, 0.1700)); a = S(a, d, 58.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.2100, 0.1000)), vec3(0.1300, 0.1625, 0.0780)); a = S(a, d, 59.0, K * 0.0200);
  { vec3 L = (q - vec3(0.0000, 0.0500, 0.0000)); d = max(a.x - 0.0200, abs(L.y) - 0.0300); } a = S(a, d, 63.0, 0.0);
  d = sdRBox((q - vec3(0.0000, 0.0500, 0.1437)), vec3(0.0400, 0.0350, 0.0150), 0.0075); a = S(a, d, 64.0, K * 0.0000);
  d = sdCCone((q - vec3(0.0000, 0.4000, 0.0000)), 0.0400, 0.1700, 0.1300) - 0.006; a = S(a, d, 62.0, K * 0.0000);
  d = sdRBox((mat3(0.9888, -0.1494, 0.0000, 0.1494, 0.9888, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(0.0500, 0.3100, -0.1500))), vec3(0.0350, 0.1000, 0.0150), 0.0075); a = S(a, d, 62.0, K * 0.0100);
  d = sdRBox((mat3(0.9801, 0.1987, 0.0000, -0.1987, 0.9801, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(-0.0200, 0.3200, -0.1500))), vec3(0.0350, 0.0800, 0.0150), 0.0075); a = S(a, d, 62.0, K * 0.0100);
  return a;
}
vec2 fennec_arm(vec3 q) {
  float bd = length(q - vec3(0.0200, -0.1764, 0.0314)); if (bd > 0.5158) return vec2(bd - 0.2658, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0400, -0.1700, 0.0100), 0.0650, 0.0550); a = S(a, d, 58.0, K * 0.0300);
  d = sdRC(q, vec3(0.0400, -0.1700, 0.0100), vec3(0.0500, -0.3200, 0.0500), 0.0550, 0.0450); a = S(a, d, 58.0, K * 0.0300);
  d = sdEll((q - vec3(0.0500, -0.3550, 0.0650)), vec3(0.0500, 0.0400, 0.0550)); a = S(a, d, 59.0, K * 0.0200);
  d = sdCCone((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9689, 0.2474, 0.0000, -0.2474, 0.9689) * (q - vec3(0.0470, -0.2900, 0.0420))), 0.0140, 0.0540, 0.0540) - 0.006; a = S(a, d, 64.0, K * 0.0000);
  d = sdRC(q, vec3(0.0170, -0.3800, 0.0950), vec3(0.0110, -0.4050, 0.1150), 0.0170, 0.0128); a = S(a, d, 59.0, K * 0.0100);
  d = sdRC(q, vec3(0.0390, -0.3800, 0.0950), vec3(0.0370, -0.4050, 0.1150), 0.0170, 0.0128); a = S(a, d, 59.0, K * 0.0100);
  d = sdRC(q, vec3(0.0610, -0.3800, 0.0950), vec3(0.0630, -0.4050, 0.1150), 0.0170, 0.0128); a = S(a, d, 59.0, K * 0.0100);
  d = sdRC(q, vec3(0.0830, -0.3800, 0.0950), vec3(0.0890, -0.4050, 0.1150), 0.0170, 0.0128); a = S(a, d, 59.0, K * 0.0100);
  return a;
}
vec2 fennec_leg(vec3 q) {
  float bd = length(q - vec3(0.0000, -0.3025, 0.0150)); if (bd > 0.6053) return vec2(bd - 0.3553, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, -0.1000, 0.0000)), vec3(0.1000, 0.1500, 0.1100)); a = S(a, d, 58.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, -0.1800, 0.0000), vec3(0.0000, -0.4900, -0.0200), 0.0550, 0.0400); a = S(a, d, 58.0, K * 0.0300);
  d = sdRBox((q - vec3(0.0000, -0.5250, 0.0500)), vec3(0.0600, 0.0350, 0.1100), 0.0175); a = S(a, d, 59.0, K * 0.0200);
  return a;
}
vec2 fennec_weapon(vec3 q) {
  float bd = length(q - vec3(0.1073, 0.0000, 0.0000)); if (bd > 0.4782) return vec2(bd - 0.2282, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRBox((mat3(0.8253, 0.0000, -0.5646, 0.0000, 1.0000, 0.0000, 0.5646, 0.0000, 0.8253) * (q - vec3(0.1073, 0.0000, 0.0734))), vec3(0.1500, 0.0150, 0.0350), 0.0075); a = S(a, d, 65.0, K * 0.0000);
  d = sdRBox((mat3(0.8253, 0.0000, -0.5646, 0.0000, 1.0000, 0.0000, 0.5646, 0.0000, 0.8253) * (q - vec3(0.1651, 0.0000, 0.1129))), vec3(0.0300, 0.0175, 0.0360), 0.0088); a = S(a, d, 62.0, K * 0.0000);
  d = sdRBox((mat3(0.8253, 0.0000, 0.5646, 0.0000, 1.0000, 0.0000, -0.5646, 0.0000, 0.8253) * (q - vec3(0.1073, 0.0000, -0.0734))), vec3(0.1500, 0.0150, 0.0350), 0.0075); a = S(a, d, 65.0, K * 0.0000);
  d = sdRBox((mat3(0.8253, 0.0000, 0.5646, 0.0000, 1.0000, 0.0000, -0.5646, 0.0000, 0.8253) * (q - vec3(0.1651, 0.0000, -0.1129))), vec3(0.0300, 0.0175, 0.0360), 0.0088); a = S(a, d, 62.0, K * 0.0000);
  return a;
}
vec2 fennec_tail(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.0000, -0.2670)); if (bd > 0.6004) return vec2(bd - 0.3504, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.0000, 0.0000)), vec3(0.0700, 0.0700, 0.0700)); a = S(a, d, 58.0, K * 0.0300);
  d = sdEll((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9689, 0.2474, 0.0000, -0.2474, 0.9689) * (q - vec3(0.0000, 0.0000, -0.2700))), vec3(0.1140, 0.1140, 0.2400)); a = S(a, d, 58.0, K * 0.0400);
  d = sdEll((q - vec3(0.0000, 0.0800, -0.5000)), vec3(0.0800, 0.0800, 0.1040)); a = S(a, d, 61.0, K * 0.0200);
  return a;
}
vec2 fennec_armg(vec3 q) {
  float bd = length(q - vec3(0.0189, -0.1500, 0.0164)); if (bd > 0.4711) return vec2(bd - 0.2211, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0400, -0.1700, 0.0100), 0.0650, 0.0550); a = S(a, d, 58.0, K * 0.0300);
  d = sdRC(q, vec3(0.0400, -0.1700, 0.0100), vec3(0.0500, -0.3200, 0.0500), 0.0550, 0.0450); a = S(a, d, 58.0, K * 0.0300);
  d = sdCCone((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9689, 0.2474, 0.0000, -0.2474, 0.9689) * (q - vec3(0.0470, -0.2900, 0.0420))), 0.0140, 0.0540, 0.0540) - 0.006; a = S(a, d, 64.0, K * 0.0000);
  return a;
}
vec2 fennec_fist(vec3 q) {
  float bd = length(q - vec3(-0.0543, -0.3719, 0.0783)); if (bd > 0.3469) return vec2(bd - 0.0969, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(-0.0534, -0.3274, 0.0377), vec3(-0.0534, -0.3202, 0.1080), 0.0187, 0.0289); a = S(a, d, 59.0, K * 0.0200);
  d = sdRC(q, vec3(-0.0369, -0.3448, 0.0292), vec3(-0.0071, -0.3771, 0.0292), 0.0170, 0.0162); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0071, -0.3771, 0.0292), vec3(-0.0160, -0.4202, 0.0292), 0.0162, 0.0153); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0160, -0.4202, 0.0292), vec3(-0.0515, -0.4381, 0.0292), 0.0153, 0.0145); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0369, -0.3448, 0.0532), vec3(-0.0070, -0.3771, 0.0532), 0.0170, 0.0162); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0070, -0.3771, 0.0532), vec3(-0.0160, -0.4202, 0.0532), 0.0162, 0.0153); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0160, -0.4202, 0.0532), vec3(-0.0514, -0.4381, 0.0532), 0.0153, 0.0145); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0369, -0.3448, 0.0772), vec3(-0.0070, -0.3771, 0.0772), 0.0170, 0.0162); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0070, -0.3771, 0.0772), vec3(-0.0160, -0.4202, 0.0772), 0.0162, 0.0153); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0160, -0.4202, 0.0772), vec3(-0.0514, -0.4381, 0.0772), 0.0153, 0.0145); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0369, -0.3448, 0.1012), vec3(-0.0070, -0.3771, 0.1012), 0.0170, 0.0162); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0070, -0.3771, 0.1012), vec3(-0.0159, -0.4202, 0.1012), 0.0162, 0.0153); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0159, -0.4202, 0.1012), vec3(-0.0514, -0.4381, 0.1012), 0.0153, 0.0145); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0534, -0.3298, 0.1240), vec3(-0.0930, -0.3586, 0.1240), 0.0204, 0.0190); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0930, -0.3586, 0.1240), vec3(-0.1003, -0.4009, 0.1240), 0.0190, 0.0176); a = S(a, d, 59.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1003, -0.4009, 0.1240), vec3(-0.0782, -0.4313, 0.1240), 0.0176, 0.0162); a = S(a, d, 59.0, K * 0.0120);
  return a;
}
vec2 fennec_arm0(vec3 l) { vec2 a = S2(fennec_armg(vec3(-l.x, l.y, l.z)), fennec_fist(l), K * 0.02); vec2 w = fennec_weapon(mat3(-0.5640, 0.0000, -0.8258, 0.0000, 1.0000, 0.0000, 0.8258, 0.0000, -0.5640) * (l - vec3(-0.0500, -0.3900, 0.0070)) / WS); a = S2(a, vec2(w.x * WS, w.y), 0.0); return a; }
vec2 fennec_trunk(vec3 l, float u) { vec2 b = fennec_torso(l); b = S2(b, fennec_tail(yaw(l - vec3(0.0000, 0.0800, -0.1500), sin(u * 1.6) * 0.3)), K * 0.02); return b; }
vec2 fennec_alive(vec3 q, float u) {
  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)
  vec2 a = fennec_trunk(Q * F[12], u) + vec2(0.0, 1000.0);
  a = S2(a, fennec_head(Q * F[13]) + vec2(0.0, 2000.0), K * 0.03);
  a = S2(a, fennec_arm0(Q * F[14]) + vec2(0.0, 3000.0), K * 0.02);
  a = S2(a, fennec_arm(Q * F[15]) + vec2(0.0, 4000.0), K * 0.02);
  a = S2(a, fennec_leg(Q * F[16]) + vec2(0.0, 5000.0), K * 0.02);
  a = S2(a, fennec_leg(Q * F[17]) + vec2(0.0, 6000.0), K * 0.02);
  return a;
}

vec2 varan_head(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.0699, 0.1990)); if (bd > 0.5308) return vec2(bd - 0.2808, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.1000, 0.0600)), vec3(0.1200, 0.1140, 0.1380)); a = S(a, d, 67.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, 0.0700, 0.1300), vec3(0.0000, 0.0700, 0.3500), 0.0750, 0.0480); a = S(a, d, 67.0, K * 0.0400);
  d = sdRBox((q - vec3(0.0000, 0.0250, 0.2000)), vec3(0.0600, 0.0200, 0.1100), 0.0100); a = S(a, d, 69.0, K * 0.0200);
  d = sdRBox((mat3(0.9689, 0.2474, 0.0000, -0.2474, 0.9689, 0.0000, 0.0000, 0.0000, 1.0000) * (qs - vec3(0.0700, 0.1900, 0.1100))), vec3(0.0350, 0.0150, 0.0350), 0.0075); a = S(a, d, 68.0, K * 0.0100);
  d = sdEll((qs - vec3(0.1000, 0.1450, 0.1000)), vec3(0.0350, 0.0350, 0.0350)); a = S(a, d, 72.0, K * 0.0000);
  if (XE) { d = sdX(((qs - vec3(0.1340, 0.1450, 0.1100))).zyx, 0.0300) + XG; a = S(a, d, 19.0, 0.0); } else { d = EYEUP(sdRBox((qs - vec3(0.1340, 0.1450, 0.1100)), vec3(0.0050, 0.0225, 0.0100), 0.0025), 0.0090); a = S(a, d, 73.0, K * 0.0000); }
  d = sdEll((qs - vec3(0.0250, 0.0900, 0.3550)), vec3(0.0120, 0.0120, 0.0120)); a = S(a, d, 73.0, K * 0.0000);
  d = sdRBox((q - vec3(0.0000, 0.0300, 0.3800)), vec3(0.0075, 0.0040, 0.0400), 0.0020); a = S(a, d, 74.0, K * 0.0000);
  d = sdRBox((mat3(0.9394, 0.0000, 0.3429, 0.0000, 1.0000, 0.0000, -0.3429, 0.0000, 0.9394) * (qs - vec3(0.0150, 0.0300, 0.4400))), vec3(0.0075, 0.0040, 0.0350), 0.0020); a = S(a, d, 74.0, K * 0.0000);
#if DEAD
  if (SUR > 0.0) { vec2 p = (q.xy - vec2(0.0000, 0.0480)) / vec2(0.8, 1.0); float m2 = max(length(p) - 0.0800 * SUR, 0.0200 - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, SNARL); } // the « o »: dug in the skin, as the leer's mouth
#endif
#if GRIN
  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2(0.0000, 0.0800), 0.1600, 0.0200, SNARL);
  a = lid(q, a, vec3(-0.1000, 0.1450, 0.1000), vec3(0.0462, 0.0462, 0.0483), -0.1500, 0.5900, 67.0);
  a = brow(q, a, h0.x, vec2(-0.0965, 0.1975), 0.0490, 0.0088, 0.0105, -0.1200, -1.0000, 0.0200, 77.0);
  a = lid(q, a, vec3(0.1000, 0.1450, 0.1000), vec3(0.0462, 0.0462, 0.0483), 0.4000, 0.0000, 67.0); a = lidLo(q, a, vec3(0.1000, 0.1450, 0.1000), vec3(0.0462, 0.0462, 0.0483), -0.1000, 0.6, 67.0);
  a = brow(q, a, h0.x, vec2(0.1035, 0.1835), 0.0490, 0.0088, 0.0044, 0.4500, 1.0000, 0.0200, 77.0);
#endif
  return a;
}
vec2 varan_torso(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.2336, 0.0600)); if (bd > 0.6704) return vec2(bd - 0.4204, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9394, -0.3429, 0.0000, 0.3429, 0.9394) * (q - vec3(0.0000, 0.2800, 0.0600))), vec3(0.2200, 0.3410, 0.1980)); a = S(a, d, 67.0, K * 0.0300);
  d = sdEll((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9394, -0.3429, 0.0000, 0.3429, 0.9394) * (q - vec3(0.0000, 0.2338, 0.1283))), vec3(0.1530, 0.2380, 0.1020)); a = S(a, d, 69.0, K * 0.0200);
  d = sdRBox((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9394, -0.3429, 0.0000, 0.3429, 0.9394) * (q - vec3(0.0000, 0.1476, -0.1605))), vec3(0.0250, 0.0350, 0.0350), 0.0125); a = S(a, d, 68.0, K * 0.0200);
  d = sdRBox((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9394, -0.3429, 0.0000, 0.3429, 0.9394) * (q - vec3(0.0000, 0.2814, -0.1479))), vec3(0.0250, 0.0350, 0.0350), 0.0125); a = S(a, d, 68.0, K * 0.0200);
  d = sdRBox((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9394, -0.3429, 0.0000, 0.3429, 0.9394) * (q - vec3(0.0000, 0.4039, -0.1044))), vec3(0.0250, 0.0350, 0.0350), 0.0125); a = S(a, d, 68.0, K * 0.0200);
  d = sdRBox((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9394, -0.3429, 0.0000, 0.3429, 0.9394) * (q - vec3(0.0000, 0.5154, -0.0307))), vec3(0.0250, 0.0350, 0.0350), 0.0125); a = S(a, d, 68.0, K * 0.0200);
  d = sdCCone((q - vec3(0.0000, 0.0600, 0.0300)) * vec3(1.0, 1.0, 1.1111), 0.0400, 0.2100, 0.2000) - 0.006; a = S(a, d, 71.0, K * 0.0000);
  d = sdRBox((q - vec3(0.0000, -0.0400, 0.2200)), vec3(0.0500, 0.0900, 0.0100), 0.0050); a = S(a, d, 71.0, K * 0.0000);
  return a;
}
vec2 varan_arm(vec3 q) {
  float bd = length(q - vec3(0.0196, -0.1729, 0.0632)); if (bd > 0.5228) return vec2(bd - 0.2728, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0300, -0.1400, 0.0600), 0.0600, 0.0525); a = S(a, d, 67.0, K * 0.0300);
  d = sdRC(q, vec3(0.0300, -0.1400, 0.0600), vec3(0.0300, -0.2800, 0.1200), 0.0525, 0.0450); a = S(a, d, 67.0, K * 0.0300);
  d = sdEll((q - vec3(0.0300, -0.3100, 0.1300)), vec3(0.0525, 0.0336, 0.0420)); a = S(a, d, 67.0, K * 0.0200);
  d = sdRC(q, vec3(-0.0030, -0.3100, 0.1300), vec3(-0.0255, -0.3700, 0.1650), 0.0130, 0.0097); a = S(a, d, 67.0, K * 0.0100);
  d = sdRC(q, vec3(-0.0255, -0.3700, 0.1650), vec3(-0.0378, -0.4029, 0.1842), 0.0090, 0.0013); a = S(a, d, 70.0, K * 0.0000);
  d = sdRC(q, vec3(0.0190, -0.3100, 0.1300), vec3(0.0115, -0.3700, 0.1650), 0.0130, 0.0097); a = S(a, d, 67.0, K * 0.0100);
  d = sdRC(q, vec3(0.0115, -0.3700, 0.1650), vec3(0.0072, -0.4044, 0.1850), 0.0090, 0.0013); a = S(a, d, 70.0, K * 0.0000);
  d = sdRC(q, vec3(0.0410, -0.3100, 0.1300), vec3(0.0485, -0.3700, 0.1650), 0.0130, 0.0097); a = S(a, d, 67.0, K * 0.0100);
  d = sdRC(q, vec3(0.0485, -0.3700, 0.1650), vec3(0.0528, -0.4044, 0.1850), 0.0090, 0.0013); a = S(a, d, 70.0, K * 0.0000);
  d = sdRC(q, vec3(0.0630, -0.3100, 0.1300), vec3(0.0855, -0.3700, 0.1650), 0.0130, 0.0097); a = S(a, d, 67.0, K * 0.0100);
  d = sdRC(q, vec3(0.0855, -0.3700, 0.1650), vec3(0.0978, -0.4029, 0.1842), 0.0090, 0.0013); a = S(a, d, 70.0, K * 0.0000);
  d = sdCCone((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9211, -0.3894, 0.0000, 0.3894, 0.9211) * (q - vec3(0.0150, -0.0800, 0.0300))), 0.0120, 0.0640, 0.0640) - 0.006; a = S(a, d, 68.0, K * 0.0000);
  d = sdCCone((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9211, -0.3894, 0.0000, 0.3894, 0.9211) * (q - vec3(0.0300, -0.2200, 0.0950))), 0.0110, 0.0530, 0.0530) - 0.006; a = S(a, d, 68.0, K * 0.0000);
  return a;
}
vec2 varan_leg(vec3 q) {
  float bd = length(q - vec3(0.0000, -0.2533, 0.0525)); if (bd > 0.6001) return vec2(bd - 0.3501, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, -0.0800, 0.0000)), vec3(0.1300, 0.1690, 0.1560)); a = S(a, d, 67.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, -0.1800, 0.0200), vec3(0.0000, -0.3000, 0.1000), 0.0700, 0.0600); a = S(a, d, 67.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, -0.3000, 0.1000), vec3(0.0000, -0.4700, 0.0400), 0.0600, 0.0500); a = S(a, d, 67.0, K * 0.0300);
  d = sdRBox((q - vec3(0.0000, -0.4700, 0.1000)), vec3(0.0700, 0.0300, 0.1000), 0.0150); a = S(a, d, 67.0, K * 0.0200);
  d = sdRC(q, vec3(-0.0450, -0.4800, 0.1900), vec3(-0.0450, -0.4800, 0.2700), 0.0200, 0.0040); a = S(a, d, 70.0, K * 0.0000);
  d = sdRC(q, vec3(0.0000, -0.4800, 0.1900), vec3(0.0000, -0.4800, 0.2700), 0.0200, 0.0040); a = S(a, d, 70.0, K * 0.0000);
  d = sdRC(q, vec3(0.0450, -0.4800, 0.1900), vec3(0.0450, -0.4800, 0.2700), 0.0200, 0.0040); a = S(a, d, 70.0, K * 0.0000);
  return a;
}
vec2 varan_weapon(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.0575, 0.0000)); if (bd > 0.3975) return vec2(bd - 0.1475, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.0000, 0.0000)), vec3(0.0900, 0.0900, 0.0900)); a = S(a, d, 75.0, K * 0.0000);
  d = sdRC(q, vec3(0.0000, 0.0500, 0.0000), vec3(0.0000, 0.2000, 0.0000), 0.0600, 0.0050); a = S(a, d, 76.0, K * 0.0200);
  return a;
}
vec2 varan_tail(vec3 q) {
  float bd = length(q - vec3(0.0950, -0.2087, -0.5450)); if (bd > 1.0336) return vec2(bd - 0.7836, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, -0.2000, -0.3000), 0.1400, 0.1125); a = S(a, d, 67.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, -0.2000, -0.3000), vec3(0.0500, -0.4200, -0.6000), 0.1125, 0.0850); a = S(a, d, 67.0, K * 0.0300);
  d = sdRC(q, vec3(0.0500, -0.4200, -0.6000), vec3(0.1500, -0.5000, -0.9500), 0.0850, 0.0575); a = S(a, d, 67.0, K * 0.0300);
  d = sdRC(q, vec3(0.1500, -0.5000, -0.9500), vec3(0.3000, -0.5200, -1.2000), 0.0575, 0.0300); a = S(a, d, 67.0, K * 0.0300);
  d = sdRBox((q - vec3(0.0000, -0.1000, -0.3000)), vec3(0.0200, 0.0250, 0.0250), 0.0100); a = S(a, d, 68.0, K * 0.0100);
  d = sdRBox((q - vec3(0.0500, -0.3400, -0.6000)), vec3(0.0200, 0.0250, 0.0250), 0.0100); a = S(a, d, 68.0, K * 0.0100);
  d = sdRBox((q - vec3(0.1500, -0.4400, -0.9500)), vec3(0.0200, 0.0250, 0.0250), 0.0100); a = S(a, d, 68.0, K * 0.0100);
  return a;
}
vec2 varan_armg(vec3 q) {
  float bd = length(q - vec3(0.0121, -0.1325, 0.0525)); if (bd > 0.4582) return vec2(bd - 0.2082, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0300, -0.1400, 0.0600), 0.0600, 0.0525); a = S(a, d, 67.0, K * 0.0300);
  d = sdRC(q, vec3(0.0300, -0.1400, 0.0600), vec3(0.0300, -0.2800, 0.1200), 0.0525, 0.0450); a = S(a, d, 67.0, K * 0.0300);
  d = sdCCone((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9211, -0.3894, 0.0000, 0.3894, 0.9211) * (q - vec3(0.0150, -0.0800, 0.0300))), 0.0120, 0.0640, 0.0640) - 0.006; a = S(a, d, 68.0, K * 0.0000);
  d = sdCCone((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.9211, -0.3894, 0.0000, 0.3894, 0.9211) * (q - vec3(0.0300, -0.2200, 0.0950))), 0.0110, 0.0530, 0.0530) - 0.006; a = S(a, d, 68.0, K * 0.0000);
  return a;
}
vec2 varan_fist(vec3 q) {
  float bd = length(q - vec3(-0.0300, -0.3507, 0.1419)); if (bd > 0.3869) return vec2(bd - 0.1369, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(-0.0300, -0.2795, 0.1197)), vec3(0.0308, 0.0308, 0.0308)); a = S(a, d, 67.0, K * 0.0200);
  d = sdRC(q, vec3(-0.0029, -0.2976, 0.1126), vec3(0.0325, -0.3269, 0.1061), 0.0140, 0.0131); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(0.0325, -0.3269, 0.1061), vec3(0.0526, -0.3592, 0.1103), 0.0131, 0.0121); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(0.0526, -0.3592, 0.1103), vec3(0.0607, -0.3877, 0.1197), 0.0121, 0.0112); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(0.0607, -0.3877, 0.1197), vec3(0.0711, -0.4244, 0.1318), 0.0090, 0.0013); a = S(a, d, 70.0, K * 0.0000);
  d = sdRC(q, vec3(-0.0290, -0.3049, 0.0981), vec3(-0.0277, -0.3436, 0.0726), 0.0140, 0.0131); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0277, -0.3436, 0.0726), vec3(-0.0269, -0.3813, 0.0661), 0.0131, 0.0121); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0269, -0.3813, 0.0661), vec3(-0.0266, -0.4120, 0.0711), 0.0121, 0.0112); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0266, -0.4120, 0.0711), vec3(-0.0262, -0.4515, 0.0776), 0.0090, 0.0013); a = S(a, d, 70.0, K * 0.0000);
  d = sdRC(q, vec3(-0.0561, -0.2984, 0.1110), vec3(-0.0902, -0.3287, 0.1025), 0.0140, 0.0131); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0902, -0.3287, 0.1025), vec3(-0.1095, -0.3616, 0.1055), 0.0131, 0.0121); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1095, -0.3616, 0.1055), vec3(-0.1173, -0.3903, 0.1144), 0.0121, 0.0112); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1173, -0.3903, 0.1144), vec3(-0.1274, -0.4273, 0.1259), 0.0090, 0.0013); a = S(a, d, 70.0, K * 0.0000);
  d = sdRC(q, vec3(-0.0571, -0.2847, 0.1385), vec3(-0.0925, -0.2970, 0.1659), 0.0140, 0.0131); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0925, -0.2970, 0.1659), vec3(-0.1126, -0.3197, 0.1892), 0.0131, 0.0121); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1126, -0.3197, 0.1892), vec3(-0.1207, -0.3444, 0.2064), 0.0121, 0.0112); a = S(a, d, 67.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1207, -0.3444, 0.2064), vec3(-0.1311, -0.3760, 0.2284), 0.0090, 0.0013); a = S(a, d, 70.0, K * 0.0000);
  return a;
}
vec2 varan_arm0(vec3 l) { vec2 a = S2(varan_armg(vec3(-l.x, l.y, l.z)), varan_fist(l), K * 0.02); vec2 w = varan_weapon(mat3(1.0000, 0.0000, 0.0000, 0.0000, 1.0000, 0.0000, 0.0000, 0.0000, 1.0000) * (l - vec3(-0.0300, -0.3800, 0.1700)) / WS); a = S2(a, vec2(w.x * WS, w.y), 0.0); return a; }
vec2 varan_trunk(vec3 l, float u) { vec2 b = varan_torso(l); b = S2(b, varan_tail(yaw(l - vec3(0.0000, 0.0400, -0.1200), sin(u * 1.6) * 0.3)), K * 0.02); return b; }
vec2 varan_alive(vec3 q, float u) {
  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)
  vec2 a = varan_trunk(Q * F[18], u) + vec2(0.0, 1000.0);
  a = S2(a, varan_head(Q * F[19]) + vec2(0.0, 2000.0), K * 0.03);
  a = S2(a, varan_arm0(Q * F[20]) + vec2(0.0, 3000.0), K * 0.02);
  a = S2(a, varan_arm(Q * F[21]) + vec2(0.0, 4000.0), K * 0.02);
  a = S2(a, varan_leg(Q * F[22]) + vec2(0.0, 5000.0), K * 0.02);
  a = S2(a, varan_leg(Q * F[23]) + vec2(0.0, 6000.0), K * 0.02);
  return a;
}

vec2 bouquetin_head(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.2366, -0.0475)); if (bd > 0.6940) return vec2(bd - 0.4440, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdCCone((q - vec3(0.0000, 0.0400, 0.0000)), 0.0800, 0.1200, 0.0900) - 0.006; a = S(a, d, 78.0, K * 0.0400);
  d = sdEll((q - vec3(0.0000, 0.1600, 0.0400)), vec3(0.1350, 0.1500, 0.1725)); a = S(a, d, 78.0, K * 0.0400);
  d = sdEll((q - vec3(0.0000, 0.1000, 0.1700)), vec3(0.0680, 0.0640, 0.1150)); a = S(a, d, 80.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.1200, 0.2750)), vec3(0.0300, 0.0300, 0.0300)); a = S(a, d, 86.0, K * 0.0050);
  if (XE) { d = sdX((qs - vec3(0.0850, 0.2000, 0.1500)), 0.0374) + XG; a = S(a, d, 19.0, 0.0); } else { d = EYEUP(sdEll((qs - vec3(0.0850, 0.2000, 0.1500)), vec3(0.0260, 0.0340, 0.0300)), 0.0112); a = S(a, d, 86.0, K * 0.0000); }
  d = sdRC(q, vec3(0.0000, 0.0700, 0.1900), vec3(0.0000, -0.0700, 0.1900), 0.0400, 0.0048); a = S(a, d, 79.0, K * 0.0200);
  d = sdRC(qs, vec3(0.0922, 0.2040, 0.0000), vec3(0.2078, 0.2360, 0.0000), 0.0350, 0.0042); a = S(a, d, 79.0, K * 0.0100);
  d = sdRC(qs, vec3(0.0500, 0.2700, 0.0200), vec3(0.0800, 0.4200, -0.0200), 0.0500, 0.0425); a = S(a, d, 81.0, K * 0.0100);
  d = sdRC(qs, vec3(0.0800, 0.4200, -0.0200), vec3(0.1000, 0.5300, -0.1300), 0.0425, 0.0350); a = S(a, d, 81.0, K * 0.0100);
  d = sdRC(qs, vec3(0.1000, 0.5300, -0.1300), vec3(0.1100, 0.5500, -0.2700), 0.0350, 0.0275); a = S(a, d, 81.0, K * 0.0100);
  d = sdRC(qs, vec3(0.1100, 0.5500, -0.2700), vec3(0.1000, 0.4800, -0.3800), 0.0275, 0.0200); a = S(a, d, 81.0, K * 0.0100);
#if DEAD
  if (SUR > 0.0) { vec2 p = (q.xy - vec2(0.0000, 0.0330)) / vec2(0.8, 1.0); float m2 = max(length(p) - 0.0800 * SUR, 0.0200 - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, SNARL); } // the « o »: dug in the skin, as the leer's mouth
#endif
#if GRIN
  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2(0.0000, 0.0650), 0.1600, 0.0200, SNARL);
  a = lid(q, a, vec3(-0.0850, 0.2000, 0.1500), vec3(0.0359, 0.0451, 0.0425), -0.1500, 0.5900, 78.0);
  a = brow(q, a, h0.x, vec2(-0.0824, 0.2510), 0.0364, 0.0085, 0.0102, -0.1200, -1.0000, 0.0200, 87.0);
  a = lid(q, a, vec3(0.0850, 0.2000, 0.1500), vec3(0.0359, 0.0451, 0.0425), 0.4000, 0.0000, 78.0); a = lidLo(q, a, vec3(0.0850, 0.2000, 0.1500), vec3(0.0359, 0.0451, 0.0425), -0.1000, 0.6, 78.0);
  a = brow(q, a, h0.x, vec2(0.0876, 0.2374), 0.0364, 0.0085, 0.0043, 0.4500, 1.0000, 0.0200, 87.0);
#endif
  return a;
}
vec2 bouquetin_torso(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.3000, 0.0130)); if (bd > 0.5897) return vec2(bd - 0.3397, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.3000, 0.0000)), vec3(0.2600, 0.3250, 0.2210)); a = S(a, d, 78.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.2800, 0.1300)), vec3(0.1700, 0.2210, 0.0935)); a = S(a, d, 80.0, K * 0.0200);
  { vec3 L = (mat3(0.8253, 0.5646, 0.0000, -0.5646, 0.8253, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(0.0000, 0.3200, 0.0000))); d = max(a.x - 0.0200, abs(L.y) - 0.0350); } a = S(a, d, 83.0, 0.0);
  { vec3 L = (q - vec3(0.0000, 0.0800, 0.0000)); d = max(a.x - 0.0200, abs(L.y) - 0.0300); } a = S(a, d, 84.0, 0.0);
  return a;
}
vec2 bouquetin_arm(vec3 q) {
  float bd = length(q - vec3(0.0202, -0.1991, 0.0265)); if (bd > 0.5398) return vec2(bd - 0.2898, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0400, -0.2000, 0.0100), 0.0800, 0.0675); a = S(a, d, 78.0, K * 0.0300);
  d = sdRC(q, vec3(0.0400, -0.2000, 0.0100), vec3(0.0500, -0.3800, 0.0600), 0.0675, 0.0550); a = S(a, d, 78.0, K * 0.0300);
  d = sdEll((q - vec3(0.0500, -0.3700, 0.0650)), vec3(0.0680, 0.0442, 0.0680)); a = S(a, d, 80.0, K * 0.0200);
  d = sdEll((q - vec3(0.0280, -0.4300, 0.0750)), vec3(0.0315, 0.0483, 0.0462)); a = S(a, d, 82.0, K * 0.0100);
  d = sdEll((q - vec3(0.0720, -0.4300, 0.0750)), vec3(0.0315, 0.0483, 0.0462)); a = S(a, d, 82.0, K * 0.0100);
  return a;
}
vec2 bouquetin_leg(vec3 q) {
  float bd = length(q - vec3(0.0000, -0.4081, 0.0000)); if (bd > 0.7136) return vec2(bd - 0.4636, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, -0.1400, 0.0000)), vec3(0.1300, 0.1950, 0.1495)); a = S(a, d, 78.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, -0.2600, 0.0200), vec3(0.0000, -0.5000, -0.0600), 0.0700, 0.0600); a = S(a, d, 79.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, -0.5000, -0.0600), vec3(0.0000, -0.7400, 0.0000), 0.0600, 0.0500); a = S(a, d, 79.0, K * 0.0300);
  d = sdCCone((q - vec3(0.0000, -0.7750, 0.0200)), 0.0450, 0.0850, 0.0650) - 0.006; a = S(a, d, 82.0, K * 0.0100);
  return a;
}
vec2 bouquetin_weapon(vec3 q) {
  float bd = length(q - vec3(0.0000, -0.0600, 0.0000)); if (bd > 0.4410) return vec2(bd - 0.1910, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRBox((q - vec3(0.0000, -0.0600, 0.0000)), vec3(0.1200, 0.1000, 0.1100), 0.0500); a = S(a, d, 85.0, K * 0.0000);
  return a;
}
vec2 bouquetin_tail(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.0264, 0.0264)); if (bd > 0.3642) return vec2(bd - 0.1142, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0412, 0.0566), vec3(0.0000, -0.0412, -0.0566), 0.0600, 0.0072); a = S(a, d, 79.0, K * 0.0200);
  return a;
}
vec2 bouquetin_arm0(vec3 l) { vec2 a = bouquetin_arm(vec3(-l.x, l.y, l.z)); vec2 w = bouquetin_weapon(mat3(0.9553, 0.0000, -0.2955, 0.0000, 1.0000, 0.0000, 0.2955, 0.0000, 0.9553) * (l - vec3(-0.0500, -0.5000, 0.0800)) / WS); a = S2(a, vec2(w.x * WS, w.y), 0.0); return a; }
vec2 bouquetin_trunk(vec3 l, float u) { vec2 b = bouquetin_torso(l); b = S2(b, bouquetin_tail(yaw(l - vec3(0.0000, 0.1000, -0.2000), sin(u * 1.6) * 0.3)), K * 0.02); return b; }
vec2 bouquetin_alive(vec3 q, float u) {
  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)
  vec2 a = bouquetin_trunk(Q * F[24], u) + vec2(0.0, 1000.0);
  a = S2(a, bouquetin_head(Q * F[25]) + vec2(0.0, 2000.0), K * 0.03);
  a = S2(a, bouquetin_arm0(Q * F[26]) + vec2(0.0, 3000.0), K * 0.02);
  a = S2(a, bouquetin_arm(Q * F[27]) + vec2(0.0, 4000.0), K * 0.02);
  a = S2(a, bouquetin_leg(Q * F[28]) + vec2(0.0, 5000.0), K * 0.02);
  a = S2(a, bouquetin_leg(Q * F[29]) + vec2(0.0, 6000.0), K * 0.02);
  return a;
}

vec2 chouette_head(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.1923, 0.0625)); if (bd > 0.6075) return vec2(bd - 0.3575, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.1800, 0.0000)), vec3(0.2750, 0.2300, 0.2375)); a = S(a, d, 88.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.1700, 0.1700)), vec3(0.2300, 0.2000, 0.0700)); a = S(a, d, 90.0, K * 0.0300);
  d = sdCCone((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.0000, -1.0000, 0.0000, 1.0000, 0.0000) * (qs - vec3(0.0850, 0.2000, 0.2350))), 0.0150, 0.0700, 0.0700) - 0.006; a = S(a, d, 93.0, K * 0.0000);
  if (XE) { d = sdX((qs - vec3(0.0850, 0.2000, 0.2550)), 0.0440) + XG; a = S(a, d, 19.0, 0.0); } else { d = EYEUP(sdEll((qs - vec3(0.0850, 0.2000, 0.2550)), vec3(0.0400, 0.0400, 0.0200)), 0.0132); a = S(a, d, 98.0, K * 0.0000); }
  d = sdRC(q, vec3(0.0000, 0.1461, 0.2695), vec3(0.0000, 0.0539, 0.2305), 0.0350, 0.0042); a = S(a, d, 92.0, K * 0.0100);
  d = sdRC(qs, vec3(0.1388, 0.3263, 0.0000), vec3(0.2012, 0.4737, 0.0000), 0.0500, 0.0060); a = S(a, d, 89.0, K * 0.0200);
#if DEAD
  if (SUR > 0.0) { vec2 p = (q.xy - vec2(0.0000, -0.0050)) / vec2(0.8, 1.0); float m2 = max(length(p) - 0.1000 * SUR, 0.0200 - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, SNARL); } // the « o »: dug in the skin, as the leer's mouth
#endif
#if GRIN
  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2(0.0000, 0.0350), 0.2600, 0.0200, SNARL);
  a = lid(q, a, vec3(-0.0850, 0.2000, 0.2350), vec3(0.0865, 0.0865, 0.0483), -0.1500, 0.5900, 90.0);
  a = brow(q, a, h0.x, vec2(-0.0780, 0.3050), 0.0980, 0.0175, 0.0210, -0.1200, -1.0000, 0.0200, 99.0);
  a = lid(q, a, vec3(0.0850, 0.2000, 0.2350), vec3(0.0865, 0.0865, 0.0483), 0.4000, 0.0000, 90.0); a = lidLo(q, a, vec3(0.0850, 0.2000, 0.2350), vec3(0.0865, 0.0865, 0.0483), -0.1000, 0.6, 90.0);
  a = brow(q, a, h0.x, vec2(0.0920, 0.2770), 0.0980, 0.0175, 0.0088, 0.4500, 1.0000, 0.0200, 99.0);
#endif
  return a;
}
vec2 chouette_torso(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.4771, 0.0168)); if (bd > 0.8737) return vec2(bd - 0.6237, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.3600, 0.0000)), vec3(0.3000, 0.3900, 0.2700)); a = S(a, d, 88.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.3200, 0.1400)), vec3(0.2300, 0.2990, 0.1265)); a = S(a, d, 91.0, K * 0.0200);
  d = sdEll((q - vec3(-0.0800, 0.2200, 0.2508)), vec3(0.0308, 0.0154, 0.0110)); a = S(a, d, 89.0, K * 0.0000);
  d = sdEll((q - vec3(0.0600, 0.3000, 0.2618)), vec3(0.0308, 0.0154, 0.0110)); a = S(a, d, 89.0, K * 0.0000);
  d = sdEll((q - vec3(-0.0300, 0.4000, 0.2608)), vec3(0.0308, 0.0154, 0.0110)); a = S(a, d, 89.0, K * 0.0000);
  d = sdEll((q - vec3(0.1000, 0.1800, 0.2373)), vec3(0.0308, 0.0154, 0.0110)); a = S(a, d, 89.0, K * 0.0000);
  d = sdEll((q - vec3(0.0000, 0.1400, 0.2410)), vec3(0.0308, 0.0154, 0.0110)); a = S(a, d, 89.0, K * 0.0000);
  d = sdEll((q - vec3(-0.1100, 0.3400, 0.2508)), vec3(0.0308, 0.0154, 0.0110)); a = S(a, d, 89.0, K * 0.0000);
  d = sdEll((q - vec3(0.1200, 0.4000, 0.2425)), vec3(0.0308, 0.0154, 0.0110)); a = S(a, d, 89.0, K * 0.0000);
  d = sdCCone((q - vec3(0.0000, 0.6600, 0.0000)) * vec3(1.0, 1.0, 1.1111), 0.0800, 0.3300, 0.2000) - 0.006; a = S(a, d, 94.0, K * 0.0000);
  d = sdRBox((mat3(0.9553, 0.0000, -0.2955, 0.1417, 0.8776, 0.4580, 0.2593, -0.4794, 0.8384) * (q - vec3(-0.0500, 0.0800, -0.2800))), vec3(0.0350, 0.0100, 0.1200), 0.0050); a = S(a, d, 89.0, K * 0.0100);
  d = sdRBox((mat3(1.0000, 0.0000, 0.0000, 0.0000, 0.8776, 0.4794, 0.0000, -0.4794, 0.8776) * (q - vec3(0.0000, 0.0800, -0.2800))), vec3(0.0350, 0.0100, 0.1200), 0.0050); a = S(a, d, 89.0, K * 0.0100);
  d = sdRBox((mat3(0.9553, 0.0000, 0.2955, -0.1417, 0.8776, 0.4580, -0.2593, -0.4794, 0.8384) * (q - vec3(0.0500, 0.0800, -0.2800))), vec3(0.0350, 0.0100, 0.1200), 0.0050); a = S(a, d, 89.0, K * 0.0100);
  return a;
}
vec2 chouette_arm(vec3 q) {
  float bd = length(q - vec3(0.0438, -0.2178, -0.0200)); if (bd > 0.5498) return vec2(bd - 0.2998, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((mat3(0.9928, -0.1197, 0.0000, 0.1197, 0.9928, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(0.0438, -0.1962, -0.0200))), vec3(0.0532, 0.2660, 0.1400)); a = S(a, d, 88.0, K * 0.0200);
  d = sdEll((mat3(0.9928, -0.1120, -0.0422, 0.1197, 0.9292, 0.3497, 0.0000, -0.3523, 0.9359) * (q - vec3(0.0801, -0.4134, -0.0800))), vec3(0.0140, 0.0920, 0.0360)); a = S(a, d, 89.0, K * 0.0100);
  d = sdEll((mat3(0.9928, -0.1178, -0.0214, 0.1197, 0.9768, 0.1777, 0.0000, -0.1790, 0.9838) * (q - vec3(0.0779, -0.3955, -0.0380))), vec3(0.0140, 0.1040, 0.0360)); a = S(a, d, 89.0, K * 0.0100);
  d = sdEll((mat3(0.9928, -0.1197, 0.0000, 0.1197, 0.9928, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(0.0758, -0.3776, 0.0040))), vec3(0.0140, 0.1040, 0.0360)); a = S(a, d, 89.0, K * 0.0100);
  d = sdEll((mat3(0.9928, -0.1178, 0.0214, 0.1197, 0.9768, -0.1777, 0.0000, 0.1790, 0.9838) * (q - vec3(0.0736, -0.3598, 0.0460))), vec3(0.0140, 0.0920, 0.0360)); a = S(a, d, 89.0, K * 0.0100);
  d = sdEll((mat3(0.9928, -0.1120, 0.0422, 0.1197, 0.9292, -0.3497, 0.0000, 0.3523, 0.9359) * (q - vec3(0.0714, -0.3419, 0.0880))), vec3(0.0140, 0.0800, 0.0360)); a = S(a, d, 89.0, K * 0.0100);
  return a;
}
vec2 chouette_leg(vec3 q) {
  float bd = length(q - vec3(0.0000, -0.1205, 0.0242)); if (bd > 0.4277) return vec2(bd - 0.1777, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, -0.0800, 0.0000)), vec3(0.0800, 0.1040, 0.0800)); a = S(a, d, 91.0, K * 0.0300);
  d = sdRBox((mat3(0.9211, 0.0000, -0.3894, 0.0000, 1.0000, 0.0000, 0.3894, 0.0000, 0.9211) * (q - vec3(-0.0400, -0.2000, 0.0600))), vec3(0.0175, 0.0175, 0.0600), 0.0088); a = S(a, d, 95.0, K * 0.0100);
  d = sdRBox((q - vec3(0.0000, -0.2000, 0.0600)), vec3(0.0175, 0.0175, 0.0600), 0.0088); a = S(a, d, 95.0, K * 0.0100);
  d = sdRBox((mat3(0.9211, 0.0000, 0.3894, 0.0000, 1.0000, 0.0000, -0.3894, 0.0000, 0.9211) * (q - vec3(0.0400, -0.2000, 0.0600))), vec3(0.0175, 0.0175, 0.0600), 0.0088); a = S(a, d, 95.0, K * 0.0100);
  d = sdRC(q, vec3(-0.0650, -0.1959, 0.1094), vec3(-0.0650, -0.2241, 0.1506), 0.0150, 0.0018); a = S(a, d, 96.0, K * 0.0000);
  d = sdRC(q, vec3(0.0000, -0.1959, 0.1094), vec3(0.0000, -0.2241, 0.1506), 0.0150, 0.0018); a = S(a, d, 96.0, K * 0.0000);
  d = sdRC(q, vec3(0.0650, -0.1959, 0.1094), vec3(0.0650, -0.2241, 0.1506), 0.0150, 0.0018); a = S(a, d, 96.0, K * 0.0000);
  return a;
}
vec2 chouette_weapon(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.1708, 0.0000)); if (bd > 0.5214) return vec2(bd - 0.2714, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((mat3(0.9211, 0.3894, 0.0000, -0.3894, 0.9211, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(0.0857, 0.2026, 0.0000))), vec3(0.0350, 0.1800, 0.0120)); a = S(a, d, 97.0, K * 0.0000);
  d = sdRBox((mat3(0.9211, 0.3894, 0.0000, -0.3894, 0.9211, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(0.0779, 0.1842, 0.0060))), vec3(0.0060, 0.1500, 0.0080), 0.0030); a = S(a, d, 89.0, K * 0.0000);
  d = sdEll((q - vec3(0.0000, 0.2200, 0.0000)), vec3(0.0350, 0.1800, 0.0120)); a = S(a, d, 97.0, K * 0.0000);
  d = sdRBox((q - vec3(0.0000, 0.2000, 0.0060)), vec3(0.0060, 0.1500, 0.0080), 0.0030); a = S(a, d, 89.0, K * 0.0000);
  d = sdEll((mat3(0.9211, -0.3894, 0.0000, 0.3894, 0.9211, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(-0.0857, 0.2026, 0.0000))), vec3(0.0350, 0.1800, 0.0120)); a = S(a, d, 97.0, K * 0.0000);
  d = sdRBox((mat3(0.9211, -0.3894, 0.0000, 0.3894, 0.9211, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(-0.0779, 0.1842, 0.0060))), vec3(0.0060, 0.1500, 0.0080), 0.0030); a = S(a, d, 89.0, K * 0.0000);
  d = sdCCone((q - vec3(0.0000, 0.0000, 0.0000)), 0.0500, 0.0300, 0.0300) - 0.006; a = S(a, d, 94.0, K * 0.0000);
  return a;
}
vec2 chouette_arm0(vec3 l) { vec2 a = chouette_arm(vec3(-l.x, l.y, l.z)); vec2 w = chouette_weapon(mat3(0.0008, 0.0000, -1.0000, -0.9636, 0.2675, -0.0008, 0.2675, 0.9636, 0.0002) * (l - vec3(-0.0600, -0.4200, 0.1000)) / WS); a = S2(a, vec2(w.x * WS, w.y), 0.0); return a; }
vec2 chouette_trunk(vec3 l, float u) { vec2 b = chouette_torso(l); return b; }
vec2 chouette_alive(vec3 q, float u) {
  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)
  vec2 a = chouette_trunk(Q * F[30], u) + vec2(0.0, 1000.0);
  a = S2(a, chouette_head(Q * F[31]) + vec2(0.0, 2000.0), K * 0.03);
  a = S2(a, chouette_arm0(Q * F[32]) + vec2(0.0, 3000.0), K * 0.02);
  a = S2(a, chouette_arm(Q * F[33]) + vec2(0.0, 4000.0), K * 0.02);
  a = S2(a, chouette_leg(Q * F[34]) + vec2(0.0, 5000.0), K * 0.02);
  a = S2(a, chouette_leg(Q * F[35]) + vec2(0.0, 6000.0), K * 0.02);
  return a;
}

vec2 grenouille_head(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.0495, 0.0200)); if (bd > 0.5634) return vec2(bd - 0.3134, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.0600, 0.0200)), vec3(0.2990, 0.1380, 0.2300)); a = S(a, d, 100.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.0000, 0.0400)), vec3(0.2600, 0.0800, 0.1900)); a = S(a, d, 102.0, K * 0.0200);
  { vec3 L = (q - vec3(0.0000, 0.0350, 0.0000)); d = max(a.x - 0.0060, abs(L.y) - 0.0080); d = max(d, 0.2800 * abs(L.x) - L.z); } a = S(a, d, 104.0, 0.0);
  d = sdEll((qs - vec3(0.1400, 0.1700, 0.0600)), vec3(0.0850, 0.0850, 0.0850)); a = S(a, d, 100.0, K * 0.0400);
  d = sdEll((qs - vec3(0.1500, 0.1900, 0.1000)), vec3(0.0700, 0.0700, 0.0700)); a = S(a, d, 103.0, K * 0.0000);
  if (XE) { d = sdX((qs - vec3(0.1550, 0.1900, 0.1700)), 0.0400) + XG; a = S(a, d, 19.0, 0.0); } else { d = EYEUP(sdRBox((qs - vec3(0.1550, 0.1900, 0.1700)), vec3(0.0350, 0.0125, 0.0100), 0.0050), 0.0120); a = S(a, d, 109.0, K * 0.0000); }
#if DEAD
  if (SUR > 0.0) { vec2 p = (q.xy - vec2(0.0000, -0.0050)) / vec2(0.8, 1.0); float m2 = max(length(p) - 0.1000 * SUR, 0.0200 - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, SNARL); } // the « o »: dug in the skin, as the leer's mouth
#endif
#if GRIN
  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2(0.0000, 0.0350), 0.5000, 0.0200, SNARL);
  a = lid(q, a, vec3(-0.1500, 0.1900, 0.1000), vec3(0.0865, 0.0865, 0.0885), -0.1500, 0.5900, 100.0);
  a = brow(q, a, h0.x, vec2(-0.1430, 0.2478), 0.0980, 0.0175, 0.0210, -0.1200, -1.0000, 0.0200, 110.0);
  a = lid(q, a, vec3(0.1500, 0.1900, 0.1000), vec3(0.0865, 0.0865, 0.0885), 0.4000, 0.0000, 100.0); a = lidLo(q, a, vec3(0.1500, 0.1900, 0.1000), vec3(0.0865, 0.0865, 0.0885), -0.1000, 0.6, 100.0);
  a = brow(q, a, h0.x, vec2(0.1570, 0.2324), 0.0980, 0.0175, 0.0088, 0.4500, 1.0000, 0.0200, 110.0);
#endif
  return a;
}
vec2 grenouille_torso(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.2805, 0.0147)); if (bd > 0.6228) return vec2(bd - 0.3728, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.2200, 0.0000)), vec3(0.3105, 0.2700, 0.2565)); a = S(a, d, 100.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.1800, 0.1200)), vec3(0.2200, 0.2000, 0.1100)); a = S(a, d, 102.0, K * 0.0200);
  d = sdEll((q - vec3(-0.1200, 0.3000, -0.2240)), vec3(0.0450, 0.0450, 0.0180)); a = S(a, d, 101.0, K * 0.0000);
  d = sdEll((q - vec3(0.1000, 0.3600, -0.2032)), vec3(0.0450, 0.0450, 0.0180)); a = S(a, d, 101.0, K * 0.0000);
  d = sdEll((q - vec3(0.0300, 0.2000, -0.2546)), vec3(0.0450, 0.0450, 0.0180)); a = S(a, d, 101.0, K * 0.0000);
  d = sdEll((q - vec3(-0.0600, 0.4200, -0.1650)), vec3(0.0450, 0.0450, 0.0180)); a = S(a, d, 101.0, K * 0.0000);
  d = sdEll((q - vec3(0.1800, 0.2400, -0.2081)), vec3(0.0450, 0.0450, 0.0180)); a = S(a, d, 101.0, K * 0.0000);
  d = sdCCone((q - vec3(0.0000, 0.4500, 0.0000)), 0.0250, 0.2000, 0.1700) - 0.006; a = S(a, d, 105.0, K * 0.0000);
  d = max(sdRC(q, vec3(0.0000, 0.4400, 0.2200), vec3(0.0000, 0.3100, 0.2200), 0.1000, 0.0100), abs(q.z - 0.2200) - 0.0200) - 0.006; a = S(a, d, 105.0, K * 0.0000);
  return a;
}
vec2 grenouille_arm(vec3 q) {
  float bd = length(q - vec3(0.0330, -0.1355, 0.0520)); if (bd > 0.4675) return vec2(bd - 0.2175, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0500, -0.1200, 0.0600), 0.0500, 0.0425); a = S(a, d, 100.0, K * 0.0300);
  d = sdRC(q, vec3(0.0500, -0.1200, 0.0600), vec3(0.0400, -0.2400, 0.1000), 0.0425, 0.0350); a = S(a, d, 100.0, K * 0.0300);
  d = sdEll((q - vec3(0.0400, -0.2550, 0.1100)), vec3(0.0375, 0.0210, 0.0330)); a = S(a, d, 100.0, K * 0.0200);
  d = sdRC(q, vec3(0.0040, -0.2550, 0.1100), vec3(-0.0200, -0.3050, 0.1380), 0.0090, 0.0067); a = S(a, d, 100.0, K * 0.0100);
  d = sdRC(q, vec3(-0.0200, -0.3050, 0.1380), vec3(-0.0204, -0.3058, 0.1385), 0.0160, 0.0024); a = S(a, d, 101.0, K * 0.0000);
  d = sdRC(q, vec3(0.0280, -0.2550, 0.1100), vec3(0.0200, -0.3050, 0.1380), 0.0090, 0.0067); a = S(a, d, 100.0, K * 0.0100);
  d = sdRC(q, vec3(0.0200, -0.3050, 0.1380), vec3(0.0199, -0.3059, 0.1385), 0.0160, 0.0024); a = S(a, d, 101.0, K * 0.0000);
  d = sdRC(q, vec3(0.0520, -0.2550, 0.1100), vec3(0.0600, -0.3050, 0.1380), 0.0090, 0.0067); a = S(a, d, 100.0, K * 0.0100);
  d = sdRC(q, vec3(0.0600, -0.3050, 0.1380), vec3(0.0601, -0.3059, 0.1385), 0.0160, 0.0024); a = S(a, d, 101.0, K * 0.0000);
  d = sdRC(q, vec3(0.0760, -0.2550, 0.1100), vec3(0.1000, -0.3050, 0.1380), 0.0090, 0.0067); a = S(a, d, 100.0, K * 0.0100);
  d = sdRC(q, vec3(0.1000, -0.3050, 0.1380), vec3(0.1004, -0.3058, 0.1385), 0.0160, 0.0024); a = S(a, d, 101.0, K * 0.0000);
  d = sdEll((q - vec3(0.0500, -0.0600, 0.0450)), vec3(0.0160, 0.0160, 0.0064)); a = S(a, d, 101.0, K * 0.0000);
  d = sdEll((q - vec3(0.0150, -0.1500, 0.0800)), vec3(0.0160, 0.0160, 0.0064)); a = S(a, d, 101.0, K * 0.0000);
  return a;
}
vec2 grenouille_leg(vec3 q) {
  float bd = length(q - vec3(0.0340, -0.1790, 0.0365)); if (bd > 0.5360) return vec2(bd - 0.2860, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0300, -0.0800, 0.0200)), vec3(0.1430, 0.1170, 0.1820)); a = S(a, d, 100.0, K * 0.0300);
  d = sdRC(q, vec3(0.0500, -0.1200, 0.1200), vec3(0.0600, -0.2600, -0.0600), 0.0650, 0.0450); a = S(a, d, 100.0, K * 0.0300);
  d = sdRBox((q - vec3(0.0600, -0.3000, 0.0600)), vec3(0.0750, 0.0200, 0.1400), 0.0100); a = S(a, d, 100.0, K * 0.0200);
  d = sdEll((q - vec3(0.0100, -0.3000, 0.2100)), vec3(0.0250, 0.0250, 0.0250)); a = S(a, d, 101.0, K * 0.0000);
  d = sdEll((q - vec3(0.0600, -0.3000, 0.2100)), vec3(0.0250, 0.0250, 0.0250)); a = S(a, d, 101.0, K * 0.0000);
  d = sdEll((q - vec3(0.1100, -0.3000, 0.2100)), vec3(0.0250, 0.0250, 0.0250)); a = S(a, d, 101.0, K * 0.0000);
  return a;
}
vec2 grenouille_weapon(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.0143, 0.0000)); if (bd > 0.3877) return vec2(bd - 0.1377, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, -0.0400, 0.0000)), vec3(0.0800, 0.0800, 0.0800)); a = S(a, d, 106.0, K * 0.0000);
  d = sdEll((q - vec3(0.0000, 0.0600, 0.0000)), vec3(0.0500, 0.0500, 0.0500)); a = S(a, d, 106.0, K * 0.0300);
  d = sdCCone((q - vec3(0.0000, 0.1200, 0.0000)), 0.0200, 0.0250, 0.0200) - 0.006; a = S(a, d, 107.0, K * 0.0000);
  d = sdCCone((q - vec3(0.0000, -0.0400, 0.0000)), 0.0150, 0.0820, 0.0820) - 0.006; a = S(a, d, 108.0, K * 0.0000);
  return a;
}
vec2 grenouille_armg(vec3 q) {
  float bd = length(q - vec3(0.0212, -0.1125, 0.0425)); if (bd > 0.4261) return vec2(bd - 0.1761, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0500, -0.1200, 0.0600), 0.0500, 0.0425); a = S(a, d, 100.0, K * 0.0300);
  d = sdRC(q, vec3(0.0500, -0.1200, 0.0600), vec3(0.0400, -0.2400, 0.1000), 0.0425, 0.0350); a = S(a, d, 100.0, K * 0.0300);
  d = sdEll((q - vec3(0.0500, -0.0600, 0.0450)), vec3(0.0160, 0.0160, 0.0064)); a = S(a, d, 101.0, K * 0.0000);
  d = sdEll((q - vec3(0.0150, -0.1500, 0.0800)), vec3(0.0160, 0.0160, 0.0064)); a = S(a, d, 101.0, K * 0.0000);
  return a;
}
vec2 grenouille_fist(vec3 q) {
  float bd = length(q - vec3(-0.0400, -0.3063, 0.1268)); if (bd > 0.3776) return vec2(bd - 0.1276, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(-0.0400, -0.2548, 0.1099)), vec3(0.0440, 0.0440, 0.0440)); a = S(a, d, 100.0, K * 0.0200);
  d = sdRC(q, vec3(-0.0139, -0.2758, 0.1048), vec3(0.0201, -0.3039, 0.0985), 0.0200, 0.0187); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(0.0201, -0.3039, 0.0985), vec3(0.0394, -0.3350, 0.1026), 0.0187, 0.0173); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(0.0394, -0.3350, 0.1026), vec3(0.0472, -0.3624, 0.1116), 0.0173, 0.0160); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0390, -0.2828, 0.0909), vec3(-0.0378, -0.3200, 0.0663), 0.0200, 0.0187); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0378, -0.3200, 0.0663), vec3(-0.0370, -0.3563, 0.0601), 0.0187, 0.0173); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0370, -0.3563, 0.0601), vec3(-0.0368, -0.3858, 0.0649), 0.0173, 0.0160); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0651, -0.2765, 0.1033), vec3(-0.0979, -0.3057, 0.0951), 0.0200, 0.0187); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0979, -0.3057, 0.0951), vec3(-0.1164, -0.3373, 0.0980), 0.0187, 0.0173); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1164, -0.3373, 0.0980), vec3(-0.1240, -0.3649, 0.1066), 0.0173, 0.0160); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0661, -0.2633, 0.1297), vec3(-0.1001, -0.2752, 0.1560), 0.0200, 0.0187); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1001, -0.2752, 0.1560), vec3(-0.1194, -0.2971, 0.1785), 0.0187, 0.0173); a = S(a, d, 100.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1194, -0.2971, 0.1785), vec3(-0.1272, -0.3207, 0.1950), 0.0173, 0.0160); a = S(a, d, 100.0, K * 0.0120);
  return a;
}
vec2 grenouille_arm0(vec3 l) { vec2 a = grenouille_arm(vec3(-l.x, l.y, l.z)); if (FPV) { vec3 g = (l - vec3(-0.0400, -0.3550, 0.1600)) / WS; vec2 h = grenouille_fist(g + vec3(-0.0400, -0.3550, 0.1600)); a = S2(grenouille_armg(vec3(-l.x, l.y, l.z)), vec2(h.x * WS, h.y), K * 0.02); vec2 w = grenouille_weapon(mat3(1.0000, 0.0000, 0.0000, 0.0000, -0.5048, -0.8632, 0.0000, 0.8632, -0.5048) * g + vec3(0.0000, -0.0400, 0.0000)); a = S2(a, vec2(w.x * WS, w.y), 0.0); } return a; }
vec2 grenouille_trunk(vec3 l, float u) { vec2 b = grenouille_torso(l); b = S2(b, grenouille_weapon(mat3(1.0000, 0.0000, 0.0000, 0.0000, 1.0000, 0.0000, 0.0000, 0.0000, 1.0000) * (l - vec3(-0.3000, 0.1200, 0.0200))), 0.0); return b; }
vec2 grenouille_alive(vec3 q, float u) {
  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)
  vec2 a = grenouille_trunk(Q * F[36], u) + vec2(0.0, 1000.0);
  a = S2(a, grenouille_head(Q * F[37]) + vec2(0.0, 2000.0), K * 0.03);
  a = S2(a, grenouille_arm0(Q * F[38]) + vec2(0.0, 3000.0), K * 0.02);
  a = S2(a, grenouille_arm(Q * F[39]) + vec2(0.0, 4000.0), K * 0.02);
  a = S2(a, grenouille_leg(Q * F[40]) + vec2(0.0, 5000.0), K * 0.02);
  a = S2(a, grenouille_leg(Q * F[41]) + vec2(0.0, 6000.0), K * 0.02);
  return a;
}

vec2 lapin_ear(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.2400, 0.0000)); if (bd > 0.5020) return vec2(bd - 0.2520, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.2400, 0.0000)), vec3(0.0630, 0.2520, 0.0315)); a = S(a, d, 112.0, K * 0.0000);
  d = sdEll((q - vec3(0.0000, 0.2400, 0.0200)), vec3(0.0400, 0.1600, 0.0150)); a = S(a, d, 113.0, K * 0.0000);
  return a;
}
vec2 lapin_head(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.3797, -0.0200)); if (bd > 0.6841) return vec2(bd - 0.4341, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  float tw = max(0.0, sin(UT * 1.3) - 0.85) * 2.0;
  d = sdEll((q - vec3(0.0000, 0.1500, 0.0000)), vec3(0.1700, 0.1615, 0.1700)); a = S(a, d, 111.0, K * 0.0300);
  d = sdEll((qs - vec3(0.0500, 0.0800, 0.1300)), vec3(0.0650, 0.0650, 0.0650)); a = S(a, d, 118.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.1200, 0.1900)), vec3(0.0250, 0.0250, 0.0250)); a = S(a, d, 113.0, K * 0.0050);
  d = sdRBox((q - vec3(0.0000, 0.0300, 0.1700)), vec3(0.0250, 0.0250, 0.0075), 0.0037); a = S(a, d, 118.0, K * 0.0000);
  if (XE) { d = sdX((qs - vec3(0.0800, 0.1900, 0.1300)), 0.0572) + XG; a = S(a, d, 19.0, 0.0); } else { d = EYEUP(sdEll((qs - vec3(0.0800, 0.1900, 0.1300)), vec3(0.0360, 0.0520, 0.0320)), 0.0172); a = S(a, d, 119.0, K * 0.0000); }
  a = S2(a, lapin_ear(roll(rx(qs - vec3(0.0700, 0.2900, -0.0200), tw), 0.1500)), K * 0.0200);
#if DEAD
  if (SUR > 0.0) { vec2 p = (q.xy - vec2(0.0000, 0.0126)) / vec2(0.8, 1.0); float m2 = max(length(p) - 0.0936 * SUR, 0.0200 - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, SNARL); } // the « o »: dug in the skin, as the leer's mouth
#endif
#if GRIN
  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2(0.0000, 0.0500), 0.1300, 0.0200, SNARL);
  a = lid(q, a, vec3(-0.0800, 0.1900, 0.1300), vec3(0.0474, 0.0658, 0.0448), -0.1500, 0.5900, 111.0);
  a = brow(q, a, h0.x, vec2(-0.0764, 0.2680), 0.0504, 0.0130, 0.0156, -0.1200, -1.0000, 0.0200, 120.0);
  a = lid(q, a, vec3(0.0800, 0.1900, 0.1300), vec3(0.0474, 0.0658, 0.0448), 0.4000, 0.0000, 111.0); a = lidLo(q, a, vec3(0.0800, 0.1900, 0.1300), vec3(0.0474, 0.0658, 0.0448), -0.1000, 0.6, 111.0);
  a = brow(q, a, h0.x, vec2(0.0836, 0.2472), 0.0504, 0.0130, 0.0065, 0.4500, 1.0000, 0.0200, 120.0);
#endif
  return a;
}
vec2 lapin_torso(vec3 q) {
  float bd = length(q - vec3(-0.0092, 0.3113, -0.0682)); if (bd > 0.6722) return vec2(bd - 0.4222, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.2200, 0.0000)), vec3(0.2000, 0.2400, 0.1760)); a = S(a, d, 114.0, K * 0.0300);
  d = sdEll((q - vec3(0.0000, 0.2400, 0.1000)), vec3(0.1040, 0.1820, 0.0780)); a = S(a, d, 111.0, K * 0.0200);
  d = sdEll((q - vec3(0.0900, 0.1400, 0.1458)), vec3(0.0180, 0.0180, 0.0180)); a = S(a, d, 115.0, K * 0.0000);
  d = sdEll((q - vec3(0.0900, 0.2400, 0.1565)), vec3(0.0180, 0.0180, 0.0180)); a = S(a, d, 115.0, K * 0.0000);
  d = sdEll((q - vec3(0.0900, 0.3400, 0.1302)), vec3(0.0180, 0.0180, 0.0180)); a = S(a, d, 115.0, K * 0.0000);
  d = sdCCone((mat3(0.9211, -0.3894, 0.0000, 0.3894, 0.9211, 0.0000, 0.0000, 0.0000, 1.0000) * (q - vec3(-0.0400, 0.3000, -0.2000))), 0.2100, 0.0500, 0.0600) - 0.006; a = S(a, d, 116.0, K * 0.0000);
  d = sdRC(q, vec3(-0.1518, 0.4934, -0.2300), vec3(-0.2141, 0.6408, -0.2300), 0.0150, 0.0018); a = S(a, d, 117.0, K * 0.0000);
  d = sdRC(q, vec3(-0.1218, 0.4934, -0.2000), vec3(-0.1841, 0.6408, -0.2000), 0.0150, 0.0018); a = S(a, d, 117.0, K * 0.0000);
  d = sdRC(q, vec3(-0.0918, 0.4934, -0.1700), vec3(-0.1541, 0.6408, -0.1700), 0.0150, 0.0018); a = S(a, d, 117.0, K * 0.0000);
  return a;
}
vec2 lapin_arm(vec3 q) {
  float bd = length(q - vec3(0.0201, -0.1601, 0.0351)); if (bd > 0.4756) return vec2(bd - 0.2256, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0300, -0.1500, 0.0200), 0.0550, 0.0475); a = S(a, d, 111.0, K * 0.0300);
  d = sdRC(q, vec3(0.0300, -0.1500, 0.0200), vec3(0.0400, -0.2900, 0.0600), 0.0475, 0.0400); a = S(a, d, 111.0, K * 0.0300);
  d = sdEll((q - vec3(0.0400, -0.3200, 0.0700)), vec3(0.0480, 0.0408, 0.0552)); a = S(a, d, 118.0, K * 0.0200);
  d = sdEll((q - vec3(0.0180, -0.3500, 0.1050)), vec3(0.0190, 0.0190, 0.0190)); a = S(a, d, 118.0, K * 0.0100);
  d = sdEll((q - vec3(0.0400, -0.3500, 0.1050)), vec3(0.0190, 0.0190, 0.0190)); a = S(a, d, 118.0, K * 0.0100);
  d = sdEll((q - vec3(0.0620, -0.3500, 0.1050)), vec3(0.0190, 0.0190, 0.0190)); a = S(a, d, 118.0, K * 0.0100);
  return a;
}
vec2 lapin_leg(vec3 q) {
  float bd = length(q - vec3(0.0000, -0.2842, 0.0517)); if (bd > 0.5841) return vec2(bd - 0.3341, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, -0.1200, 0.0000)), vec3(0.1200, 0.1620, 0.1500)); a = S(a, d, 111.0, K * 0.0300);
  d = sdRC(q, vec3(0.0000, -0.2600, -0.0200), vec3(0.0000, -0.4200, -0.0400), 0.0500, 0.0400); a = S(a, d, 111.0, K * 0.0300);
  d = sdRBox((q - vec3(0.0000, -0.4250, 0.0800)), vec3(0.0650, 0.0350, 0.1700), 0.0175); a = S(a, d, 111.0, K * 0.0200);
  return a;
}
vec2 lapin_weapon(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.1421, 0.0000)); if (bd > 0.4217) return vec2(bd - 0.1717, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0887, 0.2866, 0.0000), 0.0180, 0.0022); a = S(a, d, 117.0, K * 0.0000);
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.3000, 0.0000), 0.0180, 0.0022); a = S(a, d, 117.0, K * 0.0000);
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(-0.0887, 0.2866, 0.0000), 0.0180, 0.0022); a = S(a, d, 117.0, K * 0.0000);
  return a;
}
vec2 lapin_tail(vec3 q) {
  float bd = length(q - vec3(0.0000, 0.0000, 0.0000)); if (bd > 0.3300) return vec2(bd - 0.0800, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdEll((q - vec3(0.0000, 0.0000, 0.0000)), vec3(0.0800, 0.0800, 0.0800)); a = S(a, d, 118.0, K * 0.0300);
  return a;
}
vec2 lapin_armg(vec3 q) {
  float bd = length(q - vec3(0.0125, -0.1375, 0.0225)); if (bd > 0.4494) return vec2(bd - 0.1994, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(0.0000, 0.0000, 0.0000), vec3(0.0300, -0.1500, 0.0200), 0.0550, 0.0475); a = S(a, d, 111.0, K * 0.0300);
  d = sdRC(q, vec3(0.0300, -0.1500, 0.0200), vec3(0.0400, -0.2900, 0.0600), 0.0475, 0.0400); a = S(a, d, 111.0, K * 0.0300);
  return a;
}
vec2 lapin_fist(vec3 q) {
  float bd = length(q - vec3(-0.0491, -0.3219, 0.1153)); if (bd > 0.3470) return vec2(bd - 0.0970, 0.0);
  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;
  d = sdRC(q, vec3(-0.0414, -0.2764, 0.0856), vec3(-0.0539, -0.2705, 0.1342), 0.0220, 0.0340); a = S(a, d, 118.0, K * 0.0200);
  d = sdRC(q, vec3(-0.0226, -0.2938, 0.0796), vec3(0.0071, -0.3267, 0.0862), 0.0200, 0.0190); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(0.0071, -0.3267, 0.0862), vec3(-0.0014, -0.3706, 0.0828), 0.0190, 0.0180); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0014, -0.3706, 0.0828), vec3(-0.0362, -0.3888, 0.0734), 0.0180, 0.0170); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0290, -0.2946, 0.1048), vec3(0.0007, -0.3275, 0.1114), 0.0200, 0.0190); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(0.0007, -0.3275, 0.1114), vec3(-0.0078, -0.3713, 0.1080), 0.0190, 0.0180); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0078, -0.3713, 0.1080), vec3(-0.0426, -0.3895, 0.0985), 0.0180, 0.0170); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0354, -0.2953, 0.1300), vec3(-0.0057, -0.3282, 0.1366), 0.0200, 0.0190); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0057, -0.3282, 0.1366), vec3(-0.0142, -0.3721, 0.1331), 0.0190, 0.0180); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0142, -0.3721, 0.1331), vec3(-0.0491, -0.3902, 0.1237), 0.0180, 0.0170); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0579, -0.2808, 0.1502), vec3(-0.0968, -0.3100, 0.1394), 0.0240, 0.0223); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(-0.0968, -0.3100, 0.1394), vec3(-0.1036, -0.3531, 0.1364), 0.0223, 0.0207); a = S(a, d, 118.0, K * 0.0120);
  d = sdRC(q, vec3(-0.1036, -0.3531, 0.1364), vec3(-0.0817, -0.3840, 0.1411), 0.0207, 0.0190); a = S(a, d, 118.0, K * 0.0120);
  return a;
}
vec2 lapin_arm0(vec3 l) { vec2 a = S2(lapin_armg(vec3(-l.x, l.y, l.z)), lapin_fist(l), K * 0.02); vec2 w = lapin_weapon(mat3(0.9689, -0.2474, 0.0000, -0.0072, -0.0283, -0.9996, 0.2473, 0.9685, -0.0292) * (l - vec3(-0.0400, -0.3400, 0.0800)) / WS); a = S2(a, vec2(w.x * WS, w.y), 0.0); return a; }
vec2 lapin_trunk(vec3 l, float u) { vec2 b = lapin_torso(l); b = S2(b, lapin_tail(yaw(l - vec3(0.0000, 0.0600, -0.1900), sin(u * 1.6) * 0.3)), K * 0.02); return b; }
vec2 lapin_alive(vec3 q, float u) {
  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)
  vec2 a = lapin_trunk(Q * F[42], u) + vec2(0.0, 1000.0);
  a = S2(a, lapin_head(Q * F[43]) + vec2(0.0, 2000.0), K * 0.03);
  a = S2(a, lapin_arm0(Q * F[44]) + vec2(0.0, 3000.0), K * 0.02);
  a = S2(a, lapin_arm(Q * F[45]) + vec2(0.0, 4000.0), K * 0.02);
  a = S2(a, lapin_leg(Q * F[46]) + vec2(0.0, 5000.0), K * 0.02);
  a = S2(a, lapin_leg(Q * F[47]) + vec2(0.0, 6000.0), K * 0.02);
  return a;
}


// ---- one body code for all eight, reading each hero's numbers from these tables: the shader stays small enough to run fast
const vec4 GD[8] = vec4[](vec4(1.8225, 0.3570, 0.3850, 0.8000), vec4(1.2300, 0.3398, 0.2580, 0.5896), vec4(1.6332, 0.1700, 0.1780, 0.8423), vec4(1.3017, 0.2054, 0.2797, 0.7336), vec4(1.9975, 0.2210, 0.2235, 1.1200), vec4(1.3997, 0.3945, 0.3300, 0.6971), vec4(1.1190, 0.2726, 0.3200, 0.6005), vec4(1.6993, 0.2600, 0.1780, 0.7713));
const vec2 GD2[8] = vec2[](vec2(0.6100, 0.1540), vec2(0.5158, 0.1447), vec2(0.2950, 0.0733), vec2(0.3410, 0.1137), vec2(0.4103, 0.1083), vec2(0.6098, 0.1300), vec2(0.3960, 0.1035), vec2(0.2852, 0.0800));
const vec4 RIG[8] = vec4[](vec4(0.4000, 0.0720, 0.1500, 0.0000), vec4(0.1200, 0.0440, 0.1500, 1.7000), vec4(0.5600, 0.0200, 0.1500, 3.4000), vec4(0.5000, 0.1638, 0.9000, 5.1000), vec4(0.8200, 0.0350, 0.1500, 6.8000), vec4(0.2200, 0.0554, 0.1500, 8.5000), vec4(0.3200, 0.1005, 0.0000, 10.2000), vec4(0.4600, 0.0300, 0.1500, 11.9000));
const vec4 BND[8] = vec4[](vec4(-0.2397, 0.7897, 0.6912, 2.0353), vec4(-0.0707, 0.4750, 0.5376, 1.2835), vec4(0.0244, 0.5911, 0.4563, 1.4268), vec4(0.0000, 0.3719, 0.1342, 1.6766), vec4(-0.0459, 0.7113, 0.6105, 1.7511), vec4(-0.1062, 0.5430, 0.6469, 1.5363), vec4(-0.0000, 0.4134, 0.5550, 1.1864), vec4(-0.1138, 0.6307, 0.3828, 1.4377));
const vec4 BS[8] = vec4[](vec4(-0.2397, 0.8160, 0.0200, 1.4581), vec4(-0.0707, 0.5869, 0.0000, 0.8027), vec4(-0.0083, 0.5911, -0.0339, 1.1151), vec4(0.0000, 0.3719, -0.1200, 1.5399), vec4(-0.0238, 0.9475, 0.0000, 1.2332), vec4(-0.1062, 0.7177, 0.0000, 0.9436), vec4(0.0000, 0.4952, -0.0348, 0.7160), vec4(0.0000, 0.7050, 0.0200, 1.0252));
const vec4 BL[8] = vec4[](vec4(-0.2397, 0.7506, 1.3625, 1.8228), vec4(-0.0707, 0.2100, 0.9864, 0.9811), vec4(0.0244, 0.2018, 0.7659, 1.0681), vec4(-0.0095, 0.1639, 0.9110, 1.0191), vec4(-0.0459, 0.1950, 1.1267, 1.2504), vec4(-0.1062, 0.2860, 1.1401, 1.1623), vec4(-0.0000, 0.1729, 0.9693, 0.8934), vec4(-0.1138, 0.3396, 0.6898, 1.1599));
const vec2 SC[8] = vec2[](vec2(1.3000, 5.1090), vec2(0.7000, 4.0667), vec2(0.8600, 4.2753), vec2(1.0000, 3.6381), vec2(1.2500, 4.9463), vec2(0.9200, 4.4607), vec2(0.8000, 3.8071), vec2(0.9200, 4.3310));
const vec3 WRv[8] = vec3[](vec3(0.2000, 0.1100, 0.1500), vec3(0.1400, 0.0500, 0.0450), vec3(0.0900, 0.0600, 0.0900), vec3(0.0900, 0.0550, 0.1100), vec3(0.1000, 0.0750, 0.1200), vec3(0.1500, 0.0600, 0.0700), vec3(0.1500, 0.0450, 0.1100), vec3(0.0900, 0.0500, 0.1000));
const vec3 OFS[48] = vec3[](vec3(0.0000, 0.0000, 0.0000), vec3(-0.1882, 0.2760, 0.8825), vec3(-0.6289, 0.9019, 1.3625), vec3(0.6289, 0.1200, 1.3625), vec3(-0.2170, 0.1920, 1.2745), vec3(0.2170, 0.1920, 1.2745), vec3(0.0000, 0.0000, 0.0000), vec3(-0.1200, 0.1900, 0.6840), vec3(-0.4911, 0.2100, 1.0752), vec3(0.4911, 0.2100, 1.0752), vec3(-0.1459, 0.0707, 1.0927), vec3(0.1459, 0.0707, 1.0927), vec3(0.0000, 0.0000, 0.0000), vec3(-0.2921, 0.2384, 0.5315), vec3(-0.3495, 0.1006, 1.0305), vec3(0.5704, 0.0650, 1.0305), vec3(-0.0446, 0.1500, 1.0155), vec3(0.3054, 0.1500, 1.0155), vec3(0.0000, 0.0000, 0.0000), vec3(-0.0699, 0.1591, 0.5390), vec3(-0.4626, 0.0600, 1.1250), vec3(0.4959, 0.0600, 1.1250), vec3(-0.1711, 0.1690, 1.1540), vec3(0.2169, 0.1690, 1.1540), vec3(0.0000, 0.0000, 0.0000), vec3(-0.2366, 0.2120, 0.8110), vec3(-0.5152, 0.1110, 1.2460), vec3(0.6359, 0.0800, 1.2460), vec3(-0.1291, 0.1950, 1.2210), vec3(0.3109, 0.1950, 1.2210), vec3(0.0000, 0.0000, 0.0000), vec3(-0.1923, 0.2750, 0.7740), vec3(-0.5070, 0.2860, 1.2938), vec3(0.5070, 0.2860, 1.2938), vec3(-0.1299, 0.1040, 1.2480), vec3(0.1299, 0.1040, 1.2480), vec3(0.0000, 0.0000, 0.0000), vec3(-0.0495, 0.2990, 0.6790), vec3(-0.4971, 0.0500, 1.0980), vec3(0.4971, 0.0500, 1.0980), vec3(-0.1770, 0.1620, 1.1500), vec3(0.1770, 0.1620, 1.1500), vec3(0.0000, 0.0000, 0.0000), vec3(-0.3797, 0.3579, 0.6140), vec3(-0.4488, 0.0550, 0.9510), vec3(0.5526, 0.0550, 0.9510), vec3(-0.1585, 0.1620, 0.9380), vec3(0.2622, 0.1620, 0.9380));
const vec3 STC[48] = vec3[](vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.8000, 0.0600), vec3(-0.4000, 0.5800, 0.0200), vec3(0.4000, 0.5800, 0.0200), vec3(-0.1800, 0.0000, 0.0000), vec3(0.1800, 0.0000, 0.0000), vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.8000, 0.0000), vec3(-0.2700, 0.6200, 0.0000), vec3(0.2700, 0.6200, 0.0000), vec3(-0.1000, 0.0000, 0.0200), vec3(0.1000, 0.0000, 0.0200), vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.4400, 0.0000), vec3(-0.1900, 0.3300, 0.0000), vec3(0.1900, 0.3300, 0.0000), vec3(-0.1000, 0.0000, 0.0000), vec3(0.1000, 0.0000, 0.0000), vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.5600, 0.2000), vec3(-0.2200, 0.4200, 0.1400), vec3(0.2200, 0.4200, 0.1400), vec3(-0.1500, 0.0000, -0.0200), vec3(0.1500, 0.0000, -0.0200), vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.6000, 0.0500), vec3(-0.2900, 0.5200, 0.0000), vec3(0.2900, 0.5200, 0.0000), vec3(-0.1300, 0.0000, 0.0000), vec3(0.1300, 0.0000, 0.0000), vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.7000, 0.0000), vec3(-0.3000, 0.5800, 0.0000), vec3(0.3000, 0.5800, 0.0000), vec3(-0.1000, 0.0000, 0.0200), vec3(0.1000, 0.0000, 0.0200), vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.4400, 0.0600), vec3(-0.2800, 0.3400, 0.0600), vec3(0.2800, 0.3400, 0.0600), vec3(-0.1700, 0.0000, -0.0400), vec3(0.1700, 0.0000, -0.0400), vec3(0.0000, 0.0000, 0.0000), vec3(0.0000, 0.4600, 0.0200), vec3(-0.1900, 0.3600, 0.0000), vec3(0.1900, 0.3600, 0.0000), vec3(-0.1100, 0.0000, -0.0300), vec3(0.1100, 0.0000, -0.0300));
const float AR[48] = float[](0.8620, 0.6426, 1.2288, 0.7494, 0.5799, 0.5799, 0.9732, 0.3578, 0.5514, 0.4100, 0.2376, 0.2376, 0.7804, 0.6926, 0.5841, 0.4431, 0.6575, 0.6575, 1.4983, 0.4973, 0.5074, 0.4550, 0.6062, 0.6062, 0.6250, 0.6700, 0.7589, 0.4907, 0.8714, 0.8714, 0.9996, 0.5406, 0.7330, 0.5206, 0.2795, 0.2795, 0.6516, 0.3822, 0.3654, 0.3654, 0.4718, 0.4718, 0.7155, 0.8102, 0.5238, 0.3896, 0.6178, 0.6178);
const vec4 CUT[16] = vec4[](vec4(0.0220, -0.4308, 0.0976, 0.1100), vec4(0.0174, -0.2088, 0.0406, 0.1500), vec4(0.0215, -0.1181, 0.0000, 0.0500), vec4(0.0000, -0.0580, 0.0348, 0.0450), vec4(0.0066, -0.2430, 0.0690, 0.0600), vec4(0.0000, -0.3045, 0.0290, 0.0900), vec4(0.0043, -0.2426, 0.1110, 0.0550), vec4(0.0000, -0.2726, 0.0580, 0.1100), vec4(0.0168, -0.2580, 0.0450, 0.0750), vec4(0.0000, -0.4495, 0.0116, 0.1200), vec4(0.0480, -0.2480, -0.0480, 0.0600), vec4(-0.0232, -0.1160, 0.0348, 0.0700), vec4(-0.0120, -0.1830, 0.0828, 0.0450), vec4(0.0348, -0.1740, 0.0348, 0.1100), vec4(0.0240, -0.1920, 0.0420, 0.0500), vec4(0.0000, -0.2465, 0.0464, 0.1000));
const vec3 CUTD[16] = vec3[](vec3(0.0147, -0.2872, 0.0651), vec3(0.0126, -0.1512, 0.0294), vec3(0.0143, -0.0787, 0.0000), vec3(0.0000, -0.0420, 0.0252), vec3(0.0044, -0.1620, 0.0460), vec3(0.0000, -0.2205, 0.0210), vec3(0.0029, -0.1617, 0.0740), vec3(0.0000, -0.1974, 0.0420), vec3(0.0112, -0.1720, 0.0300), vec3(0.0000, -0.3255, 0.0084), vec3(0.0320, -0.1654, -0.0320), vec3(-0.0168, -0.0840, 0.0252), vec3(-0.0080, -0.1220, 0.0552), vec3(0.0252, -0.1260, 0.0252), vec3(0.0160, -0.1280, 0.0280), vec3(0.0000, -0.1785, 0.0336));
const vec4 EYE[8] = vec4[](vec4(0.1200, 1.4200, 0.2600, 0.0400), vec4(0.0800, 1.0700, 0.1800, 0.0300), vec4(0.0850, 1.2000, 0.1500, 0.0585), vec4(0.1000, 1.2050, 0.3000, 0.0350), vec4(0.0850, 1.6200, 0.2000, 0.0340), vec4(0.0850, 1.1200, 0.2550, 0.0400), vec4(0.1500, 0.9500, 0.1600, 0.0700), vec4(0.0800, 1.1100, 0.1500, 0.0520));
vec2 alive(int si, vec3 q, float u) {
#if SP < 0 || SP == 0
  if (si == 0) return morse_alive(q, u);
#endif
#if SP < 0 || SP == 1
  if (si == 1) return manchot_alive(q, u);
#endif
#if SP < 0 || SP == 2
  if (si == 2) return fennec_alive(q, u);
#endif
#if SP < 0 || SP == 3
  if (si == 3) return varan_alive(q, u);
#endif
#if SP < 0 || SP == 4
  if (si == 4) return bouquetin_alive(q, u);
#endif
#if SP < 0 || SP == 5
  if (si == 5) return chouette_alive(q, u);
#endif
#if SP < 0 || SP == 6
  if (si == 6) return grenouille_alive(q, u);
#endif
#if SP < 0 || SP == 7
  if (si == 7) return lapin_alive(q, u);
#endif
  return vec2(1e3, 0.0);
}
// if, not ?: : a GPU may work out both sides of a ?:, here five pieces for one
vec2 pieceOf(int si, int pc, vec3 l, float u) {
#if SP < 0 || SP == 0
  if (si == 0) { if (pc == 0) return morse_trunk(l, u); if (pc == 1) return morse_head(l); if (pc == 2) return morse_arm0(l); if (pc == 3) return morse_arm(l); return morse_leg(l); }
#endif
#if SP < 0 || SP == 1
  if (si == 1) { if (pc == 0) return manchot_trunk(l, u); if (pc == 1) return manchot_head(l); if (pc == 2) return manchot_arm0(l); if (pc == 3) return manchot_arm(l); return manchot_leg(l); }
#endif
#if SP < 0 || SP == 2
  if (si == 2) { if (pc == 0) return fennec_trunk(l, u); if (pc == 1) return fennec_head(l); if (pc == 2) return fennec_arm0(l); if (pc == 3) return fennec_arm(l); return fennec_leg(l); }
#endif
#if SP < 0 || SP == 3
  if (si == 3) { if (pc == 0) return varan_trunk(l, u); if (pc == 1) return varan_head(l); if (pc == 2) return varan_arm0(l); if (pc == 3) return varan_arm(l); return varan_leg(l); }
#endif
#if SP < 0 || SP == 4
  if (si == 4) { if (pc == 0) return bouquetin_trunk(l, u); if (pc == 1) return bouquetin_head(l); if (pc == 2) return bouquetin_arm0(l); if (pc == 3) return bouquetin_arm(l); return bouquetin_leg(l); }
#endif
#if SP < 0 || SP == 5
  if (si == 5) { if (pc == 0) return chouette_trunk(l, u); if (pc == 1) return chouette_head(l); if (pc == 2) return chouette_arm0(l); if (pc == 3) return chouette_arm(l); return chouette_leg(l); }
#endif
#if SP < 0 || SP == 6
  if (si == 6) { if (pc == 0) return grenouille_trunk(l, u); if (pc == 1) return grenouille_head(l); if (pc == 2) return grenouille_arm0(l); if (pc == 3) return grenouille_arm(l); return grenouille_leg(l); }
#endif
#if SP < 0 || SP == 7
  if (si == 7) { if (pc == 0) return lapin_trunk(l, u); if (pc == 1) return lapin_head(l); if (pc == 2) return lapin_arm0(l); if (pc == 3) return lapin_arm(l); return lapin_leg(l); }
#endif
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
#ifndef saturate
#define saturate( a ) clamp( a, 0.0, 1.0 )
#endif
uniform float toneMappingExposure;
vec3 LinearToneMapping( vec3 color ) {
	return saturate( toneMappingExposure * color );
}
vec3 ReinhardToneMapping( vec3 color ) {
	color *= toneMappingExposure;
	return saturate( color / ( vec3( 1.0 ) + color ) );
}
vec3 CineonToneMapping( vec3 color ) {
	color *= toneMappingExposure;
	color = max( vec3( 0.0 ), color - 0.004 );
	return pow( ( color * ( 6.2 * color + 0.5 ) ) / ( color * ( 6.2 * color + 1.7 ) + 0.06 ), vec3( 2.2 ) );
}
vec3 RRTAndODTFit( vec3 v ) {
	vec3 a = v * ( v + 0.0245786 ) - 0.000090537;
	vec3 b = v * ( 0.983729 * v + 0.4329510 ) + 0.238081;
	return a / b;
}
vec3 ACESFilmicToneMapping( vec3 color ) {
	const mat3 ACESInputMat = mat3(
		vec3( 0.59719, 0.07600, 0.02840 ),		vec3( 0.35458, 0.90834, 0.13383 ),
		vec3( 0.04823, 0.01566, 0.83777 )
	);
	const mat3 ACESOutputMat = mat3(
		vec3(  1.60475, -0.10208, -0.00327 ),		vec3( -0.53108,  1.10813, -0.07276 ),
		vec3( -0.07367, -0.00605,  1.07602 )
	);
	color *= toneMappingExposure / 0.6;
	color = ACESInputMat * color;
	color = RRTAndODTFit( color );
	color = ACESOutputMat * color;
	return saturate( color );
}
const mat3 LINEAR_REC2020_TO_LINEAR_SRGB = mat3(
	vec3( 1.6605, - 0.1246, - 0.0182 ),
	vec3( - 0.5876, 1.1329, - 0.1006 ),
	vec3( - 0.0728, - 0.0083, 1.1187 )
);
const mat3 LINEAR_SRGB_TO_LINEAR_REC2020 = mat3(
	vec3( 0.6274, 0.0691, 0.0164 ),
	vec3( 0.3293, 0.9195, 0.0880 ),
	vec3( 0.0433, 0.0113, 0.8956 )
);
vec3 agxDefaultContrastApprox( vec3 x ) {
	vec3 x2 = x * x;
	vec3 x4 = x2 * x2;
	return + 15.5 * x4 * x2
		- 40.14 * x4 * x
		+ 31.96 * x4
		- 6.868 * x2 * x
		+ 0.4298 * x2
		+ 0.1191 * x
		- 0.00232;
}
vec3 AgXToneMapping( vec3 color ) {
	const mat3 AgXInsetMatrix = mat3(
		vec3( 0.856627153315983, 0.137318972929847, 0.11189821299995 ),
		vec3( 0.0951212405381588, 0.761241990602591, 0.0767994186031903 ),
		vec3( 0.0482516061458583, 0.101439036467562, 0.811302368396859 )
	);
	const mat3 AgXOutsetMatrix = mat3(
		vec3( 1.1271005818144368, - 0.1413297634984383, - 0.14132976349843826 ),
		vec3( - 0.11060664309660323, 1.157823702216272, - 0.11060664309660294 ),
		vec3( - 0.016493938717834573, - 0.016493938717834257, 1.2519364065950405 )
	);
	const float AgxMinEv = - 12.47393;	const float AgxMaxEv = 4.026069;
	color *= toneMappingExposure;
	color = LINEAR_SRGB_TO_LINEAR_REC2020 * color;
	color = AgXInsetMatrix * color;
	color = max( color, 1e-10 );	color = log2( color );
	color = ( color - AgxMinEv ) / ( AgxMaxEv - AgxMinEv );
	color = clamp( color, 0.0, 1.0 );
	color = agxDefaultContrastApprox( color );
	color = AgXOutsetMatrix * color;
	color = pow( max( vec3( 0.0 ), color ), vec3( 2.2 ) );
	color = LINEAR_REC2020_TO_LINEAR_SRGB * color;
	color = clamp( color, 0.0, 1.0 );
	return color;
}
vec3 NeutralToneMapping( vec3 color ) {
	const float StartCompression = 0.8 - 0.04;
	const float Desaturation = 0.15;
	color *= toneMappingExposure;
	float x = min( color.r, min( color.g, color.b ) );
	float offset = x < 0.08 ? x - 6.25 * x * x : 0.04;
	color -= offset;
	float peak = max( color.r, max( color.g, color.b ) );
	if ( peak < StartCompression ) return color;
	float d = 1. - StartCompression;
	float newPeak = 1. - d * d / ( peak + d - StartCompression );
	color *= newPeak / peak;
	float g = 1. - 1. / ( Desaturation * ( peak - newPeak ) + 1. );
	return mix( color, vec3( newPeak ), g );
}
vec3 CustomToneMapping( vec3 color ) { return color; }
vec4 LinearTransferOETF( in vec4 value ) {
	return value;
}
vec4 sRGBTransferEOTF( in vec4 value ) {
	return vec4( mix( pow( value.rgb * 0.9478672986 + vec3( 0.0521327014 ), vec3( 2.4 ) ), value.rgb * 0.0773993808, vec3( lessThanEqual( value.rgb, vec3( 0.04045 ) ) ) ), value.a );
}
vec4 sRGBTransferOETF( in vec4 value ) {
	return vec4( mix( pow( value.rgb, vec3( 0.41666 ) ) * 1.055 - vec3( 0.055 ), value.rgb * 12.92, vec3( lessThanEqual( value.rgb, vec3( 0.0031308 ) ) ) ), value.a );
}
vec3 tone(vec3 c) { return sRGBTransferOETF(vec4(AgXToneMapping(c), 1.0)).rgb; }
