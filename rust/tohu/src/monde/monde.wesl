// The world's material: Bevy's standard lighting, plus what three.js does its own way in the JS game, so the world looks the same:
// - the hemisphere light, per normal (Bevy's ambient is one colour; it is set to 0);
// - the fog, a smoothstep on the view depth blended after the tone curve, in sRGB (three.js's order);
// - each instance's colour, carried by its MeshTag (sRGB bytes, bit 24 = has one), so instances of a mesh share one material;
// - the grounds (SOL): kit.js GROUND_GLSL ported line for line: a kinds texture gives each spot its kind (a = its index in kit.SOILS) and its colour (rgb, 0–255),
//   and each kind draws its own pattern over it: paving laid by hand, earth, sand, snow, grass, cracked dirt. In 0–255 as in the JS, turned linear at the end.
import bevy_pbr::render::{
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_types::{PbrInput, STANDARD_MATERIAL_FLAGS_UNLIT_BIT},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_functions::get_tag,
    mesh_view_bindings::{view, globals, lights},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    shadows::fetch_directional_shadow,
    view_transformations::position_world_to_view,
};

struct Monde { fog: vec4<f32>, fog_range: vec4<f32>, box_: vec4<f32>, ao_box: vec4<f32>, ao_tint: vec4<f32>, ao_cold: vec4<f32>, rosettes: array<vec4<f32>, 3>, n_rosettes: u32, vif: u32 } // fog.w = 1 when fogged, fog_range.x its near end, fog_range.z = 1 under the clouds' shadows
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sol: Monde;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var kinds: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var kinds_s: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var ombre: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var ombre_s: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var ao_t: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var ao_s: sampler;
struct Meteo { sky: vec4<f32>, ground: vec4<f32>, fog: vec4<f32>, nuage: vec4<f32>, gris: vec4<f32>, gk: vec4<f32> } // the weather, shared by all (meteo.rs): sky.w = the hemisphere's strength / π, fog.w = its far end; nuage = the sun's x/y and z/y, the shadows' strength, the wind's start (w0)
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var<storage, read> meteo: Meteo;
fn griser(c: vec3<f32>, g: f32) -> vec3<f32> { return mix(c, vec3(dot(c, vec3(0.2126, 0.7152, 0.0722))), g); } // vignette.js grisV, on the sRGB colour
// a 2 m cell's grey, by its region (carte.js zoneOf, as meteo.rs zone; clamped at the edge as the JS texture); between four cells, blended as its linear filter
fn gris_case(i: i32, j: i32) -> f32 {
    let u = ((f32(clamp(i, 0, 164)) + 0.5) * 2. - 165.) / 1.1; let v = ((f32(clamp(j, 0, 164)) + 0.5) * 2. - 165.) / 1.1;
    if max(abs(u), abs(v)) < 50. { return 0.; }
    if abs(v) >= abs(u) { if v < 0. { return meteo.gris.y; } return meteo.gris.z; }
    if u < 0. { return meteo.gris.w; } return meteo.gris.x;
}
fn gris_ici(p: vec2<f32>) -> f32 {
    let c = (p + 165.) / 2. - 0.5; let i = vec2<i32>(floor(c)); let f = c - floor(c);
    return mix(mix(gris_case(i.x, i.y), gris_case(i.x + 1, i.y), f.x), mix(gris_case(i.x, i.y + 1), gris_case(i.x + 1, i.y + 1), f.x), f.y);
}

const CREAM = vec3(242., 232., 216.); const PINK = vec3(232., 160., 160.); const PINKD = vec3(213., 147., 147.); const GOLD = vec3(224., 176., 80.); const GREY = vec3(110., 106., 102.); const VIOLET = vec3(110., 90., 138.);
const GRASS = vec3(110., 122., 48.); const RIM = vec3(86., 98., 42.); const TAN = vec3(148., 104., 62.); const CLOD = vec3(74., 52., 36.); const GRIT = vec3(160., 122., 80.);
const SALMON = vec3(232., 160., 112.); const SALMOND = vec3(216., 138., 96.); const CRACK = vec3(106., 62., 52.); const DUST = vec3(184., 132., 104.);
const SAND0 = vec3(242., 220., 176.); const SAND1 = vec3(220., 176., 122.); const SAND2 = vec3(210., 168., 152.);
const SNOW0 = vec3(244., 247., 251.); const SNOW1 = vec3(214., 224., 238.); const SNOWD = vec3(174., 188., 214.); const ICE0 = vec3(238., 248., 252.); const ICE1 = vec3(207., 230., 241.); const ICEC = vec3(148., 190., 214.); const MUDD = vec3(85., 60., 58.); const CHIP = vec3(238., 242., 248.);
const GOLD0 = vec3(220., 200., 98.); const GOLD1 = vec3(184., 158., 62.); const MOSS = vec3(122., 138., 48.); const MOSSD = vec3(94., 106., 38.); const SHARD = vec3(240., 234., 208.);
const LEAF0 = vec3(164., 174., 78.); const LEAF1 = vec3(108., 126., 50.); const CLOVER = vec3(100., 118., 52.); const CLOVERD = vec3(78., 94., 42.); const PETAL = vec3(242., 188., 198.); const TURF = vec3(110., 138., 52.);
const ODD0 = vec3(216., 175., 160.); const ODD1 = vec3(184., 168., 184.); const ODD2 = vec3(226., 204., 152.);
const J = 0.035; // a joint's width, in metres

fn ghash(i: i32, j: i32) -> f32 { // carte.js's hash (u32 wraps as in GLSL)
    var h = u32(i) * 374761393u + u32(j) * 668265263u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    return f32(h ^ (h >> 16u)) / 4294967296.;
}
fn gnoise(p: vec2<f32>, s: f32) -> f32 { // carte.js's noise
    let f = p / s + 100.; let u = fract(f); let w = u * u * (3. - 2. * u); let c = vec2<i32>(floor(f));
    let a = ghash(c.x, c.y); let b = ghash(c.x + 1, c.y); let d = ghash(c.x, c.y + 1); let e = ghash(c.x + 1, c.y + 1);
    return a + (b - a) * w.x + (d - a) * w.y + (a - b - d + e) * w.x * w.y;
}
fn rot(a: f32) -> mat2x2<f32> { return mat2x2<f32>(cos(a), sin(a), -sin(a), cos(a)); }

// a laid stone: its id, whether the point lies on its joint, its tone (999: its own shade from its id); ok false on bare ground
struct Lay { ok: bool, id: i32, joint: bool, tone: f32 }
fn edge(d: vec2<f32>, s: vec2<f32>, id: i32, r0: f32, rv: f32) -> bool { // each stone its own joint and its own round corners
    let h = J * (0.35 + 0.4 * ghash(id, 9)); let R = r0 + rv * ghash(id, 8); let e = min(d, s - d);
    return e.x < h || e.y < h || (e.x < R && e.y < R && length(vec2(R) - e) > R - h);
}
fn bond(p: vec2<f32>, rh: f32, l0: f32, lv: f32) -> Lay { // running bond, a stone length per row
    let row = i32(floor(p.y / rh)); let l = l0 + ghash(row, 1) * lv; let u = p.x + ghash(row, 2) * l; let col = i32(floor(u / l));
    let id = col * 7919 + row;
    return Lay(true, id, edge(vec2(u - f32(col) * l, p.y - f32(row) * rh), vec2(l, rh), id, 0.06, 0.08), 999.);
}
fn herringbone(p: vec2<f32>) -> Lay { // bricks two units long, alternate staircases of lying and standing ones
    let u = 0.17; let g = p / u; let f = fract(g); let i = i32(floor(g.x)); let j = i32(floor(g.y)); let m = (i - j) & 3;
    if m < 2 {
        let id = (i - m) * 7919 + j;
        return Lay(true, id, edge(vec2(f32(m) + f.x, f.y) * u, vec2(2. * u, u), id, 0.02, 0.035), 999.);
    }
    let id = (i * 7919 + j - select(0, 1, m == 2)) * 3 + 1;
    return Lay(true, id, edge(vec2(f.x, select(0., 1., m == 2) + f.y) * u, vec2(u, 2. * u), id, 0.02, 0.035), 999.);
}
fn basket(p: vec2<f32>) -> Lay { // pairs of bricks, turned a quarter at each square
    let u = 0.25; let i = i32(floor(p.x / (2. * u))); let j = i32(floor(p.y / (2. * u))); let f = p - vec2(f32(i), f32(j)) * 2. * u;
    let across = ((i + j) & 1) == 1; let t = select(f.y, f.x, across);
    let id = (i * 7919 + j) * 2 + select(0, 1, t >= u);
    let d = f - select(vec2(0., select(0., u, t >= u)), vec2(select(0., u, t >= u), 0.), across);
    return Lay(true, id, edge(d, select(vec2(2. * u, u), vec2(u, 2. * u), across), id, 0.025, 0.045), 999.);
}
fn strewn(p: vec2<f32>) -> Lay { // bare ground with flat stones strewn over it, each a skewed quad turned any way, with its own shade
    let c = 0.9; let i0 = i32(floor(p.x / c)); let j0 = i32(floor(p.y / c));
    for (var i = i0 - 1; i <= i0 + 1; i++) {
        for (var j = j0 - 1; j <= j0 + 1; j++) {
            if ghash(i, j + 40) > 0.5 { continue; }
            let a = ghash(i + 43, j) * 6.283; let d = p - (vec2(f32(i), f32(j)) + 0.2 + vec2(ghash(i, j + 41), ghash(i + 42, j)) * 0.6) * c;
            let v = -d.x * sin(a) + d.y * cos(a); let u = d.x * cos(a) + d.y * sin(a) + v * (ghash(i, j + 44) - 0.5);
            let hu = u / (0.18 + ghash(i + 45, j) * 0.14); let hv = v / (0.13 + ghash(i, j + 46) * 0.1);
            if hu * hu * hu * hu + hv * hv * hv * hv < 1. { return Lay(true, i * 7919 + j, false, select(18., -30., ghash(i + 47, j) < 0.7)); }
        }
    }
    return Lay(false, 0, false, 999.);
}
fn lay(p0: vec2<f32>, kind: i32) -> Lay { // the laying, per kind, picked by a slow noise: pave strewn, herringbone, flags; market flags, strewn, basket; skirt strewn
    let n = clamp((gnoise(p0, 7.) - 0.2) / 0.6, 0., 0.999); let k = i32(n * select(4., 5., kind == 0));
    let p = p0 + (vec2(gnoise(p0, 0.7), gnoise(p0 + 23., 0.7)) - 0.5) * 0.11; // the courses wander a few centimetres: laid by hand, not ruled
    if kind == 0 && k == 1 { return herringbone(p); }
    if (kind == 0 && k == 3) || (kind == 1 && k == 0) { return bond(p, 0.62, 0.6, 0.5); }
    if kind == 1 && k == 2 { return basket(p); }
    return strewn(p);
}
fn rosette(d: vec2<f32>) -> vec3<f32> { // painted as on LBA's squares: rings of coloured stones, petals, a violet heart
    let r = length(d); let s = atan2(d.y, d.x) / 0.19635;
    var c = select(select(select(select(GREY, CREAM, r < 1.26), GREY, r < 1.06), PINKD, r < 1.02), CREAM, r < 0.8);
    for (var k = 0; k < 8; k++) {
        let a = f32(k) * 0.785; let e = (vec2(d.x * cos(a) + d.y * sin(a), d.y * cos(a) - d.x * sin(a)) - vec2(0.42, 0.)) / vec2(0.3, 0.12);
        if dot(e, e) < 1. { c = select(GOLD, PINK, k % 2 == 1); }
    }
    if r < 0.22 { c = select(VIOLET, CREAM, r < 0.1); }
    if r > 1.06 && abs(s - round(s)) * 0.19635 * r < 0.016 { c = mix(c, vec3(60., 50., 45.), 0.55); } // the joints between the outer ring's stones
    return c;
}
// the nearest of 3×3 jittered points on a grid g, the hash offsets k: its cell, and the two nearest distances
struct Cell { m: vec2<i32>, d1: f32, d2: f32 }
fn cell(p: vec2<f32>, g: f32, j0: f32, jv: f32, k: i32) -> Cell {
    let q = vec2<i32>(floor(p / g)); var m = q; var d1 = 99.; var d2 = 99.;
    for (var i = -1; i <= 1; i++) {
        for (var j = -1; j <= 1; j++) {
            let e = q + vec2(i, j); let d = distance(p, (vec2<f32>(e) + j0 + vec2(ghash(e.x, e.y + k), ghash(e.x + k + 1, e.y)) * jv) * g);
            if d < d1 { d2 = d1; d1 = d; m = e; } else if d < d2 { d2 = d; }
        }
    }
    return Cell(m, d1, d2);
}
fn ground_colour(p: vec2<f32>) -> vec3<f32> {
    let fw = max(fwidth(p.x), fwidth(p.y)); let fine = 1. - smoothstep(0.02, 0.06, fw); let mid = 1. - smoothstep(0.06, 0.2, fw); // what a pixel covers fades out, not to shimmer far off
    let t = (p - sol.box_.xy) * sol.box_.zw + (vec2(gnoise(p, 1.1), gnoise(p + 37., 1.1)) - 0.5) * 2.4; let size = vec2<i32>(textureDimensions(kinds)); // warped by ±1.2 texels
    let b0 = floor(t - 0.5); let f = t - 0.5 - b0;
    var ws = array<f32, 4>((1. - f.x) * (1. - f.y), f.x * (1. - f.y), (1. - f.x) * f.y, f.x * f.y); // the kind whose four nearest texels weigh most: edges along smooth curves
    var ks: array<i32, 4>;
    for (var q = 0; q < 4; q++) { ks[q] = i32(textureLoad(kinds, clamp(vec2<i32>(b0) + vec2(q & 1, q >> 1), vec2(0), size - 1), 0).a * 255. + 0.5); }
    var kind = ks[0]; var most = -1.;
    for (var q = 0; q < 4; q++) { var w = 0.; for (var r = 0; r < 4; r++) { if ks[r] == ks[q] { w += ws[r]; } } if w > most { most = w; kind = ks[q]; } }
    var c = textureSampleLevel(kinds, kinds_s, t / vec2<f32>(size), 0.).rgb * 255.; // the kinds' colours, blended at their edges
    var v = (ghash(i32(floor(p.x * 48.)), i32(floor(p.y * 48.))) - 0.5) * 8. * fine + (gnoise(p, 0.6) - 0.5) * 14.;
    if kind == 3 { // earth: olive patches with a darker rim, tan bare spots, pebbles and clods
        let n = gnoise(p, 1.7) + (gnoise(p, 0.35) - 0.5) * 0.2;
        if n > 0.6 { c = select(GRASS, RIM, n < 0.63); } else if n < 0.24 { c = TAN; }
        let q = vec2<i32>(floor(p / 0.5)); let d = p - (vec2<f32>(q) + 0.2 + vec2(ghash(q.x, q.y + 21), ghash(q.x + 22, q.y)) * 0.6) * 0.5;
        if ghash(q.x, q.y + 20) < 0.8 && length(d) < (0.03 + ghash(q.x + 23, q.y) * 0.06) * (0.88 + 0.12 * sin(5. * atan2(d.y, d.x) + ghash(q.x, q.y + 24) * 6.)) { c = select(GRIT, CLOD, ghash(q.x + 25, q.y) < 0.7); }
    } else if kind == 8 || kind == 20 { // sand: big flat polygons in several tones, dune stripes painted flat in salmon over them; the soft dunes: striped all over, thicker
        let m = cell(p, 4.5, 0.1, 0.8, 70).m;
        let tt = ghash(m.x + 72, m.y); if tt < 0.3 { c = SAND0; } else if tt >= 0.55 { c = select(SAND2, SAND1, tt < 0.85); }
        let r = mat2x2<f32>(0.87, 0.5, -0.5, 0.87) * p; let u = r.x + abs(fract(r.y / 1.6) - 0.5) * 1.1 + gnoise(p, 9.) * 5.; let s = fract(u / 2.8);
        let on = select(smoothstep(0.38, 0.5, gnoise(p, 6.)), 1.6, kind == 20);
        if s < 0.13 * on { c = select(SALMON, SALMOND, s < 0.035 * on); }
    } else if kind == 9 || kind == 18 { // dirt: brown, cracked into plates, dust in the hollows; the countryside's flagstones: pale wide plates, grass in the joints
        if kind == 9 { c = mix(c, DUST, smoothstep(0.55, 0.8, gnoise(p, 2.3)) * 0.7); }
        let e = cell(p, select(1.1, 0.8, kind == 9), 0.15, 0.7, 60);
        if kind == 18 { if e.d2 - e.d1 < 0.09 { c = TURF; } v *= 0.5; } else if e.d2 - e.d1 < 0.045 { c = mix(c, CRACK, 0.35 + 0.65 * fine); }
    } else if kind == 11 || kind == 12 || kind == 19 { // snow: wide soft facets in pale blues, each a soft mound; the pack ice: smaller plates, cracked; the deep powder: wider, puffier
        let g = select(select(2.6, 4.2, kind == 19), 3.2, kind == 11); let e = cell(p, g, 0.1, 0.8, 80);
        let tt = ghash(e.m.x + 82, e.m.y);
        if kind != 12 {
            if tt < 0.35 { c = SNOW0; } else if tt >= 0.7 { c = SNOW1; }
            c = mix(c, SNOWD, smoothstep(0.15, 0.75, e.d1 / g) * select(0.3, 0.55, kind == 19)); v *= 0.35;
        } else {
            if tt < 0.3 { c = ICE0; } else if tt >= 0.65 { c = ICE1; }
            if e.d2 - e.d1 < 0.05 { c = mix(c, ICEC, 0.4 + 0.6 * fine); } v *= 0.5;
        }
    } else if kind == 13 { // frozen earth: brown, darker hollows, white chips of snow strewn over it
        c = mix(c, MUDD, smoothstep(0.5, 0.8, gnoise(p, 1.9)) * 0.6);
        let q = vec2<i32>(floor(p / 0.6)); let a = ghash(q.x + 92, q.y) * 6.283;
        let d = rot(a) * (p - (vec2<f32>(q) + 0.2 + vec2(ghash(q.x, q.y + 90), ghash(q.x + 91, q.y)) * 0.6) * 0.6);
        if ghash(q.x, q.y + 93) < 0.3 && abs(d.x) + abs(d.y) * 1.6 < 0.06 + ghash(q.x + 94, q.y) * 0.1 { c = CHIP; }
    } else if kind == 15 || kind == 17 { // the mountain's grass: wide flat facets in yellows, olive moss by patches, pale shards strewn; the countryside's meadow: the same in greens
        let m = cell(p, 2.8, 0.1, 0.8, 100).m;
        let tt = ghash(m.x + 102, m.y); let n = gnoise(p, 2.1) + (gnoise(p, 0.4) - 0.5) * 0.2;
        let green = kind == 17;
        if tt < 0.3 { c = select(GOLD0, LEAF0, green); } else if tt >= 0.7 { c = select(GOLD1, LEAF1, green); }
        if n > 0.64 { c = select(select(MOSS, CLOVER, green), select(MOSSD, CLOVERD, green), n < 0.67); }
        let r = vec2<i32>(floor(p / 0.7)); let a = ghash(r.x + 105, r.y) * 6.283;
        let d = rot(a) * (p - (vec2<f32>(r) + 0.2 + vec2(ghash(r.x, r.y + 103), ghash(r.x + 104, r.y)) * 0.6) * 0.7);
        if ghash(r.x, r.y + 106) < 0.22 && abs(d.x) * 0.5 + abs(d.y) * 2. < 0.07 + ghash(r.x + 107, r.y) * 0.08 { c = select(SHARD, PETAL, green); }
        v *= 0.6;
    } else if kind == 14 { v *= 0.4; // the pink trail: flat, as painted
    } else if kind < 3 || kind == 10 || kind == 16 { // the paved kinds, the desert's track and the mountain's path: bare with flat stones strewn
        let l = lay(p, kind);
        if l.ok {
            let r = ghash(l.id & 0x7fffffff, 5);
            if r < 0.06 { c = select(select(ODD2, ODD1, r < 0.04), ODD0, r < 0.02); }
            v += select(select(l.tone, (r - 0.5) * 26., l.tone == 999.) * mid, -30. * fine, l.joint); // soft joints: warm, not drawn in ink
        }
        for (var k = 0u; k < sol.n_rosettes; k++) { if distance(p, sol.rosettes[k].xy) < 1.3 { c = rosette(p - sol.rosettes[k].xy); v = 0.; } }
    }
    return clamp(c + v, vec3(0.), vec3(255.)) / 255.;
}
fn g_linear(c: vec3<f32>) -> vec3<f32> { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(vec3(0.04045), c)); }

// the sun let through by the clouds (vignette.js cloudLit): the cloud map read where the sun's ray to this point crosses the clouds' plane, 47 m up
// the shadows of what moves (monde/ombre.rs): the map of the light that gives none, taken off the sun
fn mobiles(pbr: PbrInput) -> f32 {
    let z = position_world_to_view(pbr.world_position.xyz).z;
    for (var i = 0u; i < lights.n_directional_lights; i++) {
        let l = lights.directional_lights[i];
        if all(l.color.rgb == vec3(0.)) && (l.flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u { return fetch_directional_shadow(i, pbr.world_position, pbr.world_normal, z, pbr.frag_coord.xy); }
    }
    return 1.;
}
fn cloud_lit(p: vec3<f32>) -> f32 {
    let q = p.xz + meteo.nuage.xy * (47. - p.y);
    let shift = (meteo.nuage.w + 2.5 * globals.time) % 640. - meteo.nuage.w; // the clouds blown east since the export, as meteo.rs moves them
    return 1. - meteo.nuage.z * textureSampleLevel(ombre, ombre_s, vec2(q.x - shift + 320., 320. - q.y) / 640., 0.).r;
}
// kit.js AO_GLSL: the baked texel (1 − occlusion, the height seen from above) a little out along the normal; a wall takes its foot's, fading up 2 m;
// under a cover, darker the lower it is. Towards a warm brown, the cold's wedge a blue
fn ao(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let q = p.xz + n.xz * 0.3; let uv = vec2((q.x - sol.ao_box.x) * sol.ao_box.z, 1. - (q.y - sol.ao_box.y) * sol.ao_box.w);
    var o = 1.;
    if all(uv == clamp(uv, vec2(0.), vec2(1.))) {
        let s = textureSampleLevel(ao_t, ao_s, uv, 0.).rg;
        o = select(mix(s.x, 1., smoothstep(0., 2., p.y - s.y)), mix(0.55, 0.9, smoothstep(0.5, 6., s.y - p.y)), p.y < s.y - 0.4);
    }
    let tint = select(sol.ao_tint.rgb, sol.ao_cold.rgb, sol.ao_cold.a > 0. && -p.z > max(55., abs(p.x)));
    return mix(tint, vec3(1.), clamp(1. - (1. - o) * sol.ao_tint.w, 0., 1.));
}
fn srgb(c: vec3<f32>) -> vec3<f32> { return mix(c * 12.92, 1.055 * pow(c, vec3(1. / 2.4)) - 0.055, step(vec3(0.0031308), c)); }

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    @if(SOL) { pbr.material.base_color = vec4(pbr.material.base_color.rgb * g_linear(ground_colour(in.world_position.xz)), pbr.material.base_color.a); } // fwidth in it: before any branch
    let tag = get_tag(in.instance_index);
    if ((tag >> 24u) & 1u) != 0u {
        pbr.material.base_color = vec4(pbr.material.base_color.rgb * g_linear(vec3(f32(tag & 255u), f32((tag >> 8u) & 255u), f32((tag >> 16u) & 255u)) / 255.), pbr.material.base_color.a);
    }
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);
    var out: FragmentOutput;
    if (pbr.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        pbr.directional_shadow_factor = mobiles(pbr);
        out.color = apply_pbr_lighting(pbr); // the sun alone (no ambient) and the glow
        let glow = pbr.material.emissive.rgb * out.color.a;
        var sun = vec3(1.);
        if sol.fog_range.z > 0.5 { sun = vec3(cloud_lit(in.world_position.xyz)); }
        var a = vec3(1.);
        if sol.ao_tint.w > 0. { a = ao(in.world_position.xyz, pbr.N); sun *= mix(vec3(1.), a, 0.4); } // shortcut: the sun's specular dimmed too (three: its diffuse only), a rough world shows little of it
        let hemi = mix(meteo.ground.rgb, meteo.sky.rgb, 0.5 * pbr.N.y + 0.5) * meteo.sky.w; // three's HemisphereLight: irradiance × Lambert's 1/π
        out.color = vec4((out.color.rgb - glow) * sun + glow + pbr.material.base_color.rgb * (1. - pbr.material.metallic) * hemi * a * view.exposure, out.color.a);
    } else {
        out.color = pbr.material.base_color;
    }
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    if sol.fog.w > 0.5 {
        let f = smoothstep(sol.fog_range.x, meteo.fog.w, -position_world_to_view(in.world_position.xyz).z);
        out.color = vec4(g_linear(mix(srgb(out.color.rgb), meteo.fog.rgb, f)), out.color.a);
    }
    if sol.vif == 0u && max(meteo.gk.x, max(meteo.gris.x, max(meteo.gris.y, max(meteo.gris.z, meteo.gris.w)))) > 0. { // the world greyed (gris.rs), the colour kept where nothing is
        out.color = vec4(g_linear(griser(srgb(out.color.rgb), max(meteo.gk.x, gris_ici(in.world_position.xz)))), out.color.a);
    }
    return out;
}
