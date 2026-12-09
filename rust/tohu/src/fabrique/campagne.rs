// campagne.js: the countryside at the final level of detail, inside a box (vignette.js with the body's data-zone).
// carte's cells, each at its level (3 m): olive meadows in terraces, brown clods along their edges, cliffs of violet rock banded brown up top between the levels;
// woods of round firs and white birches, the brook and the pond, the torrent and its plank bridges, its fall into the gorge onto a beach, the sea round it and its stacks; the road's flagstone stairs;
// the hamlet: thatched stone cottages round a well, a vegetable patch in its fence; a ring of standing stones, pink boulders; the giant tree seen from the town.
use super::batir::{fence, Atelier};
use super::carte::{hash, noise, shoreline, Carte, Case, HALF, K, STOREY, WADE, WADING};
use super::eau::water_material;
use super::formes::Forme;
use super::kit::{edging, scatter, Edging, Parts, Prop, Rules, Solid};
use super::maison::WOOD;
use super::relief::{climbs, crag_tone, tones, tread, upward, Rims, DIRS};
use super::roche::{cliff_rows, cragged, cspans, CAMPAGNE};
use super::scene::{flowing, lin64, paint, Materiau, Objet, Scene, Texture, DOUBLE};
use super::sol::sol;
use super::textures;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

const CLIFF: [u32; 3] = [0x4A4262, 0x544A6C, 0x5E5274];
const LIP: [u32; 5] = [0x8A9A3C, 0x8A9A3C, 0x7E8C3C, 0x66722F, 0x525C28];
const DEEP: u32 = 0x2A2640;
const STAIR: u32 = 0xC4C0A2;
const PLANK: u32 = 0x8A5A34;
const QUAD: [[f64; 2]; 6] = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [1.0, -1.0]];
const WATER: [&str; 4] = ["torrent", "falls", "shallow", "pond"];
const SINK: f64 = 0.9; // the water under its banks
const DROP: f64 = 24.0; // the gorge: its walls DROP down under its rim, the sea SEA under the lowest rim
const SEA: f64 = 14.0;
const SAND: u32 = 0xF2DCA8;
const WETSAND: u32 = 0xB89C72;
const COTTAGES: [[f64; 3]; 4] = [[9.0, 61.0, 0.1], [21.0, 58.5, -0.15], [11.0, 76.0, PI / 2.0 + 0.1], [24.0, 72.0, -PI / 2.0 + 0.12]]; // x, z, turn: the hamlet round its well, east of the road at its foot
const HOUSE: [f64; 3] = [6.0, 5.0, 4.2]; // each cottage w, d and its eaves' height
const WELL: [f64; 2] = [16.0, 67.5]; // the well amid the cottages, the vegetable patch by the road
const PATCH: [f64; 4] = [2.5, 64.0, 8.0, 70.0];
pub const GIANT: (f64, f64, f64, f64) = (-14.0, 132.0, 36.0, 15.0); // x, z, h, r: the landmark seen from the town, a tree 36 m high in the clearing by the pond
const MENHIRS: (f64, f64, f64, i32) = (58.0, 70.0, 5.0, 7); // x, z, r, n: a ring of standing stones on the meadow east of the hamlet
const OPEN: f64 = -1.2; // the open sea, just under the beyond's plane; the coast's pink granite, grey with lichen on top, dark at the waterline
const GRANITE: [u32; 3] = [0xC8927A, 0xD6A68A, 0xBE8A78];
const LICHEN: [u32; 2] = [0xB4AC9E, 0xC2B8A8];
const WET: u32 = 0x5A4640;
const PATH: [f64; 2] = [3.2, 5.6]; // the coastal path that far in from the coast, the rope fence along the cliff's edge
const FENCE: f64 = 2.8;
const FLOW: [(&str, [f64; 2]); 3] = [("torrent", [0.0, 0.5]), ("shallow", [0.0, -0.15]), ("pond", [0.012, 0.008])]; // uv a second, 6 m to one: the torrent north to its fall at 3 m/s, the brook south into the pond, the pond barely drifting
fn shore_z(x: f64) -> f64 { shoreline(x / K) * K } // the coast's line in metres

fn wet(c: Option<&Case>) -> bool { c.is_some_and(|c| WATER.contains(&c.ty)) }
fn low(c: Option<&Case>) -> bool { c.is_some_and(|c| c.ty == "void") }
fn ocean(c: Option<&Case>) -> bool { c.is_some_and(|c| c.ty == "sea") }
fn road(c: Option<&Case>) -> bool { c.is_some_and(|c| c.ty == "path" || c.ty == "stairs" || c.ty == "passage") }
fn woody(c: Option<&Case>) -> bool { c.is_some_and(|c| c.ty == "wood") }
fn flow_of(c: &Case) -> &'static str { if c.ty == "falls" || c.ty == "bridge" { "torrent" } else { c.ty } }
// three's Color.offsetHSL on a linear colour (the working space)
fn offset_hsl([r, g, b]: [f64; 3], dl: f64) -> [f64; 3] {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (min + max) / 2.0;
    let (mut h, mut s) = (0.0, 0.0);
    if min != max {
        let d = max - min;
        s = if l <= 0.5 { d / (max + min) } else { d / (2.0 - max - min) };
        h = if max == r { (g - b) / d + if g < b { 6.0 } else { 0.0 } } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
        h /= 6.0;
    }
    let (h, s, l) = (((h % 1.0) + 1.0) % 1.0, s.clamp(0.0, 1.0), (l + dl).clamp(0.0, 1.0));
    if s == 0.0 { return [l; 3] }
    let p = if l <= 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let q = 2.0 * l - p;
    let hue = |mut t: f64| { if t < 0.0 { t += 1.0 } if t > 1.0 { t -= 1.0 } if t < 1.0 / 6.0 { q + (p - q) * 6.0 * t } else if t < 0.5 { p } else if t < 2.0 / 3.0 { q + (p - q) * 6.0 * (2.0 / 3.0 - t) } else { q } };
    [hue(h + 1.0 / 3.0), hue(h), hue(h - 1.0 / 3.0)]
}
fn lerp(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }
fn prop(name: &'static str, x: f64, y: f64, z: f64, s: f64, ry: f64) -> Prop { Prop { name, x, y, z, s, ry } }

/// the box and what top() needs: the stairs' feet, the bridges' decks
pub struct Lieu<'c> { c: &'c Carte, x0: f64, z0: f64, x1: f64, z1: f64, foot: HashMap<(usize, usize), i32>, decks: HashMap<(usize, usize), f64> }
impl Lieu<'_> {
    fn inside(&self, c: Option<&Case>) -> bool { c.is_some_and(|c| c.zone == "campagne" && c.x > self.x0 && c.x < self.x1 && c.z > self.z0 && c.z < self.z1) }
    fn off(&self, c: Option<&Case>) -> bool { c.is_none() && self.z1 >= HALF } // past the world's south edge, the open sea
    fn top(&self, c: Option<&Case>) -> f64 {
        if self.off(c) || ocean(c) { return OPEN }
        if !self.inside(c) { return 0.0 }
        let c = c.unwrap();
        if wet(Some(c)) { c.level as f64 * STOREY - SINK - if WADE.contains(&c.ty) { WADING } else { 0.0 } }
        else if low(Some(c)) { c.level as f64 * STOREY - DROP }
        else { (if c.ty == "stairs" { self.foot[&(c.i, c.j)] } else { c.level }) as f64 * STOREY }
    }
    pub fn floor(&self, x: f64, z: f64) -> f64 { let c = self.c.cell_at(x, z); c.and_then(|c| self.decks.get(&(c.i, c.j)).copied()).unwrap_or_else(|| self.top(c)) }
}

/// a plank bridge over the torrent: its cells, its deck's height, its own parts (blocks, stones, solids), for the vignette to build apart (a disc cuts it down)
pub struct Passerelle { pub cells: Vec<(usize, usize)>, pub deck: f64, pub parts: Parts }
/// what campagne() returns: the parts; the bridges; waves, the spots the surf breaks on (kit.surf's); waters, the water meshes' indices in the scene,
/// flood the torrent's own (its material floods, vignette.js); rocks, the meshes smoothWorld rounds (the JS's userData.rock); floor() and shore()
pub struct Campagne<'c> { pub parts: Parts, pub bridges: Vec<Passerelle>, pub waves: Option<Vec<[f64; 5]>>, pub waters: Vec<usize>, pub flood: Option<usize>, pub rocks: Vec<usize>, lieu: Lieu<'c>, feet: Vec<[f64; 4]> }
impl Campagne<'_> {
    pub fn floor(&self, x: f64, z: f64) -> f64 { self.lieu.floor(x, z) }
    /// the beach's height over the sea, under 0 in the water
    pub fn shore(&self, x: f64, z: f64) -> f64 { if self.feet.is_empty() { -1.0 } else { hump(&self.feet, x, z) } }
}
// the beach the fall lands on: a low hump of sand out from the cliff's foot, wavy at its edge; a pool where the water hits
fn hump(feet: &[[f64; 4]], x: f64, z: f64) -> f64 {
    feet.iter().fold(-1f64, |m, &[fx, fz, a, b]| m.max(1.3 * (1.0 - (x - fx - a * 3.0).hypot(z - fz - b * 3.0) / (6.5 + noise(x, z, 2.5) * 3.0))))
        - 1.8 * feet.iter().fold(0f64, |m, &[fx, fz, a, b]| m.max(1.0 - (x - fx - a * 0.8).hypot(z - fz - b * 0.8) / 2.4))
}

// a mesh of triangles from flat positions, its normals computed, casting and taking shadows; extra: a uv or colour attribute; its index in the scene
fn mesh(scene: &mut Scene, pos: &[f64], material: Materiau, uv: Option<&[f64]>, col: Option<&[f64]>) -> usize {
    let mut g = Forme { pos: pos.chunks(3).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect(), ..Default::default() };
    if let Some(uv) = uv { g.uv = uv.chunks(2).map(|p| [p[0] as f32, p[1] as f32]).collect(); }
    if let Some(col) = col { g.col = col.chunks(3).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect(); }
    g.compute_vertex_normals();
    let o = scene.add(Objet::mesh(Rc::new(g), Rc::new(material)));
    (o.cast, o.recv) = (true, true);
    scene.objets.len() - 1
}
fn rect(out: &mut Vec<f64>, xa: f64, za: f64, xb: f64, zb: f64, y: f64, mut uvs: Option<&mut Vec<f64>>) {
    for [x, z] in [[xa, za], [xa, zb], [xb, zb], [xa, za], [xb, zb], [xb, za]] { out.extend([x, y, z]); if let Some(u) = uvs.as_deref_mut() { u.extend([x / 6.0, z / 6.0]); } }
}
// the water's positions and uvs by kind of flow, in the order the kinds first come (the JS's object keys)
fn flow<'a>(water: &'a mut Vec<(&'static str, Vec<f64>, Vec<f64>)>, k: &'static str) -> (&'a mut Vec<f64>, &'a mut Vec<f64>) {
    let n = water.iter().position(|w| w.0 == k).unwrap_or_else(|| { water.push((k, vec![], vec![])); water.len() - 1 });
    let w = &mut water[n];
    (&mut w.1, &mut w.2)
}

pub fn campagne<'c>(scene: &mut Scene, _at: &mut Atelier, c: &'c Carte, x0: f64, z0: f64, x1: f64, z1: f64) -> Campagne<'c> {
    let mut l = Lieu { c, x0, z0, x1, z1, foot: HashMap::new(), decks: HashMap::new() };
    let bx: Vec<&Case> = c.cells.iter().filter(|cc| l.inside(Some(cc))).collect();
    let at = |i: usize, j: usize, a: i32, b: i32| c.at(i as i32 + a, j as i32 + b);
    let mut parts = Parts::default();
    // the road's stairs: a column of stair cells per flight, from its low level to its high one, down to the centre's street where the road leaves it; a stair cell lies at its flight's foot
    let mut stairs: Vec<&Case> = bx.iter().copied().filter(|c| c.ty == "stairs").collect();
    stairs.sort_by(|a, b| a.i.cmp(&b.i).then(a.j.cmp(&b.j)));
    let mut cols: Vec<Vec<&Case>> = vec![];
    for cc in stairs { match cols.last_mut() { Some(col) if col.last().is_some_and(|p| p.i == cc.i && p.j + 1 == cc.j) => col.push(cc), _ => cols.push(vec![cc]) } } // shortcut: flights along z only, the south road
    let flights: Vec<(Vec<&Case>, i32, i32, f64)> = cols.into_iter().map(|col| {
        let mut run: Vec<Option<&Case>> = vec![at(col[0].i, col[0].j, 0, -1)];
        run.extend(col.iter().map(|c| Some(*c)));
        run.push(at(col[0].i, col.last().unwrap().j, 0, 1));
        let run: Vec<&Case> = run.into_iter().flatten().filter(|n| col.iter().any(|c| std::ptr::eq(*c, *n)) || n.zone == "centre").collect();
        let lo = run.iter().map(|c| c.level).min().unwrap();
        let hi = run.iter().map(|c| c.level).max().unwrap();
        let up = if run.iter().find(|c| c.level == hi).unwrap().z > run.iter().find(|c| c.level == lo).unwrap().z { 1.0 } else { -1.0 };
        (col, lo, hi, up)
    }).collect();
    l.foot = flights.iter().flat_map(|(col, lo, _, _)| col.iter().map(move |c| ((c.i, c.j), *lo))).collect();
    let sea_y = bx.iter().filter(|c| low(Some(c))).map(|c| c.level as f64).fold(f64::INFINITY, f64::min) * STOREY - SEA;
    // the bridges, a deck per span at its lowest bank
    let mut spans: Vec<Vec<&Case>> = vec![];
    for &cc in &bx {
        if cc.ty != "bridge" || l.decks.contains_key(&(cc.i, cc.j)) { continue }
        let mut run = vec![cc];
        let mut k = 0;
        while k < run.len() {
            let b = run[k];
            for [a, e] in DIRS { if let Some(n) = at(b.i, b.j, a, e).filter(|n| l.inside(Some(n)) && n.ty == "bridge") { if !run.iter().any(|r| std::ptr::eq(*r, n)) { run.push(n); } } }
            k += 1;
        }
        let y = run.iter().map(|n| n.level).min().unwrap() as f64 * STOREY;
        for n in &run { l.decks.insert((n.i, n.j), y); }
        spans.push(run);
    }
    let l = l;
    let top = |c: Option<&Case>| l.top(c);
    let floor = |x: f64, z: f64| l.floor(x, z);
    let inside = |c: Option<&Case>| l.inside(c);
    let off = |c: Option<&Case>| l.off(c);
    let rims = Rims::new(c, inside, move |c: &Case| top(Some(c)), floor, 1.0); // the rims rounded, a lip of turf rolled over them

    // the ground: a quad per cell at its level, drawn by the kit's shader; the kinds' edges made wavy
    let kind = |x: f64, z: f64| -> &'static str {
        let cc = c.cell_at(x + (noise(x, z, 3.0) - 0.5) * 2.4, z + (noise(z + 40.0, x, 3.0) - 0.5) * 2.4);
        let d = shore_z(x) - z;
        if road(cc) || (d > PATH[0] && d < PATH[1] && cc.is_some_and(|c| ["ground", "path", "stairs"].contains(&c.ty))) { "flagstones" } else { c.spill(x, z).unwrap_or("meadow") }
    };
    let (mut ground, mut cliff, mut colours, mut hang, mut breakers, mut shore): (Vec<f64>, Vec<f64>, Vec<f32>, Vec<Prop>, Vec<[f64; 4]>, Vec<[f64; 5]>) = Default::default();
    let mut water: Vec<(&'static str, Vec<f64>, Vec<f64>)> = vec![];
    for &cc in &bx { if !wet(Some(cc)) && !low(Some(cc)) && !ocean(Some(cc)) && cc.ty != "bridge" { let y = top(Some(cc)); for [dx, dz] in QUAD { ground.extend(rims.shift(cc.x + dx, y, cc.z + dz, y)); } } }
    // the cliffs: a wall wherever a cell stands over its neighbour, in kit.crag violet rock (ledges, buttresses, cracks), wide tones, lighter up top; down the gorge in rows of 3 m, darker deeper; over a meadow's or a wood's, a lip of turf rolled over the edge; a row of brown clods along a terrace's edge
    let lip = tones(LIP[0], [LIP[2], LIP[3], LIP[4]]);
    for &cc in &bx {
        for (k, [a, b]) in DIRS.into_iter().enumerate() {
            let n = at(cc.i, cc.j, a, b);
            let (y1, y0) = (top(Some(cc)), top(n));
            if y1 - y0 < 0.05 || (low(Some(cc)) && low(n)) || (wet(Some(cc)) && wet(n)) || cc.ty == "bridge" { continue }
            let (af, bf) = (a as f64, b as f64);
            let (ex, ez, px, pz) = (cc.x + af, cc.z + bf, -bf, af);
            let s = cc.i as i32 * 4 + k as i32 + cc.j as i32 * 7919;
            let coast = ocean(n) || off(n);
            let yb = if coast { OPEN - 1.5 } else { y0 }; // the coast down under the waves
            let turf = ["ground", "wood", "ridge"].contains(&cc.ty) && n.is_none_or(|n| n.ty != "stairs");
            let ll = if turf { 0.55f64.min((y1 - y0) * 0.45) } else { 0.0 };
            let mut ys = cliff_rows(yb, y1, ll);
            let last = ys.len() - 1;
            ys[last] -= ll * 0.8; // the rock tucked under the lip
            let tame = if n.is_some_and(|n| n.ty == "stairs") { 0.0 } else { 1.0 };
            let st = |e: i32| { let m = at(cc.i, cc.j, -b * e, a * e); let mn = m.and_then(|m| at(m.i, m.j, a, b)); mn.is_some() && (top(m) - y1).abs() < 0.05 && (top(mn) - top(n)).abs() < 0.05 };
            let ends = [st(-1), st(1)];
            let v = |u: f64, r: usize| -> [f64; 3] { // kit.crag's rock, none at a corner where the wall turns, nor into the steps; the corners rounded
                let w = u * 2.0 - 1.0;
                let (x, z) = (ex + px * w, ez + pz * w);
                let o = if (u == 0.0 && !ends[0]) || (u == 1.0 && !ends[1]) { 0.0 } else { cragged(x, ys[r], z, af, bf, y1, &CAMPAGNE) * tame };
                let p = rims.shift(x, ys[r], z, y1);
                [p[0] + af * o, p[1], p[2] + bf * o]
            };
            let big = hash(((ex + 300.0) / 7.0).floor() as i32, ((ez + 300.0) / 7.0).floor() as i32 + 3); // the rock's tone over 7 m, wide facets rather than a patchwork
            for r in 0..ys.len() - 1 { for [u0, u1] in cspans() {
                let q = [v(u0, r), v(u1, r), v(u1, r + 1), v(u0, r + 1)];
                let h = hash(s + r as i32, (u0 * 2.0 + 5.0) as i32); // hash truncates u0 * 2 + 5
                let mut col = lin64(if !coast { CLIFF[2.min((big * 2.4 + h * 0.8).floor() as usize)] } else if ys[r + 1] < OPEN + 0.4 { WET } else if r == ys.len() - 2 { LICHEN[(h * 2.0).floor() as usize] } else { GRANITE[(h * 3.0).floor() as usize] });
                if !coast { col = offset_hsl(col, if r == ys.len() - 2 { 0.035 } else { -0.012 * (ys.len() - 2 - r) as f64 }); }
                if low(n) { col = lerp(col, lin64(DEEP), (1f64).min((y1 - ys[r + 1]) / 14.0)); } // darker deeper down the gorge, not down the sea cliff
                let col = crag_tone(col, &q, af, bf, &CAMPAGNE);
                for m in [0, 2, 1, 0, 3, 2] { cliff.extend(q[m]); colours.extend(col.map(|v| v as f32)); }
            } }
            let rim = |u: f64| { let mut q = v(u, last); q[1] = y1; q };
            if !wet(Some(cc)) { for [u0, u1] in cspans() { upward(&mut ground, [ex, y1, ez], rim(u0), rim(u1)); } } // the rock's top, ground over it
            if ll != 0.0 { rims.roll(rim, ex, ez, af, bf, px, pz, y1, ll, &lip); }
            let (lo, hi, lz, hz) = ((ex - px - af).min(ex + px), (ex - px - af).max(ex + px), (ez - pz - bf).min(ez + pz), (ez - pz - bf).max(ez + pz)); // a metre in under this cell, at the lower side's height
            if inside(n) && wet(n) { let n = n.unwrap(); let (w, u) = flow(&mut water, flow_of(n)); rect(w, lo, lz, hi, hz, n.level as f64 * STOREY - SINK, Some(u)); }
            else if inside(n) && !low(n) && !ocean(n) && n.is_some_and(|n| n.ty != "bridge" && n.ty != "stairs") { rect(&mut ground, lo, lz, hi, hz, y0, None); }
            if coast && !wet(Some(cc)) { // the coast's foot: rounded blocks heaped half in the sea, foam round them, now and then a tor jutting out of the cliff and a wave breaking
                let w = (hash(s, 24) - 0.5) * 1.2;
                if hash(s, 20) < 0.6 { hang.push(prop("foam", ex + af * 0.7 + px * w, OPEN, ez + bf * 0.7 + pz * w, 1.2 + hash(s, 25) * 0.8, hash(s, 26) * 6.28)); }
                if hash(s, 21) < 0.5 { hang.push(prop("boulders", ex + af * (1.4 + hash(s, 27) * 1.6) + px * w, OPEN - 0.5, ez + bf * (1.4 + hash(s, 27) * 1.6) + pz * w, 0.8 + hash(s, 28) * 0.7, hash(s, 29) * 6.28)); }
                if hash(s, 22) < 0.09 { hang.push(prop("granite", ex + af, y1 - 4.2, ez + bf, 0.8 + hash(s, 30) * 0.4, hash(s, 31) * 6.28)); }
                if hash(s, 23) < 0.05 { breakers.push([ex + af * 2.5, ez + bf * 2.5, af, bf]); }
                shore.push([ex + af * 0.6, ez + bf * 0.6, af, bf, y1]);
            }
            if (cc.ty == "ground" || cc.ty == "wood") && !road(n) && !coast && y1 - y0 > 1.0 && hash(s, 9) < 0.7 { // the edge lined with clods, as LBA's terraces
                let m = 1 + (hash(s, 10) * 3.0).floor() as i32;
                for q in 0..m { let w = ((q as f64 + 0.5) / m as f64) * 2.0 - 1.0 + (hash(s, q + 11) - 0.5) * 0.4; hang.push(prop("clod", ex - af * 0.35 + px * w, y1, ez - bf * 0.35 + pz * w, 0.7 + hash(s, q + 14) * 0.6, hash(s, q + 17) * 6.28)); }
            }
        }
    }
    let sol = Rc::new(sol(kind, x0 - 1.0, z0 - 1.0, x1 + 1.0, z1 + 1.0, 4.0));
    mesh(scene, &ground, Materiau { flat: false, sol: Some(sol), ..paint(0xffffff) }, None, None);
    let cliff_colours: Vec<f64> = colours.iter().map(|v| *v as f64).collect();
    let mut rocks = vec![mesh(scene, &cliff, Materiau { vcol: true, ..paint(0xffffff) }, None, Some(&cliff_colours))]; // smoothWorld rounds it and blends its colours
    rims.lips(scene, |_| {});

    // the torrent: teal water, flecked with foam, a step of water down between two of its levels; where it meets the gorge, a fall down to the beach, foam on its lip and at its foot
    let (mut fall, mut fall_uv, mut feet): (Vec<f64>, Vec<f64>, Vec<[f64; 4]>) = Default::default();
    for &cc in &bx { if wet(Some(cc)) || cc.ty == "bridge" { let (w, u) = flow(&mut water, flow_of(cc)); for [dx, dz] in QUAD { w.extend([cc.x + dx, cc.level as f64 * STOREY - SINK, cc.z + dz]); u.extend([(cc.x + dx) / 6.0, (cc.z + dz) / 6.0]); } } }
    for &cc in &bx {
        if !wet(Some(cc)) { continue }
        for (k, [a, b]) in DIRS.into_iter().enumerate() {
            let n = at(cc.i, cc.j, a, b);
            let (af, bf) = (a as f64, b as f64);
            let (y1, ex, ez, px, pz) = (cc.level as f64 * STOREY - SINK, cc.x + af, cc.z + bf, -bf, af);
            let (ci, cj, k) = (cc.i as i32, cc.j as i32, k as i32);
            if low(n) {
                let q = [[ex - px, sea_y - 2.0, ez - pz], [ex + px, sea_y - 2.0, ez + pz], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]];
                for m in [0, 2, 1, 0, 3, 2] { fall.extend([q[m][0] + af * 0.15, q[m][1], q[m][2] + bf * 0.15]); fall_uv.extend([(q[m][0] + q[m][2]) / 4.0, q[m][1] / 12.0]); }
                for f in 0..3 {
                    let ff = (f - 1) as f64;
                    hang.push(prop("foam", ex + px * ff * 0.7, y1 - 0.1, ez + pz * ff * 0.7, 0.8 + hash(ci + f, k) * 0.5, f as f64));
                    hang.push(prop("foam", ex + af * 0.6 + px * ff * 0.8, sea_y, ez + bf * 0.6 + pz * ff * 0.8, 1.2 + hash(cj + f, k) * 0.6, f as f64));
                }
                feet.push([ex, ez, af, bf]);
            } else if let Some(n) = n.filter(|n| wet(Some(n)) && n.level < cc.level) {
                let y0 = n.level as f64 * STOREY - SINK;
                let q = [[ex - px, y0, ez - pz], [ex + px, y0, ez + pz], [ex + px, y1, ez + pz], [ex - px, y1, ez - pz]];
                for m in [0, 2, 1, 0, 3, 2] { fall.extend(q[m]); fall_uv.extend([(q[m][0] + q[m][2]) / 4.0, q[m][1] / 12.0]); }
            }
        }
    }
    let t = |d: textures::Dessin| Texture::new(Rc::new(d));
    let (water_tex, fall_tex, sea_tex, bay_tex) = (t(textures::water()), t(textures::fall()), t(textures::sea()), t(textures::bay())); // montagne.js's waterTexture, fallTexture, seaTexture; the coast's BAY
    let mut waters = vec![]; // the voxel page's water (2026-12-01)
    for (k, w, u) in &water { let [du, dv] = FLOW.iter().find(|f| f.0 == *k).unwrap().1; waters.push(mesh(scene, w, water_material(flowing(&water_tex, du, dv), 0.5), Some(u), None)); }
    if !fall.is_empty() { let n = mesh(scene, &fall, Materiau { map: Some(flowing(&fall_tex, 0.0, 0.7)), emissive: super::scene::lin(0x335a58), rough: 0.3, side: DOUBLE, ..paint(0xffffff) }, Some(&fall_uv), None); scene.objets[n].cast = false; }
    // shortcut: kit.spray's motes at the fall's foot are THREE.Points with their own shader, which the Rust scene cannot hold; the spray comes with monde/'s effects
    // no rainbow (user 02/12: « l'arc en ciel aussi », enlevé)
    let (mut sea, mut sea_uv, mut bay, mut bay_uv): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) = Default::default(); // the sea, deep blue in the gorge, turquoise along the coast as in the photos: falling in is the end
    for &cc in &bx {
        if !(low(Some(cc)) || ocean(Some(cc))) { continue }
        for [dx, dz] in QUAD { let (v, uv) = if low(Some(cc)) { (&mut sea, &mut sea_uv) } else { (&mut bay, &mut bay_uv) }; v.extend([cc.x + dx * 1.4, if low(Some(cc)) { sea_y } else { OPEN }, cc.z + dz * 1.4]); uv.extend([(cc.x + dx) / 24.0, (cc.z + dz) / 24.0]); }
    }
    if z1 >= HALF { for [dx, dz] in QUAD { let (x, z) = (dx * 395.0, if dz > 0.0 { 395.0 } else { HALF }); bay.extend([x, OPEN, z]); bay_uv.extend([x / 24.0, z / 24.0]); } } // the open sea past the coast, out to the fog
    for (v, uv, map) in [(&sea, &sea_uv, &sea_tex), (&bay, &bay_uv, &bay_tex)] { if !v.is_empty() { waters.push(mesh(scene, v, water_material(flowing(map, 0.004, 0.006), 0.5), Some(uv), None)); } }
    // the beach the fall lands on: a low hump of sand out from the cliff's foot, wavy at its edge, wet where the sea laps it; a pool of foam where the water hits
    let (mut sand, mut sand_colours, s4) = (vec![], vec![], 4);
    for &cc in &bx {
        if !(low(Some(cc)) && !feet.is_empty()) { continue }
        for i in 0..s4 { for j in 0..s4 {
            let q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].map(|[u, w]| { let (x, z) = (cc.x - 1.0 + (u as f64 * 2.0) / s4 as f64, cc.z - 1.0 + (w as f64 * 2.0) / s4 as f64); [x, sea_y + hump(&feet, x, z), z] });
            if q.iter().all(|p| p[1] < sea_y - 0.2) { continue }
            for m in [0, 2, 1, 0, 3, 2] { sand.extend(q[m]); sand_colours.extend(lerp(lin64(WETSAND), lin64(SAND), ((q[m][1] - sea_y) / 0.5).clamp(0.0, 1.0))); }
        } }
    }
    if !sand.is_empty() { mesh(scene, &sand, Materiau { vcol: true, emissive: super::scene::lin(0x5a4626), ..paint(0xffffff) }, None, Some(&sand_colours)); }

    // the bridges over the torrent: a deck of planks at its banks' level, rope rails on posts along the water; each span its own parts, for the vignette to build apart (a disc cuts it down)
    let mut bridges: Vec<Passerelle> = spans.iter().map(|span| Passerelle { cells: span.iter().map(|c| (c.i, c.j)).collect(), deck: l.decks[&(span[0].i, span[0].j)], parts: Parts::default() }).collect();
    for (b, span) in bridges.iter_mut().zip(&spans) {
        for &cc in span {
            tread(&mut b.parts.blocks, cc.x, b.deck - 0.4, b.deck, cc.z, 2.0, 2.0, span.iter().all(|e| e.i == cc.i), PLANK, cc.i as i32 * 53 + cc.j as i32, Some(5 + (hash(cc.i as i32, cc.j as i32 + 7) * 3.0).floor() as i32)); // boards across the way, laid by hand
            b.parts.solids.push(Solid { x0: cc.x - 1.0, z0: cc.z - 1.0, x1: cc.x + 1.0, z1: cc.z + 1.0, y: b.deck, y0: None });
            for (k, [a, e]) in DIRS.into_iter().enumerate() {
                if !wet(at(cc.i, cc.j, a, e)) { continue }
                let (af, ef) = (a as f64, e as f64);
                let (ex, ez, px, pz) = (cc.x + af, cc.z + ef, -ef, af);
                edging(&mut b.parts.stones, [ex - px, ez - pz], [ex + px, ez + pz], Edging { y: b.deck, h: 0.9, w: 0.14, out: [-af * 0.1, -ef * 0.1], colour: WOOD, seed: cc.i as i32 * 31 + k as i32 });
            }
        }
    }
    parts.solids.extend(bridges.iter().flat_map(|b| b.parts.solids.iter().cloned()));

    // the road's stairs: a flight of pale flagstone steps per column of stair cells
    for (col, lo, hi, up) in &flights {
        let (lo, hi, up) = (*lo as f64, *hi as f64, *up);
        let za = col.iter().map(|c| c.z).fold(f64::INFINITY, f64::min) - 1.0;
        let len = col.len() as f64 * 2.0;
        let n = (hi - lo) * 8.0;
        let (d, x) = (len / n, col[0].x);
        parts.keep.push(if up > 0.0 { [x - 1.0, za - 3.0, x + 1.0, za] } else { [x - 1.0, za + len, x + 1.0, za + len + 3.0] }); // its foot clear
        for k in 0..n as i32 {
            let kf = k as f64;
            let (z, y) = (if up > 0.0 { za + (kf + 0.5) * d } else { za + len - (kf + 0.5) * d }, lo * STOREY + ((kf + 1.0) * (hi - lo) * STOREY) / n);
            tread(&mut parts.blocks, x, lo * STOREY, y, z, d + 0.02, 2.0, false, STAIR, k * 131 + col[0].i as i32, None);
            parts.solids.push(Solid { x0: x - 1.01, z0: if up > 0.0 { z - d / 2.0 } else { za }, x1: x + 1.01, z1: if up > 0.0 { za + len } else { z + d / 2.0 }, y, y0: None }); // each step runs on under the higher ones
        }
    }

    // the hamlet: thatched stone cottages round the well; each one solid up to its eaves, its door's step and its garden clear; the patch's fence of stakes and planks
    let within = |x: f64, z: f64| inside(c.cell_at(x, z));
    for [x, z, ry] in COTTAGES {
        if !within(x, z) { continue }
        let [w, d, h] = if ry.sin().abs() > 0.7 { [HOUSE[1], HOUSE[0], HOUSE[2]] } else { HOUSE }; // shortcut: the solid square to the grid, the cottages turn less than 0.15
        parts.props.push(prop("cottage", x, 0.0, z, 1.0, ry));
        parts.solids.push(Solid { x0: x - w / 2.0, z0: z - d / 2.0, x1: x + w / 2.0, z1: z + d / 2.0, y: floor(x, z) + h, y0: None });
        parts.keep.push([x - w / 2.0 - 1.5, z - d / 2.0 - 1.5, x + w / 2.0 + 1.5, z + d / 2.0 + 1.5]);
    }
    if within(WELL[0], WELL[1]) { parts.props.push(prop("well", WELL[0], 0.0, WELL[1], 1.0, 0.3)); parts.keep.push([WELL[0] - 2.0, WELL[1] - 2.0, WELL[0] + 2.0, WELL[1] + 2.0]); }
    if within(PATCH[0], PATCH[1]) {
        let ([a, b, cx, e], y) = (PATCH, floor(PATCH[0], PATCH[1]));
        parts.props.push(prop("patch", (a + cx) / 2.0, 0.0, (b + e) / 2.0, 1.0, 0.0));
        for [p, q] in [[[a, b], [cx, b]], [[cx, b], [cx, e - 1.6]], [[cx, e], [a, e]], [[a, e], [a, b]]] { edging(&mut parts.stones, p, q, Edging { y, h: 0.8, w: 0.12, out: [0.0, 0.0], colour: WOOD, seed: (p[0] * 7.0 + p[1]) as i32 }); } // a gap for its gate, towards the cottages; hash truncates the seed
        parts.keep.push([a - 0.5, b - 0.5, cx + 0.5, e + 0.5]);
    }
    // the standing stones, in a ring on the meadow, one fallen
    let (mx, mz, mr, mn) = MENHIRS;
    if within(mx, mz) { parts.keep.push([mx - mr - 2.0, mz - mr - 2.0, mx + mr + 2.0, mz + mr + 2.0]); } // the ring kept clear
    if within(mx, mz) { for k in 0..mn {
        let a = (k as f64 / mn as f64) * 6.283 + hash(k, 120) * 0.3;
        let (x, z) = (mx + a.cos() * mr, mz + a.sin() * mr);
        parts.props.push(prop(if k == 3 { "menhirdown" } else { "menhir" }, x, 0.0, z, 0.9 + hash(k, 121) * 0.5, a));
        parts.solids.push(Solid { x0: x - 0.5, z0: z - 0.5, x1: x + 0.5, z1: z + 0.5, y: floor(x, z) + if k == 3 { 0.8 } else { 3.0 }, y0: None });
    } }
    // the giant tree: a trunk 5 m thick, its crown 30 m across; solid to its fork
    let (gx, gz, gh, gr) = GIANT;
    if within(gx, gz) {
        let y = floor(gx, gz);
        hang.push(prop("giant", gx, y - 0.3, gz, gh / 44.0, 0.6));
        parts.solids.push(Solid { x0: gx - 3.2, z0: gz - 3.2, x1: gx + 3.2, z1: gz + 3.2, y: y + gh * 0.5, y0: None }); // its strands, not its roots
        parts.keep.push([gx - 4.0, gz - 4.0, gx + 4.0, gz + 4.0]);
    }
    // the sea's stacks, round the beach: brown pillars of rock standing out of the water
    for &cc in &bx { let (i, j) = (cc.i as i32, cc.j as i32); if low(Some(cc)) && hash(i + 130, j) < 0.05 && (feet.is_empty() || hump(&feet, cc.x, cc.z) < -0.6) { hang.push(prop("seastack", cc.x + (hash(i, j + 131) - 0.5), sea_y - 1.0, cc.z + (hash(i + 131, j) - 0.5), 1.0 + hash(i, j + 132) * 1.2, hash(j, i) * 6.28)); } }

    // past the world's corners the coast goes on: a granite headland out to the fog in front of the plane's straight edge, high by the rampart, lower further out; its top heath and lichen
    let (mut cape, mut cape_colours): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
    let mut quad = |q: [[f64; 3]; 4], colour: u32| { let col = lin64(colour); for m in [0, 1, 2, 0, 2, 3] { cape.extend(q[m]); cape_colours.extend(col); } };
    let front = |x: f64, s: f64| (HALF + 1.5).max(HALF + 4.0 + (noise(x, s + 160.0, 14.0) - 0.5) * 10.0 + 3.0 * (x / 9.0 + s).sin());
    let rise = |x: f64, s: f64| (14.5f64).min(4.0 + 10.0 * (-(x - HALF) / 110.0).exp() + noise(x, s + 161.0, 20.0) * 5.0);
    let back = HALF - 34.0; // its top under the rampart's 15 m by the corner
    if z1 >= HALF { for s in [-1.0f64, 1.0] {
        let si = s as i32;
        let (mut xx, mut k) = (HALF, 0);
        while xx < 395.0 {
            let xi = xx as i32;
            let (za, zb, ha, hb, xa, xb) = (front(xx, s), front(xx + 4.0, s), rise(xx, s), rise(xx + 4.0, s), s * xx, s * (xx + 4.0));
            let ya: Vec<f64> = (0..((ha - OPEN + 1.5) / 2.2).ceil() as usize + 1).map(|r| ha.min(OPEN - 1.5 + r as f64 * 2.2)).collect();
            let yb = |r: usize| hb.min(OPEN - 1.5 + r as f64 * 2.2);
            for r in 0..ya.len() - 1 { let ri = r as i32; quad([[xa, ya[r], za], [xb, yb(r), zb], [xb, yb(r + 1), zb], [xa, ya[r + 1], za]], if r == 0 { WET } else if r == ya.len() - 2 { LICHEN[(hash(xi, ri + 163) * 2.0).floor() as usize] } else { GRANITE[(hash(xi + ri, si + 164) * 3.0).floor() as usize] }); } // its face to the sea, in rows of blocks
            let f = [0.0, 0.12, 0.35, 0.6, 1.0];
            let pt = |x: f64, f: f64| { let z = front(x, s); let y = rise(x, s) + if f > 0.0 && f < 1.0 { noise(x, s + 162.0 + f * 9.0, 8.0) * 3.0 } else { 0.0 }; [s * x, y, z + (back - z) * f] }; // its top in patches: heath, lichen grey where it is bare
            for r in 0..f.len() - 1 { let ri = r as i32; quad([pt(xx, f[r]), pt(xx + 4.0, f[r]), pt(xx + 4.0, f[r + 1]), pt(xx, f[r + 1])], if hash(xi + ri * 7, si + 165) < 0.22 { LICHEN[r % 2] } else { [0x7E8C46, 0x86964A, 0x76863F][(hash(xi, si + ri + 166) * 3.0).floor() as usize] }); }
            quad([[xa, ha, back], [xb, hb, back], [xb, 0.0, back], [xa, 0.0, back]], GRANITE[1]);
            if xx == HALF { quad([[xa, OPEN - 1.5, za], [xa, ha, za], [xa, ha, back], [xa, OPEN - 1.5, back]], GRANITE[0]); } // its end by the world's corner
            if hash(xi, si + 167) < 0.5 { hang.push(prop("boulders", xa + s * 2.0, OPEN - 0.5, za + 1.5 + hash(xi, si + 168) * 2.0, 1.0 + hash(xi, si + 169) * 1.2, hash(xi, si + 170) * 6.28)); }
            if hash(xi, si + 171) < 0.2 { hang.push(prop("granite", xa, ha - 3.5, za - 1.0, 1.0 + hash(xi, si + 172) * 0.6, hash(xi, si + 173) * 6.28)); }
            if k % 6 == (if s > 0.0 { 1 } else { 4 }) { shore.push([xa, za + 0.8, 0.0, 1.0, ha]); }
            xx += 4.0; k += 1;
        }
    } }
    if !cape.is_empty() { rocks.push(mesh(scene, &cape, Materiau { vcol: true, side: DOUBLE, ..paint(0xffffff) }, None, Some(&cape_colours))); } // smoothWorld rounds it and blends its colours
    // off the coast: granite islets out to the horizon, heaps of blocks awash between them; a few in the sea's cells too, clear of the cliff
    if z1 >= HALF { for k in 0..44 { let (far, big) = (hash(k, 134), k < 14); hang.push(prop(if big { "granitestack" } else { "boulders" }, (hash(k, 133) - 0.5) * 380.0, OPEN - 0.6, HALF + 8.0 + far * far * 170.0, if big { 0.6 + hash(k, 135) * 0.9 } else { 1.4 + hash(k, 135) * 2.2 }, hash(k, 136) * 6.28)); } }
    for &cc in &bx {
        let (i, j) = (cc.i as i32, cc.j as i32);
        if ocean(Some(cc)) && hash(i + 150, j) < 0.025 && DIRS.iter().all(|&[a, b]| [1, 2].iter().all(|&r| { let n = c.at(i + a * r, j + b * r); n.is_none() || ocean(n) })) { hang.push(prop("granitestack", cc.x, OPEN - 0.6, cc.z, 0.5 + hash(i, j + 151) * 0.4, hash(j, i + 151) * 6.28)); }
    }
    let _ = breakers; // shortcut: kit.spray's motes where the waves break, THREE.Points as at the fall's foot: not in the Rust scene
    // walls of water breaking on the cliffs: spots along the coast at least 90 m apart
    let surf = shore.iter().enumerate().filter(|(k, _)| hash(*k as i32, 174) < 0.5).fold(vec![], |mut kept: Vec<[f64; 5]>, (_, p)| { if kept.iter().all(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > 90.0) { kept.push(*p); } kept });
    let waves = (!surf.is_empty()).then_some(surf); // shortcut: kit.surf's crests (a mesh of its own attributes: spot, wave, local, face, tint, nrm) and burst (THREE.Points) are not built here; dangers/ draws and pushes the waves from these spots
    // the torrent springs out of a granite tor at its head
    let head = bx.iter().filter(|c| c.ty == "torrent").fold(None, |m: Option<&&Case>, c| if m.is_none_or(|m| c.z > m.z) { Some(c) } else { m });
    if let Some(h) = head { hang.push(prop("granite", h.x, top(Some(h)) - 2.0, h.z + 2.5, 0.8, 0.4)); }
    // the coastal path's rope fence along the cliff's edge, on posts; one run per height of ground
    let edge_at = |x: f64| { let z = shore_z(x) - FENCE; let cc = c.cell_at(x, z); (inside(cc) && cc.is_some_and(|cc| ["ground", "path", "stairs"].contains(&cc.ty) && DIRS.iter().all(|&[a, b]| !ocean(at(cc.i, cc.j, a, b)) || shore_z(x) - z > 2.4))).then(|| [x, z, floor(x, z)]) };
    let mut runs: Vec<(f64, Vec<[[f64; 2]; 2]>)> = vec![];
    let mut x = x0;
    while x < x1 - 2.4 {
        if let (Some(p), Some(q)) = (edge_at(x), edge_at(x + 2.4)) { if (p[2] - q[2]).abs() < 0.05 {
            let seg = [[p[0], p[1]], [q[0], q[1]]];
            match runs.iter_mut().find(|r| r.0 == p[2]) { Some(r) => r.1.push(seg), None => runs.push((p[2], vec![seg])) }
        } }
        x += 2.4;
    }
    for (y, segments) in &runs { fence(scene, &mut hang, segments, *y); }
    // the props: on the meadows, tufts, flowers, shrubs, a birch or a fir now and then, pink boulders; in the woods, round firs and birches close together; pebbles on the road
    let soil = |x: f64, z: f64| -> &'static str {
        let cc = c.cell_at(x, z);
        let d = shore_z(x) - z;
        if !inside(cc) || wet(cc) || low(cc) || ocean(cc) || cc.is_some_and(|c| ["bridge", "ridge", "rampart", "passage"].contains(&c.ty)) { "" } // no rule: nothing grows
        else if road(cc) || (d > PATH[0] - 0.4 && d < PATH[1] + 0.4) { "path" } else if d < 16.0 { "heath" } else if woody(cc) { "wood" } else { "grass" }
    };
    let rules: Rules = &[
        ("grass", &[("dry", 0.05, 0.0), ("flowers", 0.012, 0.0), ("shrub", 0.004, 1.0), ("pine", 0.0025, 1.2), ("birch", 0.0015, 1.2), ("pinkrock", 0.002, 1.3), ("clod", 0.004, 0.8)]),
        ("wood", &[("pine", 0.06, 1.3), ("birch", 0.025, 1.2), ("shrub", 0.02, 1.0), ("dry", 0.03, 0.0), ("clod", 0.01, 0.8)]),
        ("path", &[("pebble", 0.01, 0.0), ("dry", 0.004, 0.0)]),
        ("heath", &[("dry", 0.05, 0.0), ("bracken", 0.03, 0.6), ("rush", 0.012, 0.8), ("flowers", 0.004, 0.0), ("shrub", 0.004, 1.0), ("ivyrock", 0.0012, 2.4), ("pinkrock", 0.002, 1.3)]), // the coast's heath, from the photos: rusty bracken, rushes, gorse, a rock drowned in ivy
    ];
    scatter(&mut parts.props, soil, rules, x0, z0, x1, z1, 0.5);
    let keep = parts.keep.clone();
    let out = |name: &str, x: f64, z: f64| keep.iter().any(|b| x > b[0] && x < b[2] && z > b[1] && z < b[3]) || (x - gx).hypot(z - gz) < if ["dry", "flowers", "clod", "pebble"].contains(&name) { 3.5 } else { gr * 0.8 };
    parts.props.retain(|p| within(p.x, p.z) && (["cottage", "well", "patch", "menhir", "menhirdown"].contains(&p.name) || !out(p.name, p.x, p.z))); // nothing grows in a house, the well, the patch, at a stair's foot; only tufts under the giant's crown
    let climb = climbs(c, &mut parts, &bx, |c| c.ty == "ground" || woody(Some(c)), |c| top(Some(c)), 0x7A5A3E, 0x5A3E2A); // the side stairs, clear of what grows
    let clear = |x: f64, z: f64| climb.clear(x, z) && !c.items.iter().any(|&(a, b)| (x - a).hypot(z - b) < 1.6); // a bonus's spot left bare, the islet's first
    parts.props.retain(|p| clear(p.x, p.z) && !rims.cut(p.x, p.z));
    for p in parts.props.iter_mut() { p.y = floor(p.x, p.z); }
    parts.props.extend(hang.into_iter().filter(|p| clear(p.x, p.z) && (p.name != "clod" || !rims.cut(p.x, p.z))));
    parts.props.extend(climb.props.iter().cloned());
    for &n in &waters { (scene.objets[n].cast, scene.objets[n].recv) = (false, false); }
    let flood = water.iter().position(|w| w.0 == "torrent").map(|k| waters[k]); // flood: the torrent's own water, for its flood (vignette.js)
    drop(rims); // its closures borrow l
    Campagne { parts, bridges, waves, waters, flood, rocks, lieu: l, feet }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fabrique::batir::tests::{census, proche};
    use crate::fabrique::maison::tests::compare;
    use serde_json::{json, Value};

    #[test]
    fn campagne_comme_le_js() {
        // campagne.js over the game's box, against temoins/campagne.json (outils/exporter-campagne.mjs): the lists, every mesh and its material, the bridges, floor and shore, kit.build of the parts
        let j: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/campagne.json")).unwrap()).unwrap();
        let (c, mut s, mut at) = (Carte::new(), Scene::default(), Atelier::new());
        let (x0, z0, x1, z1) = (-165.0, 55.0, 165.0, 165.0);
        let v = campagne(&mut s, &mut at, &c, x0, z0, x1, z1);
        compare(&j, &s, &v.parts);
        for (n, (o, e)) in s.objets.iter().zip(j["meshes"].as_array().unwrap()).enumerate() { // what compare's four keys leave out
            let m = &o.mats[0];
            let w = &e["more"][0];
            let got = json!({ "rough": m.rough, "emissive": m.emissive, "side": m.side, "vcol": m.vcol, "flow": m.map.as_ref().is_some_and(|t| t.flow.is_some()) });
            let want = json!({ "rough": w["rough"], "emissive": w["emissive"], "side": w["side"], "vcol": w["vcol"], "flow": w["flow"] });
            assert!(proche(&got, &want), "mesh {n} matériau : {got}\n≠ {want}");
            if let Some(u) = w["uniforms"].as_object() {
                let mine = m.uniforms.as_ref().expect("uniforms");
                let (mut a, mut b): (Vec<&String>, Vec<&String>) = (mine.keys().collect(), u.keys().collect());
                a.sort(); b.sort();
                assert_eq!(a, b, "mesh {n} : les uniforms");
                for (k, x) in u { if k != "map" && k != "vxClouds" { assert!(proche(&mine[k], x), "mesh {n} uniform {k} : {} ≠ {x}", mine[k]); } }
            }
            if let Some(g) = w["sol"].as_object() {
                let so = m.sol.as_ref().expect("sol");
                let sum = so.data.iter().enumerate().fold(0u64, |t, (i, v)| t + *v as u64 * ((i % 7) + 1) as u64);
                let got = json!({ "w": so.w, "h": so.h, "x0": so.x0, "z0": so.z0, "ppm": so.ppm, "sum": sum, "rosettes": so.rosettes });
                assert!(proche(&got, &json!(g)), "mesh {n} : le sol {got} ≠ {}", json!(g));
            }
        }
        assert_eq!((json!(v.waters), json!(v.flood), json!(v.rocks)), (j["waters"].clone(), j["flood"].clone(), j["rocks"].clone()));
        assert!(proche(&json!(v.waves), &j["waves"]), "waves {:?}", v.waves);
        let bs = j["bridges"].as_array().unwrap();
        assert_eq!(v.bridges.len(), bs.len());
        for (b, w) in v.bridges.iter().zip(bs) {
            assert_eq!(json!(b.cells), w["cells"]);
            assert_eq!(b.deck, w["deck"].as_f64().unwrap());
            compare(w, &Scene::default(), &b.parts);
        }
        let grid = |s: f64, f: &dyn Fn(f64, f64) -> f64| { let mut v = vec![]; let mut z = z0; while z < z1 { let mut x = x0; while x < x1 { v.push(f(x, z)); x += s; } z += s; } json!(v) };
        assert!(proche(&grid(0.7, &|x, z| v.floor(x, z)), &j["floor"]), "floor");
        assert!(proche(&grid(1.3, &|x, z| v.shore(x, z)), &j["shore"]), "shore");
        // kit.build of the parts: every instanced mesh
        let mut b = Scene::default();
        crate::fabrique::batir::build(&mut b, &mut at, &v.parts);
        let want = j["build"].as_array().unwrap();
        for (n, (o, w)) in b.objets.iter().zip(want).enumerate() {
            let c = census(o);
            assert!(proche(&c, &w["c"]), "build {n}: {c}\n≠ {}", w["c"]);
            let col = o.inst_col.as_ref().map(|v| v.concat().iter().enumerate().fold(0.0, |s, (i, v)| s + *v as f64 * ((i % 7) + 1) as f64));
            assert!(proche(&json!(col), &w["col"]), "build {n} couleurs {col:?} ≠ {}", w["col"]);
            assert_eq!(o.cat, w["cat"].as_str().unwrap(), "build {n}");
        }
        assert_eq!(b.objets.len(), want.len());
    }
}
