// The world's map (jeu/carte.js), the first piece of the world's generator in Rust: a grid of 2 m cells, each with a zone, a type and a level (3 m each),
// laid out in design units (300 a side) and scaled by K (330 m). In f64 as the JS's numbers, so each cell comes out as the JS's (tests: against marche.json).
// North is -z: cold north, desert east, campagne south, mountain west.
use std::collections::HashMap;

pub const K: f64 = 1.1;
pub const M: f64 = 2.0;
pub const HALF: f64 = 150.0 * K;
pub const N: usize = 165; // Math.round(2 * HALF / M)
pub const PASS: f64 = 122.0; // the passages' row, |z| in design units, where both sides stand at level 3
pub const WATER: [&str; 10] = ["canal", "shallow", "pond", "torrent", "falls", "lava", "ice", "icelake", "void", "sea"];
pub const SOLID: [&str; 5] = ["rampart", "ridge", "rock", "mesa", "house"];
pub const WADE: [&str; 4] = ["shallow", "pond", "canal", "torrent"];

pub fn hash(i: i32, j: i32) -> f64 {
    let h = i.wrapping_mul(374761393).wrapping_add(j.wrapping_mul(668265263));
    let h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    ((h ^ ((h as u32) >> 16) as i32) as u32) as f64 / 4294967296.0
}
pub fn noise(x: f64, z: f64, s: f64) -> f64 {
    let (fx, fz) = (x / s + 100.0, z / s + 100.0);
    let (i, j) = (fx.floor(), fz.floor());
    let (u, v) = (fx - i, fz - j);
    let (i, j) = (i as i32, j as i32);
    let (su, sv) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let (a, b, c, d) = (hash(i, j), hash(i + 1, j), hash(i, j + 1), hash(i + 1, j + 1));
    a + (b - a) * su + (c - a) * sv + (a - b - c + d) * su * sv
}
fn dist(x: f64, z: f64, cx: f64, cz: f64) -> f64 { (x - cx).hypot(z - cz) }
fn zone_of(x: f64, z: f64) -> &'static str {
    if x.abs().max(z.abs()) < 50.0 { "centre" } else if z.abs() >= x.abs() { if z < 0.0 { "froid" } else { "campagne" } } else if x < 0.0 { "montagne" } else { "desert" }
}
// the countryside's coast, v in design units at u: the sea past it, the world's south edge; three coves, the line jagged as granite
pub fn shoreline(u: f64) -> f64 {
    143.0 - 8.0 * (-((u + 75.0) / 9.0).powi(2)).exp() - 6.0 * (-((u - 78.0) / 8.0).powi(2)).exp() - 5.0 * (-((u + 12.0) / 6.0).powi(2)).exp() + 2.0 * (u / 5.1).sin() + (noise(u, 3.0, 4.0) - 0.5) * 3.0
}

/// a cell: x, z its middle in metres, u, v in design units, d its ring (the farther of |u|, |v|); block: its house's (block x, block z, which of its four)
#[derive(Clone, Debug)]
pub struct Case { pub i: usize, pub j: usize, pub x: f64, pub z: f64, pub u: f64, pub v: f64, pub d: f64, pub zone: &'static str, pub level: i32, pub ty: &'static str, pub block: Option<(i32, i32, u8)> }

// blocks: each house's bounds in metres (x0, z0, x1, z1); spawns, items, boosters: the fixed spots (below), each on the nearest walkable cell
pub struct Carte { pub cells: Vec<Case>, pub blocks: HashMap<(i32, i32, u8), [f64; 4]>, pub spawns: Vec<(&'static str, Vec<(f64, f64)>)>, pub items: Vec<(f64, f64)>, pub boosters: Vec<(f64, f64)> }

impl Carte {
    pub fn at(&self, i: i32, j: i32) -> Option<&Case> { (i >= 0 && j >= 0 && (i as usize) < N && (j as usize) < N).then(|| &self.cells[j as usize * N + i as usize]) }
    pub fn cell_at(&self, x: f64, z: f64) -> Option<&Case> { self.at(((x + HALF) / M).floor() as i32, ((z + HALF) / M).floor() as i32) }
    pub fn walkable(c: &Case) -> bool { (!WATER.contains(&c.ty) || WADE.contains(&c.ty)) && !SOLID.contains(&c.ty) }
    // the nearest cell a body can stand on, so a marker never lands in the lava or on a roof
    pub fn stand_on(&self, x: f64, z: f64) -> (f64, f64) {
        for r in (0..20).step_by(2) { for a in 0..16 {
            let t = a as f64 * std::f64::consts::PI / 8.0;
            if let Some(c) = self.cell_at(x + r as f64 * t.cos(), z + r as f64 * t.sin()).filter(|c| Carte::walkable(c)) { return (c.x, c.z); }
        } }
        panic!("pas de sol près de {x},{z}");
    }

    pub fn new() -> Carte {
        let mut cells = Vec::with_capacity(N * N);
        for j in 0..N { for i in 0..N { cells.push(case(i, j)); } }
        let mut k = Carte { cells, blocks: HashMap::new(), spawns: vec![], items: vec![], boosters: vec![] };
        for c in &mut k.cells { territoire(c); }
        // roads on the axes, from the market to the ramparts: bridges over water, stairs where the level changes
        for c in &mut k.cells {
            if !(c.u.abs() < 3.0 || c.v.abs() < 3.0) || c.ty == "rampart" || c.ty == "sea" || (c.zone == "centre" && c.ty != "canal") { continue; }
            if WATER.contains(&c.ty) { c.ty = "bridge"; continue; }
            if c.zone == "centre" { continue; }
            c.ty = "path";
            if c.level > 3 { c.level = 3; }
        }
        for n in 0..N * N {
            let c = &k.cells[n];
            if c.ty != "path" { continue; }
            let out = if c.u.abs() < 3.0 { (0, c.z.signum() as i32) } else { (c.x.signum() as i32, 0) };
            let (i, j) = (c.i as i32, c.j as i32);
            let nx = k.at(i + out.0, j + out.1);
            let p = k.at(i - out.0, j - out.1);
            if nx.is_some_and(|n| n.level != c.level && n.d < 144.0 && n.ty != "sea") || p.is_some_and(|p| p.level != c.level) || c.d < 55.0 { k.cells[n].ty = "stairs"; } // leaving the centre, three cells of steps down to its street
        }
        // waterfalls: where running water meets a gorge, it falls in foam
        for n in 0..N * N {
            let c = &k.cells[n];
            if c.ty == "torrent" && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(a, b)| k.at(c.i as i32 + a, c.j as i32 + b).is_some_and(|o| o.ty == "void")) { k.cells[n].ty = "falls"; }
        }
        // the town's houses, one per block: its bounds in metres
        for c in &k.cells {
            let Some(b) = c.block else { continue };
            let e = k.blocks.entry(b).or_insert([c.x, c.z, c.x, c.z]);
            *e = [e[0].min(c.x), e[1].min(c.z), e[2].max(c.x), e[3].max(c.z)];
        }
        for b in k.blocks.values_mut() { *b = [b[0] - M / 2.0, b[1] - M / 2.0, b[2] + M / 2.0, b[3] + M / 2.0]; }
        let on = |k: &Carte, l: &[(f64, f64)]| l.iter().map(|&(x, z)| k.stand_on(x * K, z * K)).collect::<Vec<_>>();
        k.spawns = SPAWNS.iter().map(|&(zone, l)| (zone, on(&k, l))).collect();
        (k.items, k.boosters) = (on(&k, &ITEMS), on(&k, &BOOSTERS));
        k
    }

    // the town's ground, finer than the cells, in metres: their edges made wavy; the axis streets a winding path between earth beds; a bed in each small square; groves in the market
    pub fn ground_of(&self, x: f64, z: f64) -> &'static str {
        let c0 = self.cell_at(x, z).expect("hors carte");
        if c0.zone != "centre" { return "out"; }
        if matches!(c0.ty, "canal" | "bridge" | "house") { return if c0.ty == "canal" { "water" } else { c0.ty }; }
        let (wx, wz) = (x + (noise(x, z, 2.5) - 0.5) * 1.4, z + (noise(z + 40.0, x, 2.5) - 0.5) * 1.4);
        let c = self.cell_at(wx, wz).unwrap();
        if c.ty == "market" { return if self.in_grove(wx, wz) { "earth" } else { "market" }; }
        if c.ty == "house" || [(0.6, 0.0), (-0.6, 0.0), (0.0, 0.6), (0.0, -0.6)].iter().any(|&(a, b)| self.cell_at(wx + a, wz + b).unwrap().ty == "house") { return "skirt"; }
        if c.d < 16.0 || (c.d >= 29.5 && c.d < 38.5) || c.d >= 46.0 { return "pave"; } // the ring street, the quays, the street at the territories' foot
        let (u, v) = (wx / K, wz / K);
        if u.abs() < 5.0 || v.abs() < 5.0 {
            let (s, a) = if u.abs() < 5.0 { (wz.abs(), wx) } else { (wx.abs(), wz) };
            return if (a - (-1.0 + 1.3 * ((s - 37.0) / 5.5).sin())).abs() < 2.4 { "pave" } else { "earth" };
        }
        let (lx, lz) = ((u + 150.0) % 14.0, (v + 150.0) % 12.0);
        if lx > 3.5 && lx < 12.5 && lz > 3.5 && lz < 10.5 { "earth" } else { "pave" }
    }
    // cover from a line of sight across the market
    fn in_grove(&self, x: f64, z: f64) -> bool {
        self.cell_at(x, z).is_some_and(|c| c.ty == "market") && [(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)].iter().any(|&(gx, gz)| (x - gx).hypot(z - gz) < 3.0 + noise(x + gx, z + gz, 2.0) * 1.6)
    }
    // the borders: within 30 m of a ridge, the neighbour's soil in patches, fewer the farther from it: snow gaining on the mountain, sand eating the grass
    pub fn spill(&self, x: f64, z: f64) -> Option<&'static str> {
        let d = (x.abs() - z.abs()).abs() / std::f64::consts::SQRT_2;
        if d >= 30.0 { return None; }
        let other = self.cell_at(sign(x) * z.abs(), sign(z) * x.abs())?.zone; // the point mirrored over the diagonal: the neighbour's side
        let soil = match other { "froid" => "snow", "desert" => "sand", "montagne" => "grass", "campagne" => "meadow", _ => return None };
        (noise(x, z, 5.0) > 0.4 + (d - 8.0) / 30.0).then_some(soil)
    }
}

fn sign(v: f64) -> f64 { if v == 0.0 { 0.0 } else { v.signum() } } // JS's Math.sign: 0 at 0

// ---- colours, 0xRRGGBB
const COL: [(&str, &[(&str, u32)]); 6] = [
    ("centre", &[("pave", 0xCFC8BA), ("market", 0xE6DCC4), ("canal", 0x5DBFB5), ("bridge", 0xB08A5A), ("house", 0xC8643C)]),
    ("froid", &[("ground", 0xE6ECF1), ("snowhigh", 0xF6F8FA), ("rockc", 0x8C7B70), ("ice", 0xBFE3EE), ("icelake", 0xA3D2E3), ("void", 0x1B1F33), ("bridge", 0xA9C9D6), ("path", 0xD6CCC4), ("stairs", 0xB9AEA6)]),
    ("montagne", &[("ground", 0x8A9A3A), ("rockm", 0x8E98A8), ("rock", 0x6F7684), ("torrent", 0x24406E), ("void", 0x1B1F33), ("shallow", 0x5DBFB5), ("bridge", 0x9A6A44), ("path", 0xB89A6A), ("stairs", 0x977C52)]),
    ("desert", &[("ground", 0xF0C878), ("earth", 0xC08A5A), ("mesa", 0x9A5238), ("lava", 0xF05A28), ("bridge", 0x9A8F80), ("path", 0xE6B470), ("stairs", 0xC99A5A)]),
    ("campagne", &[("sea", 0x2F8FB0), ("ground", 0xA8C048), ("wood", 0x5E8A2E), ("pond", 0x4FB89A), ("shallow", 0x5DBFB5), ("torrent", 0x24406E), ("void", 0x1B1F33), ("bridge", 0x9A6A44), ("path", 0xC9A86A), ("stairs", 0xA8884E)]),
    ("any", &[("rampart", 0x6E5A8A), ("ridge", 0x7A6A62), ("passage", 0xB8A48C), ("falls", 0xEEF5F8)]),
];
pub fn col(zone: &str, ty: &str) -> Option<u32> { COL.iter().find(|(z, _)| *z == zone)?.1.iter().find(|(t, _)| *t == ty).map(|&(_, c)| c) }
// a colour lightened (k > 0) or darkened (k < 0), as kit and carte.js shade a hex
pub fn shade(hex: u32, k: f64) -> u32 {
    let f = |v: u32| { let v = v as f64; (if k > 0.0 { v + (255.0 - v) * k } else { v * (1.0 + k) }).clamp(0.0, 255.0).round() as u32 };
    (f(hex >> 16) << 16) | (f((hex >> 8) & 255) << 8) | f(hex & 255)
}
pub fn colour_of(c: &Case) -> u32 {
    let base = col(c.zone, c.ty).or_else(|| col("any", c.ty)).unwrap_or(0xFF00FF);
    if ["ground", "snowhigh", "rockm", "wood", "earth", "path", "pave"].contains(&c.ty) { shade(base, (c.level as f64 - 1.5) * 0.05) } else { base }
}

// the town: a roof colour per block, the market's stalls under coloured awnings
pub const ROOFS: [u32; 8] = [0xC8643C, 0xB9583A, 0xD2784A, 0xC8643C, 0xA8503A, 0xD2784A, 0x6E5A8A, 0x2F8F8A];
pub fn roof_of(bx: i32, bz: i32) -> u32 { ROOFS[(hash(bx, bz) * ROOFS.len() as f64).floor() as usize] }
pub const STALLS: [(f64, f64); 8] = [(-4.5 * K, -11.3 * K), (4.5 * K, -11.3 * K), (11.3 * K, -4.5 * K), (11.3 * K, 4.5 * K), (4.5 * K, 11.3 * K), (-4.5 * K, 11.3 * K), (-11.3 * K, 4.5 * K), (-11.3 * K, -4.5 * K)];
pub const AWNINGS: [u32; 6] = [0xE89AA0, 0x2F8F8A, 0xE0B050, 0x6E5A8A, 0xC8643C, 0x3E5A8A];

// ---- what stands at fixed spots: in design units here, in metres on the Carte (stand_on) or scaled by K
const SPAWNS: [(&str, &[(f64, f64)]); 5] = [
    ("centre", &[(-24.0, -24.0), (24.0, -24.0), (24.0, 24.0), (-24.0, 24.0), (0.0, 42.0)]),
    ("froid", &[(-30.0, -70.0), (55.0, -80.0), (-80.0, -110.0), (-10.0, -130.0), (70.0, -125.0)]),
    ("montagne", &[(-70.0, -15.0), (-90.0, 40.0), (-115.0, 85.0), (-110.0, -35.0), (-135.0, 5.0)]),
    ("desert", &[(70.0, 5.0), (90.0, -30.0), (130.0, 40.0), (115.0, -70.0), (130.0, -10.0)]),
    ("campagne", &[(20.0, 70.0), (-65.0, 85.0), (60.0, 115.0), (-10.0, 130.0), (-90.0, 125.0)]),
];
const ITEMS: [(f64, f64); 17] = [(-40.0, 0.0), (40.0, 10.0), (10.0, -40.0), (-12.0, 40.0), (0.0, -95.0), (40.0, -105.0), (-95.0, -125.0), (-60.0, 20.0), (-125.0, -40.0), (-80.0, 100.0), (60.0, -25.0), (100.0, 40.0), (138.0, -60.0), (-15.0, 95.0), (50.0, 85.0), (-110.0, 105.0), (-38.0, 107.0)]; // the last on the pond's islet
const BOOSTERS: [(f64, f64); 4] = [(40.0, -132.0), (-132.0, 50.0), (132.0, 70.0), (-60.0, 136.0)];
// the regions' names on a whole-map view, clear of the monuments, the events and the start points
pub const SPOT: [(&str, (f64, f64)); 5] = [("froid", (55.0, -150.0)), ("desert", (140.0, 85.0)), ("montagne", (-138.0, 40.0)), ("campagne", (-55.0, 150.0)), ("centre", (0.0, -20.0))];
// the four monuments, each with its capture ring and the spot of its monster: zone, name, where, its home spot
pub const MONUMENTS: [(&str, &str, (f64, f64), (f64, f64)); 4] = [
    ("froid", "Le Géant de neige", (7.0, -127.0), (14.0, -134.0)), ("desert", "La Tour", (128.0, -13.0), (134.0, -15.0)),
    ("montagne", "Le Pic", (-130.0, -18.0), (-143.0, -14.0)), ("campagne", "Le Grand Arbre", (-14.0, 125.0), (-14.0, 132.0)),
];
// the jump pads, in metres: where it stands, then where it throws
pub const PADS: [[f64; 4]; 10] = [[-52.0, 12.0, -46.0, 26.0], [46.0, -2.0, 42.0, 11.0], [2.0, 50.0, -13.0, 45.0], [0.0, -38.0, 13.0, -29.0], [-122.0, -90.0, -126.0, -84.0], [118.0, -106.0, 124.0, -114.0], [-124.0, 114.0, -134.0, 113.0], [120.0, 102.0, 114.0, 93.0], [104.0, 70.0, 103.0, 80.0], [76.0, -34.0, 75.0, -44.0]];
pub const RAFTS: [(f64, f64); 3] = [(34.0 * K, -18.0 * K), (-34.0 * K, 16.0 * K), (-42.0 * K, 104.0 * K)];
pub const GATES: [(f64, f64); 4] = [(0.0, -50.0 * K), (50.0 * K, 0.0), (0.0, 50.0 * K), (-50.0 * K, 0.0)];
pub const EVENTS: [(&str, f64, f64, f64); 5] = [("Éboulement", -112.0 * K, -62.0 * K, 26.0 * K), ("Avalanche", -20.0 * K, -128.0 * K, 22.0 * K), ("Crue de lave", 100.0 * K, 18.0 * K, 30.0 * K), ("Crue du fleuve", 30.0 * K, 118.0 * K, 26.0 * K), ("Pont qui s'effondre", 34.0 * K, 0.0, 10.0 * K)];
pub const PASSAGES: [(&str, f64, f64); 4] = [("Tunnel", -PASS * K, -PASS * K), ("Défilé", PASS * K, -PASS * K), ("Tunnel", PASS * K, PASS * K), ("Corniche", -PASS * K, PASS * K)];
pub const STOREY: f64 = 3.0;
pub const WADING: f64 = 0.3; // the shallow water is waded through, slower, WADING under its surface

// a cell as the grid first lays it: the sea, the ramparts, the town's market, streets, houses and canal; the territories' terraces and their ridges
fn case(i: usize, j: usize) -> Case {
    let (xm, zm) = ((i as f64 + 0.5) * M - HALF, (j as f64 + 0.5) * M - HALF);
    let (x, z) = (xm / K, zm / K);
    let d = x.abs().max(z.abs());
    let mut c = Case { i, j, x: xm, z: zm, u: x, v: z, d, zone: zone_of(x, z), level: 0, ty: "pave", block: None };
    if c.zone == "campagne" && z > shoreline(x) { c.ty = "sea"; return c; }
    if d >= 144.0 && c.zone != "campagne" { (c.ty, c.level) = ("rampart", 5); return c; } // the countryside ends at its coast instead
    if c.zone == "centre" {
        if x.abs() < 13.0 && z.abs() < 13.0 { c.ty = "market"; }
        else if d < 16.0 || (30.0..38.0).contains(&d) || d >= 46.0 || x.abs() < 5.0 || z.abs() < 5.0 { c.ty = "pave"; } // streets round the market, the canal quays and the cliff
        else {
            let (lx, lz, bx, bz) = ((x + 150.0) % 14.0, (z + 150.0) % 12.0, ((x + 150.0) / 14.0).floor() as i32, ((z + 150.0) / 12.0).floor() as i32);
            if lx < 2.0 || lz < 2.0 || hash(bx, bz + 50) < 0.1 { c.ty = "pave"; } // alleys of a cell or two, and a small square now and then
            else { // two to four houses side by side, each its own height: a cut across the block, often one along it too
                let cx = if hash(bx, bz + 60) < 0.8 { 6.0 + hash(bx, bz + 61) * 4.0 } else { 99.0 };
                let cz = if hash(bx, bz + 62) < 0.5 { 5.5 + hash(bx, bz + 63) * 3.0 } else { 99.0 };
                (c.ty, c.block) = ("house", Some((bx, bz, (lx >= cx) as u8 + 2 * (lz >= cz) as u8)));
            }
        }
        if (32.0..36.0).contains(&d) { (c.ty, c.block) = ("canal", None); }
        if ((28.0..32.0).contains(&x) && z < -36.0) || ((28.0..32.0).contains(&z) && x > 36.0) || ((-32.0..-28.0).contains(&x) && z > 36.0) || ((-32.0..-28.0).contains(&z) && x < -36.0) {
            (c.ty, c.block) = (if d >= 46.0 { "bridge" } else { "canal" }, None); // bridged where the street at the territories' foot crosses
        }
        return c;
    }
    let dd = d + (noise(x, z, 24.0) - 0.5) * 16.0;
    (c.level, c.ty) = (if dd < 80.0 { 1 } else if dd < 112.0 { 2 } else { 3 }, "ground");
    // the ridge between two territories, crossed by one risky passage: the ridge swells into a shoulder of rock, higher, and a defile a cell wide runs straight through it
    let lens = (1.0 - (((x.abs() + z.abs()) / 2.0 - PASS).abs() - 6.0) / 10.0).clamp(0.0, 1.0);
    if (x.abs() - z.abs()).abs() < (4.0 + noise(x, z, 9.0) * 3.0).max(12.5 * lens) {
        (c.ty, c.level) = if (z.abs() - PASS).abs() < 0.9 { ("passage", 3) } else { ("ridge", 5 + (3.0 * lens).round() as i32) };
    }
    c
}

// the cold's crevasse: a wandering crack, wider and narrower, tapering at its ends, two side cracks off it; the bridge where it keeps its width
fn crack(x: f64) -> f64 { -98.0 + 4.0 * (x / 7.0).sin() + 1.5 * (x / 2.6 + 1.0).sin() + (noise(x, 0.0, 6.0) - 0.5) * 2.5 }
fn crevasse(x: f64, z: f64) -> bool {
    if x <= -72.0 || x >= -10.0 { return false; }
    let w = if (x + 36.0).abs() < 3.0 { 2.2 } else { 1.1 + (0.1 + noise(x, 7.0, 5.0) * 1.8) * 1f64.min((x + 72.0) / 10.0).min((-10.0 - x) / 10.0) }; // never thinner than a cell
    (z - crack(x)).abs() < w || [(-56.0, -63.0, 10.0), (-22.0, -15.0, -10.0)].iter().any(|&(ax, bx, dz)| {
        let (az, dx) = (crack(ax), bx - ax);
        let t = (((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
        t < 0.85 && (x - ax - dx * t).hypot(z - az - dz * t) < 1.1 + 0.9 * (1.0 - t)
    })
}

// each territory's features on its ground: the cold's high snow, rocks, lake, ice and crevasse; the mountain's rocks, torrent, gorge and stream;
// the desert's earth, mesas and lava; the countryside's woods, pond, brook, river and gorge
fn territoire(c: &mut Case) {
    let (x, z) = (c.u, c.v);
    if c.ty != "ground" { return; }
    match c.zone {
        "froid" => {
            if c.level == 3 { c.ty = "snowhigh"; }
            if noise(x, z, 11.0) > 0.82 { c.ty = "rockc"; }
            if dist(x, z, -50.0, -122.0) < 13.0 + noise(x, z, 6.0) * 4.0 { c.ty = "icelake"; }
            if z < -50.0 && (x - (30.0 + 10.0 * ((z + 50.0) / 16.0).sin())).abs() < 4.0 { c.ty = "ice"; }
            if crevasse(x, z) { c.ty = if (x + 36.0).abs() < 2.0 { "bridge" } else { "void" }; }
        }
        "montagne" => {
            if c.level == 3 && noise(x, z, 14.0) > 0.55 { c.ty = "rockm"; }
            for (px, pz, r) in [(-120.0, -62.0, 9.0), (-100.0, 70.0, 8.0), (-130.0, -12.0, 7.0), (-82.0, -55.0, 6.0)] { if dist(x, z, px, pz) < r + noise(x, z, 5.0) * 4.0 { (c.ty, c.level) = ("rock", 5); } }
            if x < -78.0 && (z - (25.0 + 10.0 * (x / 18.0).sin())).abs() < 3.0 { c.ty = if (x + 120.0).abs() < 2.0 || (x + 100.0).abs() < 2.0 { "bridge" } else { "torrent" }; }
            if dist(x, z, -72.0, 25.0 + 10.0 * (-78.0f64 / 18.0).sin()) < 8.0 + noise(x, z, 4.0) * 5.0 { c.ty = "void"; }
            if x < -50.0 && (z - (-30.0 + 6.0 * ((x + 50.0) / 14.0).sin())).abs() < 2.5 { c.ty = "shallow"; }
        }
        "desert" => {
            if noise(x, z, 10.0) > 0.78 { c.ty = "earth"; }
            for (px, pz, r) in [(122.0, -96.0, 12.0), (96.0, 78.0, 10.0), (70.0, -40.0, 6.0)] { if dist(x, z, px, pz) < r + noise(x, z, 6.0) * 3.0 { (c.ty, c.level) = ("mesa", 4); } }
            if x > 56.0 && (z - (15.0 + 14.0 * ((x - 50.0) / 20.0).sin())).abs() < 3.0 { c.ty = if (x - 80.0).abs() < 2.0 || (x - 124.0).abs() < 2.0 { "bridge" } else { "lava" }; }
            if dist(x, z, 108.0, -52.0) < 9.0 + noise(x, z, 5.0) * 3.0 { c.ty = "lava"; }
        }
        "campagne" => {
            if noise(x, z, 12.0) > 0.6 && z < shoreline(x) - 9.0 { c.ty = "wood"; } // no wood on the windswept coast
            if dist(x, z, -38.0, 106.0) < 16.0 + noise(x, z, 7.0) * 5.0 { (c.ty, c.level) = ("pond", c.level.min(2)); } // flat, sunk into the higher terrace it reaches
            if dist(x, z, -38.0, 107.0) < 0.9 { c.ty = "ground"; } // the islet in its middle: one cell, room for the bonus waded to
            if z > 50.0 && z < 92.0 && (x - (-30.0 + 4.0 * ((z - 50.0) / 10.0).sin())).abs() < 2.5 { c.ty = "shallow"; } // the brook down to the pond
            if z > 92.0 && z < shoreline(x) - 7.0 && (x - (32.0 + 10.0 * ((z - 144.0) / 15.0).sin())).abs() < 3.0 { c.ty = if (z - 128.0).abs() < 2.0 || (z - 108.0).abs() < 2.0 { "bridge" } else { "torrent" }; }
            if dist(x, z, 32.0 + 10.0 * ((92.0f64 - 144.0) / 15.0).sin(), 86.0) < 8.0 + noise(x, z, 4.0) * 5.0 { c.ty = "void"; }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comme_le_js() {
        // each cell's type and zone as the JS's world has them (marche.json, exported from it)
        let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/marche-js.json")).unwrap()).unwrap();
        let (types, zones) = (m["types"].as_array().unwrap(), m["zones"].as_array().unwrap());
        let k = Carte::new();
        let faux: Vec<String> = k.cells.iter().enumerate().filter_map(|(n, c)| {
            let (t, z) = (types[m["type"][n].as_u64().unwrap() as usize].as_str().unwrap(), zones[m["zone"][n].as_u64().unwrap() as usize].as_str().unwrap());
            (t != c.ty || z != c.zone).then(|| format!("({}, {}) {}/{} au lieu de {t}/{z}", c.i, c.j, c.ty, c.zone))
        }).collect();
        assert!(faux.is_empty(), "{} cases différentes : {:?}", faux.len(), &faux[..faux.len().min(10)]);
        assert_eq!((HALF, (2.0 * HALF / M).round() as usize), (150.0 * 1.1, N));
        assert!(!k.blocks.is_empty());
    }
    #[test]
    fn aides_comme_le_js() {
        // groundOf, spill, colourOf, roofOf and the fixed spots as carte.js gives them (outils/exporter-carte.mjs → temoins/carte.json)
        let t: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/carte.json")).unwrap()).unwrap();
        let k = Carte::new();
        let (kinds, soils) = (t["kinds"].as_array().unwrap(), t["soils"].as_array().unwrap());
        let pas = |a: f64, b: f64, s: f64| { let mut v = vec![]; let mut x = a; while x < b { v.push(x); x += s; } v }; // JS's `for (x = a; x < b; x += s)`, the same sums
        let (gs, ss) = (pas(-60.0, 60.0, 0.37), pas(-165.0, 165.0, 1.3));
        let mut n = 0;
        for &z in &gs { for &x in &gs { assert_eq!(k.ground_of(x, z), kinds[t["ground"][n].as_u64().unwrap() as usize].as_str().unwrap(), "groundOf({x}, {z})"); n += 1; } }
        assert_eq!(n, t["ground"].as_array().unwrap().len());
        n = 0;
        for &z in &ss { for &x in &ss { assert_eq!(k.spill(x, z), soils[t["spill"][n].as_u64().unwrap() as usize].as_str(), "spill({x}, {z})"); n += 1; } }
        for (c, v) in k.cells.iter().zip(t["colour"].as_array().unwrap()) { assert_eq!(colour_of(c) as u64, v.as_u64().unwrap(), "colourOf({}, {})", c.i, c.j); }
        for (n, v) in t["roofs"].as_array().unwrap().iter().enumerate() { let n = n as i32; assert_eq!(roof_of(n - 20, 3 * n - 50) as u64, v.as_u64().unwrap()); }
        let xz = |v: &serde_json::Value| v.as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect::<Vec<_>>();
        for (zone, l) in &k.spawns { assert_eq!(*l, xz(&t["spawns"][*zone]), "{zone}"); }
        assert_eq!((k.items.clone(), k.boosters.clone()), (xz(&t["items"]), xz(&t["boosters"])));
    }
}
