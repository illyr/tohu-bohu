// froid.js: a corner of the cold at the final level of detail. carte.js's cells, each at its level (3 m): soft snow in pale facets, brown-violet cliffs capped with
// snow and icicles, dark stone pillars at their feet; the frozen river laid as pack ice, slippery, sunk under its banks, its plates cracked, holes of deadly navy water;
// the road's stairs, a military camp across it at the top; against the centre only, brown earth, the pink trail and the striped trees; a giant snowman, 30 m, on the high plateau.
use super::batir::Atelier;
use super::carte::{hash, noise, shade, Carte, Case, STOREY};
use super::formes::{translation, Forme};
use super::kit::{edging, place, scatter, Edging, Parts, Prop, Rules, Solid};
use super::relief::{climbs, crag_tone, tones, tread, upward, Rims, DIRS};
use super::roche::{cliff_rows, cragged, cspans, massif, COLS, FROID};
use super::scene::{lin64, paint, Materiau, Objet, Scene, DOUBLE};
use super::sol::{sol, GROUND};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::rc::Rc;

const VOID: u32 = 0x1B1F33;
const DECK: u32 = 0x7A6458;
const STEEL: u32 = 0x353A78;
const CLIFF: [u32; 6] = [0x5E4A52, 0x6E5458, 0x7A5E5A, 0x86686A, 0x8E7068, 0x987A72];
const ICE: [u32; 3] = [0xA6D2E6, 0x94C6DE, 0xBCE0EE];
const SNOW: u32 = 0xF2F5FA;
const STAIR: u32 = 0xA8A4B4;
const CONCRETE: u32 = 0x8C939E;
const QUAD: [[f64; 2]; 6] = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [1.0, -1.0]];
const SINK: f64 = 0.5; // the pack ice under its banks
const DEEP: f64 = 1.8; // its plates' thickness, seen at the holes
const GAP: f64 = 200.0; // the crevasse's depth
const STRATA: [u32; 6] = [0xBCE0EE, 0x94C6DE, 0xE4F2F8, 0x7FB2D2, 0xA6D2E6, 0x6A9CC4]; // the crevasse's walls: layers of old ice, dark further down (ABYSS)
const ABYSS: u32 = 0x070916;
const HOLES: [[f64; 3]; 4] = [[21.5, -78.0, 3.4], [25.0, -97.0, 2.4], [44.0, -137.5, 2.6], [-50.0, -130.0, 3.6]]; // the open water, deadly: two in the vignette, one up the river, one in the lake
const GIANT: [f64; 3] = [14.0, -134.0, 15.5]; // the landmark (x, z, s): the snowman 30 m high on the high plateau, looking down the north street at the town
const TRAIL: [[f64; 2]; 6] = [[0.0, -60.0], [4.0, -62.5], [9.0, -61.0], [13.0, -63.5], [18.0, -61.5], [23.0, -62.0]]; // the pink trail's branch off the road, east to the ice
const EDGE: f64 = -159.0; // the world's edge, past the last walkable cells
const CAMP: [[f64; 4]; 4] = [[5.5, -100.9, 12.5, -95.5], [12.4, -94.6, 15.6, -91.4], [-4.6, -92.6, -3.4, -91.4], [3.4, -92.6, 4.6, -91.4]];

fn hf(a: f64, b: f64) -> f64 { hash(a as i32, b as i32) } // hash on JS numbers: Math.imul truncates them
fn ty(c: Option<&Case>) -> &str { c.map_or("", |c| c.ty) }
fn frozen(c: Option<&Case>) -> bool { matches!(ty(c), "ice" | "icelake") }
pub fn open(c: &Carte, x: f64, z: f64) -> bool { frozen(c.cell_at(x, z)) && HOLES.iter().any(|&[hx, hz, r]| (x - hx).hypot((z - hz) * 0.7) < r + (noise(x, z, 1.5) - 0.5) * 1.6) }
fn border(x: f64, z: f64) -> bool { z > -66.0 + noise(x, z, 6.0) * 5.0 } // the brown earth, against the centre
fn on_trail(x: f64, z: f64) -> bool {
    TRAIL.windows(2).any(|w| {
        let ([ax, az], [bx, bz]) = (w[0], w[1]);
        let (dx, dz) = (bx - ax, bz - az);
        let t = (((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
        (x - ax - dx * t).hypot(z - az - dz * t) < 1.2 + (noise(x, z, 2.0) - 0.5) * 0.8
    })
}
fn road(c: Option<&Case>) -> bool { matches!(ty(c), "path" | "stairs") }
fn low(c: Option<&Case>) -> bool { matches!(ty(c), "void" | "bridge") } // the crevasse: its floor far down, the bridge's deck spans over it
fn lips(kind: &str) -> [[f64; 3]; 5] { // the lips rolled over the cliffs, in the ground they top: snow, powder, the trodden track
    let g = |k: &str| GROUND.iter().find(|(n, _)| *n == k).unwrap().1;
    match kind { "powder" => tones(g("powder"), [0xDEE6F2, 0xC8D2E4, 0xAEBAD0]), "mud" | "trail" => tones(g("mud"), [0x5E4440, 0x4E3836, 0x3E2C2C]), _ => tones(g("snow"), [0xD8E0EE, 0xC2CCDE, 0xA8B4CC]) }
}
// a mesh of triangles (and colours), its normals the faces', casting and taking shadows; its index in the scene
fn mesh(scene: &mut Scene, pos: &[f64], mat: Materiau, col: Option<&[f64]>) -> usize {
    let f3 = |v: &[f64]| v.chunks(3).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect();
    let mut g = Forme { pos: f3(pos), col: col.map_or(vec![], f3), ..Default::default() };
    g.compute_vertex_normals();
    let o = scene.add(Objet::mesh(Rc::new(g), Rc::new(mat)));
    (o.cast, o.recv) = (true, true);
    scene.objets.len() - 1
}

/// what froid() returns: the parts, which meshes are rock (smoothWorld rounds them and blends their colours), and the ground's floor, kind, open water and pack ice
pub struct Froid<'a> {
    pub parts: Parts, pub rocks: Vec<usize>,
    c: &'a Carte, b: [f64; 4], lake: f64, deck_y: f64, foot: HashMap<(usize, usize), i32>,
}
impl Froid<'_> {
    fn inside(&self, c: Option<&Case>) -> bool { c.is_some_and(|c| c.zone == "froid" && c.x > self.b[0] && c.x < self.b[2] && c.z > self.b[1] && c.z < self.b[3]) }
    // a massif of cliffs over any eye, as the desert's, its gullies and ledges under snow (the ridges to the other territories keep their level)
    fn massif(&self, x: f64, z: f64) -> f64 {
        let (u, base, crest) = (EDGE - z, self.top(self.c.cell_at(x.clamp(-157.0, 157.0), EDGE + 1.0)), 30.0 + noise(x, z, 18.0) * 9.0 + noise(x, z + 9.0, 5.0) * 3.0);
        massif(u, x, base, crest)
    }
    fn top(&self, c: Option<&Case>) -> f64 {
        if !self.inside(c) { return 0.0 }
        let c = c.unwrap();
        if c.z < EDGE { self.massif(c.x, c.z) } else if frozen(Some(c)) { (if c.ty == "icelake" { self.lake } else { c.level as f64 }) * STOREY - SINK } else if low(Some(c)) { c.level as f64 * STOREY - GAP } else { (if c.ty == "stairs" { self.foot[&(c.i, c.j)] } else { c.level }) as f64 * STOREY }
    }
    pub fn floor(&self, x: f64, z: f64) -> f64 { let c = self.c.cell_at(x, z); if ty(c) == "bridge" && self.inside(c) { self.deck_y } else { self.top(c) } }
    // the ground's kind: the kinds' edges made wavy
    pub fn kind(&self, x: f64, z: f64) -> &'static str {
        if frozen(self.c.cell_at(x, z)) { return "floe" }
        let (wx, wz) = (x + (noise(x, z, 3.0) - 0.5) * 2.4, z + (noise(z + 40.0, x, 3.0) - 0.5) * 2.4);
        let c = self.c.cell_at(wx, wz);
        if border(wx, wz) { return if road(c) || on_trail(x, z) { "trail" } else { "mud" } }
        if road(c) || matches!(ty(c), "rockc" | "passage") { "mud" } else if ty(c) == "snowhigh" { "powder" } else { self.c.spill(x, z).unwrap_or("snow") } // the road and the passage a trodden track, the outcrops bare, the high plateau deep in powder
    }
    pub fn open(&self, x: f64, z: f64) -> bool { open(self.c, x, z) }
    pub fn floe(&self, x: f64, z: f64) -> bool { frozen(self.c.cell_at(x, z)) && !open(self.c, x, z) }
}

pub fn froid<'a>(scene: &mut Scene, _at: &mut Atelier, c: &'a Carte, x0: f64, z0: f64, x1: f64, z1: f64) -> Froid<'a> {
    let bx: Vec<&Case> = c.cells.iter().filter(|n| n.zone == "froid" && n.x > x0 && n.x < x1 && n.z > z0 && n.z < z1).collect();
    let mut parts = Parts::default();
    let lake = bx.iter().filter(|c| c.ty == "icelake").map(|c| c.level as f64).fold(f64::INFINITY, f64::min); // the frozen lake all at one level, its banks rising around it
    // the road's stairs: a column of stair cells per flight, from its low level to its high one, down to the centre's street where the road leaves it; a stair cell lies at its flight's foot
    let mut st: Vec<&Case> = bx.iter().copied().filter(|c| c.ty == "stairs").collect();
    st.sort_by_key(|c| (c.i, c.j));
    let mut cols: Vec<Vec<&Case>> = vec![];
    for s in st { match cols.last_mut() { Some(col) if col.last().is_some_and(|p| p.i == s.i && p.j + 1 == s.j) => col.push(s), _ => cols.push(vec![s]) } } // shortcut: flights along z only, the north road
    let flights: Vec<(Vec<&Case>, i32, i32, f64)> = cols.into_iter().map(|col| {
        let (h, t) = (col[0], *col.last().unwrap());
        let run: Vec<&Case> = std::iter::once(c.at(h.i as i32, h.j as i32 - 1)).chain(col.iter().map(|c| Some(*c))).chain([c.at(h.i as i32, t.j as i32 + 1)]).flatten()
            .filter(|n| col.iter().any(|c| (c.i, c.j) == (n.i, n.j)) || n.zone == "centre").collect();
        let (lo, hi) = (run.iter().map(|c| c.level).min().unwrap(), run.iter().map(|c| c.level).max().unwrap());
        let up = if run.iter().find(|c| c.level == hi).unwrap().z > run.iter().find(|c| c.level == lo).unwrap().z { 1.0 } else { -1.0 };
        (col, lo, hi, up)
    }).collect();
    let foot: HashMap<(usize, usize), i32> = flights.iter().flat_map(|(col, lo, _, _)| col.iter().map(move |c| ((c.i, c.j), *lo))).collect();
    let span: Vec<&Case> = bx.iter().copied().filter(|c| c.ty == "bridge").collect();
    let deck_y = span.iter().map(|c| c.level as f64).fold(f64::INFINITY, f64::min) * STOREY; // shortcut: one deck for all the box's bridge cells, the cold has a single bridge; a flood per span if a second comes
    let mut g = Froid { parts: Parts::default(), rocks: vec![], c, b: [x0, z0, x1, z1], lake, deck_y, foot };
    let gr = &g;
    let mut rims = Rims::new(c, |n| gr.inside(n), |n| gr.top(Some(n)), |x, z| gr.floor(x, z), 1.0); // the rims rounded, a lip of snow rolled over them (user's reference, 2026-11-30)

    // the ground: a quad per cell at its level, drawn by the kit's shader
    let (mut ground, mut floe, mut edges, mut edge_colours, mut cliff, mut colours, mut chasm, mut chasm_colours, mut hang): (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, Vec<Prop>) = Default::default();
    for &n in &bx { if !frozen(Some(n)) && !low(Some(n)) && n.z > EDGE { let y = gr.top(Some(n)); for [dx, dz] in QUAD { ground.extend(rims.shift(n.x + dx, y, n.z + dz, y)); } } }
    // the pack ice: a quad a metre, its inner corners shaken so the plates' edges zigzag; none over open water, a blue face down into it
    let is_ice = |x: f64, z: f64| { let n = c.cell_at(x, z); gr.inside(n) && frozen(n) };
    let corner = |x: f64, z: f64| -> [f64; 2] { if [[-0.5, -0.5], [0.5, -0.5], [-0.5, 0.5], [0.5, 0.5]].iter().all(|[a, b]| is_ice(x + a, z + b)) { [x + (hf(x * 3.0 + 500.0, z * 3.0) - 0.5) * 0.45, z + (hf(z * 3.0, x * 3.0 + 501.0) - 0.5) * 0.45] } else { [x, z] } };
    let (rim_c, blue) = (lin64(0xE4F4FA), lin64(0x4E8EC0));
    for &n in &bx { if !frozen(Some(n)) { continue } for sx in [n.x - 1.0, n.x] { for sz in [n.z - 1.0, n.z] {
        if open(c, sx + 0.5, sz + 0.5) { continue }
        let y = gr.top(Some(n));
        let [a, b, d, e] = [[sx, sz], [sx, sz + 1.0], [sx + 1.0, sz + 1.0], [sx + 1.0, sz]].map(|[x, z]| corner(x, z));
        for [x, z] in [a, b, d, a, d, e] { floe.extend([x, y, z]); }
        for ([p, q], [ox, oz]) in [([a, b], [-1.0, 0.0]), ([b, d], [0.0, 1.0]), ([d, e], [1.0, 0.0]), ([e, a], [0.0, -1.0])] {
            if !open(c, sx + 0.5 + ox, sz + 0.5 + oz) { continue }
            for ([x, z], dy) in [(p, 0.0), (q, 0.0), (q, DEEP), (p, 0.0), (q, DEEP), (p, DEEP)] { edges.extend([x, y - dy, z]); edge_colours.extend(if dy != 0.0 { blue } else { rim_c }); }
        }
    } } }
    // the cliffs: a wall wherever a cell stands over its neighbour, in kit.crag rock (ledges, buttresses, cracks), brown-violet, lighter up top; a lip of snow over each, icicles under it,
    // dark pillars at its foot; the pack ice's banks and falls in ice
    for &cc in &bx { for (k, [a, b]) in DIRS.into_iter().enumerate() {
        let (n, y1) = (c.at(cc.i as i32 + a, cc.j as i32 + b), gr.top(Some(cc)));
        let tn = gr.top(n);
        if y1 - tn < 0.05 || (low(Some(cc)) && low(n)) || cc.z < EDGE || n.is_some_and(|n| n.z < EDGE) { continue } // the massif makes its own
        let y0 = tn - if gr.inside(n) && frozen(n) { DEEP } else { 0.0 }; // down under the pack ice, for the holes along a bank
        let (af, bf) = (a as f64, b as f64);
        let (ex, ez, px, pz, s) = (cc.x + af, cc.z + bf, -bf, af, cc.i as i32 * 4 + k as i32 + cc.j as i32 * 7919);
        let rock = !frozen(Some(cc)) && y1 - tn > 1.0;
        let gap = low(n) && !low(Some(cc)); // a crevasse wall: strata at fixed heights, so they run on from one wall to the next
        let band = |y: f64| (y / 2.5).floor() as i64;
        let lipped = rock && !road(n) && ty(n) != "bridge";
        let l = if lipped { 0.55f64.min((y1 - y0) * 0.45) } else { 0.0 };
        let mut ys = cliff_rows(y0, y1, l);
        let last = ys.len() - 1;
        let tame = match ty(n) { "stairs" => 0.0, "passage" => 0.3, _ => 1.0 };
        let st = |e: i32| { let m = c.at(cc.i as i32 - b * e, cc.j as i32 + a * e); let mn = m.and_then(|m| c.at(m.i as i32 + a, m.j as i32 + b)); mn.is_some() && (gr.top(m) - y1).abs() < 0.05 && (gr.top(mn) - tn).abs() < 0.05 };
        let ends = [st(-1), st(1)];
        ys[last] -= l * 0.8; // the rock tucked under the lip
        let lean = |r: usize| if gap { ((y1 - ys[r]) / (y1 - y0)) * 0.9 } else { 0.0 }; // a crevasse's ribs reach further in down below
        let rims_r = &rims;
        let v = |u: f64, r: usize| -> [f64; 3] { // kit.crag's rock, none at a corner where the wall turns, nor into the steps; the corners rounded
            let w = u * 2.0 - 1.0;
            let (x, z) = (ex + px * w, ez + pz * w);
            let o = if (u == 0.0 && !ends[0]) || (u == 1.0 && !ends[1]) { 0.0 } else { (cragged(x, ys[r], z, af, bf, y1, &FROID) + lean(r)) * tame };
            let p = rims_r.shift(x, ys[r], z, y1);
            [p[0] + af * o, p[1], p[2] + bf * o]
        };
        for r in 0..ys.len() - 1 { for [u0, u1] in cspans() {
            let q = [v(u0, r), v(u1, r), v(u1, r + 1), v(u0, r + 1)];
            let h = hf((s + r as i32) as f64, u0 * 2.0 + 5.0);
            let col = if gap {
                let (sc, ab, t) = (lin64(STRATA[band(ys[r]).rem_euclid(6) as usize]), lin64(ABYSS), (1f64.min((y1 - ys[r + 1]) / 6.0)).powf(0.5));
                let f = 1.0 + (h - 0.5) * 0.08;
                [0, 1, 2].map(|i| (sc[i] + (ab[i] - sc[i]) * t) * f)
            } else { lin64(if rock { CLIFF[(h * 3.0).floor() as usize + if r == ys.len() - 2 { 3 } else { 0 }] } else { ICE[(h * 3.0).floor() as usize] }) };
            let col = crag_tone(col, &q, af, bf, &FROID);
            for m in [0, 2, 1, 0, 3, 2] { if gap { chasm.extend(q[m]); chasm_colours.extend(col); } else { cliff.extend(q[m]); colours.extend(col); } }
        } }
        let rim = |u: f64| { let mut q = v(u, last); q[1] = y1; q };
        if !frozen(Some(cc)) { for [u0, u1] in cspans() { upward(&mut ground, [ex, y1, ez], rim(u0), rim(u1)); } } // the rock's top, ground over it
        if gr.inside(n) && !low(n) && !frozen(n) && !matches!(ty(n), "bridge" | "stairs") && n.unwrap().z > EDGE { // a metre in under this cell: no slot at a rounded corner's foot
            let (lo, hi, lz, hz) = ((ex - px - af).min(ex + px), (ex - px - af).max(ex + px), (ez - pz - bf).min(ez + pz), (ez - pz - bf).max(ez + pz));
            for [x, z] in [[lo, lz], [lo, hz], [hi, hz], [lo, lz], [hi, hz], [hi, lz]] { ground.extend([x, y0, z]); }
        }
        if !rock || road(n) || ty(n) == "bridge" { continue } // the steps hide the wall at a flight's head, a lip would bar the bridge
        let under = gr.kind(ex - af * 0.5, ez - bf * 0.5);
        let rp: Vec<[f64; 3]> = COLS.iter().map(|&u| rim(u)).collect(); // roll asks rim at COLS only: taken before, as roll borrows the rims mutably
        rims.roll(|u| rp[COLS.iter().position(|&w| w == u).unwrap()], ex, ez, af, bf, px, pz, y1, l, &lips(under)); // the lip, rolled over the edge
        if hash(s, 9) < 0.55 { hang.push(Prop { name: "icicle", x: ex + af * 0.72 + px * (hash(s, 10) - 0.5) * 1.4, y: y1 - 0.12, z: ez + bf * 0.72 + pz * (hash(s, 10) - 0.5) * 1.4, s: 0.8 + hash(s, 11) * 0.7, ry: hash(s, 12) * 6.283 }); }
        if hash(s, 13) < 0.35 && gr.inside(n) && !frozen(n) && !low(n) && !road(n) && !road(Some(cc)) && ty(n) != "passage" {
            let (x, z, k) = (ex + af * 0.9 + px * (hash(s, 14) - 0.5) * 1.2, ez + bf * 0.9 + pz * (hash(s, 14) - 0.5) * 1.2, 0.8 + hash(s, 15) * 0.7);
            parts.props.push(Prop { name: "pillar", x, y: 0.0, z, s: k, ry: hash(s, 16) * 6.283 });
            parts.solids.push(Solid { x0: x - 0.4 * k, z0: z - 0.4 * k, x1: x + 0.4 * k, z1: z + 0.4 * k, y: tn + 2.4 * k, y0: None }); // a stone one stands on, never walks through
        }
    } }
    let mut rocks = vec![];
    let gm = Materiau { flat: false, sol: Some(Rc::new(sol(|x, z| gr.kind(x, z), x0 - 1.0, z0 - 1.0, x1 + 1.0, z1 + 1.0, 4.0))), ..paint(0xffffff) };
    mesh(scene, &ground, gm.clone(), None);
    mesh(scene, &floe, Materiau { rough: 0.35, ..gm }, None); // the pack ice, glossier; its kinds the ground's (the JS paints them twice, alike)
    let vcol = || Materiau { vcol: true, ..paint(0xffffff) };
    rocks.push(mesh(scene, &cliff, vcol(), Some(&colours)));
    rims.lips(scene, |_| {});
    // shortcut: the crevasse's and pit's flat fog (the fog by the distance across only, the JS's onBeforeCompile) is only marked (own_fog), as monde.bin has no field for it; carry it when monde/ draws the crevasse
    if !chasm.is_empty() { rocks.push(mesh(scene, &chasm, Materiau { own_fog: true, ..vcol() }, Some(&chasm_colours))); }
    rocks.push(mesh(scene, &edges, Materiau { side: DOUBLE, ..vcol() }, Some(&edge_colours)));
    if z0 < EDGE { // the massif: banded rock where steep, snow on the ledges, in the gullies and on the crest
        let (mut pos, mut col, bands, gs) = (vec![], vec![], [1, 3, 0, 4, 2, 5], 2.0); // facets of 2 m, as big as the cells'
        let mut z = EDGE;
        while z > EDGE - 44.0 {
            let mut x = x0 - 40.0;
            while x < x1 + 40.0 {
                for tri in [[[0.0, 0.0], [1.0, -1.0], [0.0, -1.0]], [[0.0, 0.0], [1.0, 0.0], [1.0, -1.0]]] {
                    let p = tri.map(|[a, b]| [x + a * gs, gr.massif(x + a * gs, z + b * gs), z + b * gs]);
                    let ys = p.map(|v| v[1]);
                    let y = (ys[0] + ys[1] + ys[2]) / 3.0;
                    let steep = ys.iter().copied().fold(f64::MIN, f64::max) - ys.iter().copied().fold(f64::MAX, f64::min) > 1.4;
                    let colour = lin64(if steep { shade(CLIFF[bands[((y / 3.0).floor() as i64 % 6) as usize]], (hf(x, z) - 0.5) * 0.06) } else { shade(SNOW, -hf(x, z + 1.0) * 0.05) });
                    for v in p { pos.extend(v); col.extend(colour); }
                }
                x += gs;
            }
            z -= gs;
        }
        rocks.push(mesh(scene, &pos, vcol(), Some(&col)));
    }
    let mut other = vec![]; // the box's cells of the other territories: vignette.js's plain plane, which leaves the box to the cold so the crevasse can go down
    for n in &c.cells { if n.zone != "froid" && n.x > x0 && n.x < x1 && n.z > z0 && n.z < z1 { for [dx, dz] in QUAD { other.extend([n.x + dx, -0.03, n.z + dz]); } } }
    if !other.is_empty() { mesh(scene, &other, paint(0xE2E9F2), None); }
    let mut pit = vec![]; // the crevasse's floor, black, deadly
    for &n in &bx { if low(Some(n)) { let y = gr.top(Some(n)); for [dx, dz] in QUAD { pit.extend([n.x + dx, y, n.z + dz]); } } }
    if !pit.is_empty() { mesh(scene, &pit, Materiau { own_fog: true, ..paint(VOID) }, None); }
    for [hx, hz, r] in HOLES { // the water in the holes: deep navy, a darker bed under it
        let (y, w) = (gr.floor(hx, hz) - 0.75, 2.0 * r + 6.0);
        if !gr.inside(c.cell_at(hx, hz)) { continue }
        for (dy, m) in [(0.0, Materiau { flat: false, rough: 0.12, transparent: true, opacity: 0.82, ..paint(0x22308E) }), (-1.1, paint(0x0E1236))] {
            let o = scene.add(Objet::mesh(Rc::new(Forme::plane(w, w * 1.4, 1, 1).rotate_x(-PI / 2.0)), Rc::new(m)));
            (o.matrix, o.recv) = (translation(hx, y + dy, hz), true);
        }
    }

    // the bridge over the crevasse: a deck of planks at its lower bank, steel rails along the void
    if !span.is_empty() {
        for n in &span { // a deck per cell: a box round them all would lie on the banks where the crack bends
            tread(&mut parts.blocks, n.x, deck_y - 0.6, deck_y, n.z, 2.0, 2.0, span.iter().all(|e| e.i == n.i), DECK, n.i as i32 * 53 + n.j as i32, Some(5 + (hash(n.i as i32, n.j as i32 + 7) * 3.0).floor() as i32)); // boards across the way, laid by hand
            parts.solids.push(Solid { x0: n.x - 1.0, z0: n.z - 1.0, x1: n.x + 1.0, z1: n.z + 1.0, y: deck_y, y0: None });
        }
        for n in &span { for (k, [a, b]) in DIRS.into_iter().enumerate() {
            if ty(c.at(n.i as i32 + a, n.j as i32 + b)) != "void" { continue }
            let (af, bf) = (a as f64, b as f64);
            let (ex, ez, px, pz) = (n.x + af, n.z + bf, -bf, af);
            edging(&mut parts.stones, [ex - px, ez - pz], [ex + px, ez + pz], Edging { y: deck_y, h: 0.9, w: 0.16, out: [-af * 0.1, -bf * 0.1], colour: STEEL, seed: n.i as i32 * 31 + k as i32 });
        } }
    }

    // the road's stairs: a flight of grey stone steps per column of stair cells
    for (col, lo, hi, up) in &flights {
        let (za, len, n, x) = (col.iter().map(|c| c.z).fold(f64::INFINITY, f64::min) - 1.0, col.len() as f64 * 2.0, (hi - lo) * 8, col[0].x);
        let (d, lo, hi) = (len / n as f64, *lo as f64, *hi as f64);
        parts.keep.push(if *up > 0.0 { [x - 1.0, za - 3.0, x + 1.0, za] } else { [x - 1.0, za + len, x + 1.0, za + len + 3.0] }); // its foot clear
        for k in 0..n {
            let z = if *up > 0.0 { za + (k as f64 + 0.5) * d } else { za + len - (k as f64 + 0.5) * d };
            let y = lo * STOREY + ((k + 1) as f64 * (hi - lo) * STOREY) / n as f64;
            tread(&mut parts.blocks, x, lo * STOREY, y, z, d + 0.02, 2.0, false, STAIR, k * 131 + col[0].i as i32, None);
            parts.solids.push(Solid { x0: x - 1.01, z0: if *up > 0.0 { z - d / 2.0 } else { za }, x1: x + 1.01, z1: if *up > 0.0 { za + len } else { z + d / 2.0 }, y, y0: None }); // each step runs on under the higher ones
        }
    }

    // the props: on the snow, firs, bare shrubs, dead trees in bud, a few rocks and shards; on the outcrops, brown rocks and pillars; on the border's earth, the striped trees
    // and boulders, chips of snow; slabs on the pack ice
    let soil = |x: f64, z: f64| -> &'static str {
        let n = c.cell_at(x, z);
        if !gr.inside(n) || road(n) || low(n) || matches!(ty(n), "ridge" | "passage" | "rampart") { return "" }
        if frozen(n) { return if open(c, x, z) { "" } else { "floe" } }
        if border(x, z) { return if on_trail(x, z) { "" } else { "mud" } }
        if ty(n) == "rockc" { "rock" } else { "snow" }
    };
    let rules: Rules = &[
        ("snow", &[("fir", 0.004, 1.6), ("bareshrub", 0.008, 0.0), ("budtree", 0.0025, 2.0), ("shard", 0.0012, 1.5), ("brownrock", 0.002, 0.0), ("pebble", 0.006, 0.0)]),
        ("rock", &[("brownrock", 0.05, 0.8), ("pillar", 0.02, 0.8), ("pebble", 0.04, 0.0), ("bareshrub", 0.01, 0.0)]),
        ("mud", &[("whites", 0.05, 0.0), ("pebble", 0.04, 0.0), ("stripeboulder", 0.005, 1.2), ("stripetree", 0.008, 2.0), ("bareshrub", 0.008, 0.0), ("brownrock", 0.004, 0.0)]),
        ("floe", &[("iceslab", 0.006, 0.0)]),
    ];
    scatter(&mut parts.props, soil, rules, x0, z0, x1, z1, 0.5);
    // the camp, on the plateau at the top of the stairs: a gantry over the road, a bunker, a hut, drums, crates, sandbags along the cliff
    let p = |name: &'static str, x: f64, z: f64, s: f64, ry: f64| Prop { name, x, y: 0.0, z, s, ry };
    let mut placed = vec![p("gantry", 0.0, -92.0, 1.0, 0.0), p("domehut", 14.0, -93.0, 1.0, PI + 0.6), p("hatch", 7.6, -95.5, 1.0, PI), p("drum", 4.8, -94.6, 1.0, 0.0), p("drum", 5.5, -95.3, 1.0, 1.0), p("drum", 4.6, -95.6, 1.0, 2.0), p("crate", 13.2, -99.6, 1.0, 0.3), p("crate", 13.5, -98.4, 1.0, -0.2), p("crate", 4.5, -98.5, 1.0, 0.8),
        p("sandbag", -5.4, -90.4, 1.0, PI), p("sandbag", 5.4, -90.4, 1.0, PI), p("landmark", GIANT[0], GIANT[1], GIANT[2], GIANT[0].atan2(GIANT[1]))];
    for (k, [x, z]) in [[-6.0, -62.0], [6.5, -58.5], [11.0, -66.0], [19.5, -58.0], [-7.5, -57.5]].into_iter().enumerate() { placed.push(p("stripetree", x, z, 0.9 + hash(k as i32, 95) * 0.3, k as f64)); }
    for &n in &bx { // its outside to the drop
        let s = c.at(n.i as i32, n.j as i32 + 1);
        if n.x > 3.0 && n.x < 17.0 && n.z > -91.0 && n.z < -80.0 && n.level == 2 && s.is_some_and(|s| s.level == 1) && !road(s) && hash(n.i as i32, 96) < 0.6 { placed.push(p("sandbag", n.x, n.z + 0.5, 1.0, PI)); }
    }
    parts.props.retain(|q| !CAMP.iter().any(|b| q.x > b[0] - 1.0 && q.x < b[2] + 1.0 && q.z > b[1] - 1.0 && q.z < b[3] + 1.0) && !placed.iter().any(|o| (q.x - o.x).hypot(q.z - o.z) < 2.0) && !(q.x > -4.0 && q.x < 4.0 && q.z > -94.0 && q.z < -90.0)); // nothing grows in the camp
    parts.props.retain(|q| (q.x - GIANT[0]).hypot(q.z - GIANT[1]) > 9.0); // nothing at the giant's foot
    parts.props.extend(placed);
    let (gy, r) = (gr.floor(GIANT[0], GIANT[1]), 0.5 * GIANT[2]); // the giant is solid: a cross of two boxes in its bottom ball, out of reach on top
    if gr.inside(c.cell_at(GIANT[0], GIANT[1])) {
        parts.solids.push(Solid { x0: GIANT[0] - r * 0.92, z0: GIANT[1] - r * 0.4, x1: GIANT[0] + r * 0.92, z1: GIANT[1] + r * 0.4, y: gy + 30.0, y0: None });
        parts.solids.push(Solid { x0: GIANT[0] - r * 0.4, z0: GIANT[1] - r * 0.92, x1: GIANT[0] + r * 0.4, z1: GIANT[1] + r * 0.92, y: gy + 30.0, y0: None });
    }
    let by = gr.floor(9.0, -98.0); // the bunker: a concrete block dug into the plateau, its roof under snow, the round door to the road
    parts.blocks.extend([(place(9.0, by + 1.3, -98.2, 6.0, 2.6, 5.4, 0.0), CONCRETE), (place(9.0, by + 2.72, -98.2, 6.5, 0.26, 5.9, 0.0), shade(CONCRETE, -0.12)), (place(9.0, by + 2.95, -98.3, 6.2, 0.24, 5.6, 0.0), SNOW), (place(10.8, by + 1.7, -95.48, 1.4, 0.18, 0.1, 0.0), 0x2E3040)]);
    parts.solids.push(Solid { x0: 6.0, z0: -100.9, x1: 12.0, z1: -95.5, y: by + 3.1, y0: None });
    parts.solids.extend(CAMP[1..].iter().map(|b| Solid { x0: b[0], z0: b[1], x1: b[2], z1: b[3], y: by + 4.3, y0: None }));
    parts.props.retain(|q| gr.inside(c.cell_at(q.x, q.z)) && !rims.cut(q.x, q.z));
    let climb = climbs(c, &mut parts, &bx, |n| matches!(n.ty, "ground" | "snowhigh"), |n| gr.top(Some(n)), 0xD8E0EA, 0x5A4034); // the side stairs, clear of what grows
    parts.props.retain(|q| climb.clear(q.x, q.z));
    for q in parts.props.iter_mut() { q.y = gr.floor(q.x, q.z); }
    parts.props.extend(hang.into_iter().filter(|q| climb.clear(q.x, q.z)));
    parts.props.extend(climb.props);
    drop(rims);
    (g.parts, g.rocks) = (parts, rocks);
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fabrique::batir::{build, tests::{census, proche}};
    use crate::fabrique::maison::tests::compare;
    use serde_json::{json, Value};

    #[test]
    fn froid_comme_le_js() {
        // froid.js over the real game's cold box, against temoins/froid.json (outils/exporter-froid.mjs): the lists, every mesh and its materials, the rock meshes,
        // floor/kind/open/floe every 0.7 m, then kit.build of the parts
        let j: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/froid.json")).unwrap()).unwrap();
        let (c, mut s, mut at) = (Carte::new(), Scene::default(), Atelier::new());
        let f = froid(&mut s, &mut at, &c, -165.0, -165.0, 165.0, -55.0);
        compare(&j, &s, &f.parts);
        assert_eq!(json!(f.rocks), j["rocks"]);
        for (n, (o, w)) in s.objets.iter().zip(j["matx"].as_array().unwrap()).enumerate() {
            let m = &o.mats[0];
            assert!(proche(&json!([m.rough, m.opacity, m.transparent, m.side, m.vcol]), w), "mesh {n}: {} {} {} {} {} ≠ {w}", m.rough, m.opacity, m.transparent, m.side, m.vcol);
        }
        let w = &j["samples"];
        let (mut k, mut z) = (0, -165.0);
        while z < -55.0 {
            let mut x = -165.0;
            while x < 165.0 {
                assert!(proche(&json!(f.floor(x, z)), &w["floor"][k]), "floor({x}, {z}) {} ≠ {}", f.floor(x, z), w["floor"][k]);
                assert_eq!(f.kind(x, z), w["kind"][k].as_str().unwrap(), "kind({x}, {z})");
                assert_eq!((f.open(x, z) as u64, f.floe(x, z) as u64), (w["open"][k].as_u64().unwrap(), w["floe"][k].as_u64().unwrap()), "open, floe ({x}, {z})");
                (x, k) = (x + 0.7, k + 1);
            }
            z += 0.7;
        }
        assert_eq!(k, w["kind"].as_array().unwrap().len());
        // the ground's kinds picture, against the one monde.bin holds for the cold (the JS game's export)
        use crate::monde::fichier::{lire, Monde};
        let (mb, sl) = (lire::<Monde>(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/monde-js.bin")), s.objets[0].mats[0].sol.clone().unwrap());
        let js = mb.monde.sols.iter().find(|q| (q.x0, q.z0, q.w as usize, q.h as usize) == (-166.0, -166.0, sl.w, sl.h)).expect("le sol du froid dans monde.bin");
        assert_eq!(mb.u8s(js.data).chunks(4).zip(sl.data.chunks(4)).filter(|(a, b)| a != b).count(), 0, "texels du sol");
        let mut b = Scene::default();
        build(&mut b, &mut at, &f.parts);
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
