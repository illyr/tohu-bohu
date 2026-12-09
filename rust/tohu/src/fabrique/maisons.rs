// The town's houses as a plan (kit.js: layout, frame, climb): the house cells cut into pieces, each its storeys, colours and shared walls; the bridges from
// roof to roof; each piece's stairs up to its roof. Numbers only: house() (later) builds them.
use super::carte::{hash, roof_of, Carte, Case, M, STOREY};

pub const DIRS: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]]; // north, east, south, west: a house's sides, in cells
const STUCCO: [u32; 5] = [0xEFE2C4, 0xE6B868, 0xE8A060, 0xE8AAA0, 0xD9C49A];

pub fn corners(x0: f64, z0: f64, x1: f64, z1: f64) -> [[f64; 2]; 4] { [[x0, z0], [x1, z0], [x1, z1], [x0, z1]] } // side k runs from corner k to k + 1: north, east, south, west

/// a house piece's make: shared its sides inside the house, streets those on a walkable street, links the roof bridges leaving side k at m on its axis
#[derive(Clone, Debug)]
pub struct Opts { pub storeys: u32, pub stucco: u32, pub roof: u32, pub seed: i32, pub shared: [bool; 4], pub streets: [bool; 4], pub links: Vec<(usize, f64)>, pub stairs: bool }
#[derive(Clone, Copy, Debug)]
pub struct R { pub x0: f64, pub z0: f64, pub x1: f64, pub z1: f64 }

// its height, its roof's, its lean, its walls' corners at the foot and at the top
pub struct Frame { pub h: f64, pub r: f64, pub lean: f64, pub bot: [[f64; 2]; 4], pub top: [[f64; 2]; 4] }
pub fn frame(r: &R, o: &Opts) -> Frame {
    let h = o.storeys as f64 * STOREY;
    let lean = 0.14 * o.storeys as f64 * (0.8 + 0.4 * hash(o.seed, 1));
    let (foot, head) = (|k: usize| if o.shared[k] { 0.0 } else { 0.1 }, |k: usize| if o.shared[k] { 0.0 } else { 0.1 + lean }); // a shared side is a wall inside the house: it neither leans nor shows
    Frame { h, r: h + 0.1, lean, bot: corners(r.x0 + foot(3), r.z0 + foot(0), r.x1 - foot(1), r.z1 - foot(2)), top: corners(r.x0 + head(3), r.z0 + head(0), r.x1 - head(1), r.z1 - head(2)) }
}

pub struct Side { pub a: [f64; 2], pub len: f64, pub dir: [f64; 2], pub out: [f64; 2], pub n: i32, pub door: i32 }
#[derive(Clone, Debug)]
pub struct Plan { pub path: Vec<usize>, pub s0: f64, pub tread: f64, pub score: f64, pub sw: f64 }
pub struct Step { pub i: usize, pub m: usize, pub k: usize, pub s: f64, pub turn: bool }
pub struct Climb { pub sw: f64, pub steps: usize, pub lift: f64, pub sides: Vec<Side>, pub plan: Option<Plan> }
impl Climb {
    // each step: its side, where it starts along it, whether a landing comes before it
    pub fn flight(&self, path: &[usize], s0: f64, tread: f64) -> Vec<Step> {
        let (mut m, mut s, mut list) = (0, s0, vec![]);
        for i in 0..self.steps {
            let turn = s + tread > self.sides[path[m]].len + 1e-6;
            if turn { m += 1; s = 0.0; }
            list.push(Step { i, m, k: path[m], s, turn });
            s += tread;
        }
        list
    }
}
// the stairs to a house's roof: from a corner or partway along a side, round the free sides, a landing at each corner; off the doors, from under the bridges, off cramped ground.
// plan's score 10 or more when no place suits them, 100 or more when they would block the way (room: whether a point beside them is still free ground to pass)
// user 04/12: a tread of 0.28 at least (45° at most), the roof as deep as the stairs are wide plus a step; a narrow stair (1.4) where the wide one (2.2) finds no good place
pub fn climb(r: &R, o: &Opts, room: Option<&dyn Fn(f64, f64) -> bool>) -> Climb {
    let Frame { r: rh, bot, .. } = frame(r, o);
    let (bay, steps, wrap, min) = (2.0 + hash(o.seed, 20) * 0.6, (rh / 0.27).ceil() as usize, hash(o.seed, 30) < 0.5, 0.28);
    let lift = rh / steps as f64;
    let sides: Vec<Side> = (0..4).map(|k| {
        let (a, b) = (bot[k], bot[(k + 1) % 4]);
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        let dir = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        let n = (len / bay).round().max(1.0) as i32;
        Side { a, len, dir, out: [dir[1], -dir[0]], n, door: if o.streets[k] { n >> 1 } else { -1 } }
    }).collect();
    let links: Vec<(usize, f64)> = o.links.iter().map(|&(k, m)| (k, (m - sides[k].a[k % 2]) * sides[k].dir[k % 2])).collect(); // s: in metres along the side
    let mut c = Climb { sw: 2.2, steps, lift, sides, plan: None };
    let mut plan: Option<Plan> = None;
    for sw in [2.2, 1.4] { for k0 in 0..4 {
        if o.shared[k0] || (sw < 2.0 && plan.as_ref().is_some_and(|p| p.score < 10.0)) { continue } // the narrow stair only when the wide one finds no good place
        let mut path = vec![];
        let mut k = k0;
        while path.len() < 4 && !o.shared[k] { path.push(k); k = (k + 1) % 4; }
        let late = if path.len() > 1 { (c.sides[k0].len - steps as f64 * 0.15).max(0.0) } else { 0.0 }; // a start partway along makes the stairs turn a corner
        for s0 in if late == 0.0 { vec![0.0] } else { vec![0.0, late] } {
            let total: f64 = path.iter().map(|&k| c.sides[k].len).sum();
            let mut tread = (0.32f64).min((total - s0) / steps as f64);
            let fits = |tread: f64| path.iter().enumerate().map(|(m, &k)| ((c.sides[k].len - if m > 0 { 0.0 } else { s0 }) / tread + 1e-6).floor()).sum::<f64>();
            while tread >= min && fits(tread) < steps as f64 { tread *= 0.97; }
            if tread < min { continue } // too steep: a ladder, not stairs
            let f = c.flight(&path, s0, tread);
            let end = f.last().unwrap().k;
            if c.sides[(end + 1) % 4].len < sw + 0.3 && !o.shared[(end + 2) % 4] { continue } // the roof they lead to is shorter than they are wide
            let mut bad = 0.0;
            for st in &f {
                let Side { a, len, dir, out, n, door } = c.sides[st.k];
                if (((st.s + tread / 2.0) / len) * n as f64).floor() == door as f64 && (st.i + 1) as f64 * lift < 2.6 { bad += 1.0; } // a step low in front of a door blocks it
                if links.iter().any(|&(k, s)| k == st.k && (s - st.s).abs() < 2.0) { bad += 1.0; }
                let w = st.s + tread / 2.0; // nor stand where there is no room to pass beside it: weighs 100, such stairs block the way
                if room.is_some_and(|room| !room(a[0] + dir[0] * w + out[0] * (sw + 1.2), a[1] + dir[1] * w + out[1] * (sw + 1.2))) { bad += 10.0; }
            }
            let score = bad * 10.0 - tread + if (s0 > 0.0) != wrap { 3.0 } else { 0.0 } + if sw < 2.0 { 1.0 } else { 0.0 };
            if plan.as_ref().is_none_or(|p| score < p.score) { plan = Some(Plan { path: path.clone(), s0, tread, score, sw }); }
        }
    } }
    c.sw = plan.as_ref().map_or(2.2, |p| p.sw);
    c.plan = plan;
    c
}

pub struct Piece { pub r: R, pub free: f64, pub piece: usize, pub o: Opts, score: f64 }
pub struct Pont { pub a: usize, pub b: usize, pub k: usize, pub m: f64, pub p: [f64; 2], pub q: [f64; 2], pub ra: f64, pub rb: f64 } // a, b: indices in the pieces
// room beside the stairs: walkable ground that is no house and no bridge
pub fn room(c: &Carte) -> impl Fn(f64, f64) -> bool + '_ { move |x, z| c.cell_at(x, z).is_some_and(|c| Carte::walkable(c) && c.ty != "house" && c.ty != "bridge") }

pub fn layout(c: &Carte, inside: impl Fn(&Case) -> bool, salt: i32) -> (Vec<Piece>, Vec<Pont>) {
    let at = |i: i32, j: i32| c.at(i, j);
    let idx = |x: &Case| x.j * super::carte::N + x.i;
    let mut seen = vec![false; c.cells.len()];
    let mut rects: Vec<Piece> = vec![];
    for cc in &c.cells {
        if cc.ty != "house" || seen[idx(cc)] || !inside(cc) { continue }
        let mut group: Vec<&Case> = vec![cc];
        seen[idx(cc)] = true;
        let mut g = 0;
        while g < group.len() {
            for [a, b] in DIRS {
                if let Some(n) = at(group[g].i as i32 + a, group[g].j as i32 + b) {
                    if n.ty == "house" && n.block == cc.block && !group.iter().any(|x| std::ptr::eq(*x, n)) { group.push(n); seen[idx(n)] = true; }
                }
            }
            g += 1;
        }
        let ingroup = |n: Option<&Case>| n.is_some_and(|n| group.iter().any(|x| std::ptr::eq(*x, n)));
        let (imin, imax) = (group.iter().map(|g| g.i).min().unwrap(), group.iter().map(|g| g.i).max().unwrap());
        let (jmin, jmax) = (group.iter().map(|g| g.j).min().unwrap(), group.iter().map(|g| g.j).max().unwrap());
        let narrow = imin == imax || jmin == jmax; // one cell wide: a low annex, not a tower
        let storeys = if narrow { 1 } else if hash(cc.i as i32, cc.j as i32) < 0.4 { 3 } else { 2 };
        let stucco = STUCCO[(hash(cc.j as i32, cc.i as i32) * STUCCO.len() as f64).floor() as usize];
        let roof = cc.block.map_or(0, |(bx, bz, _)| roof_of(bx, bz));
        let mut left: Vec<&Case> = group.clone();
        let has = |left: &Vec<&Case>, i: i32, j: i32| at(i, j).is_some_and(|n| left.iter().any(|x| std::ptr::eq(*x, n)));
        let piece = rects.last().map_or(0, |r| r.piece + 1);
        let mut sorted = group.clone();
        sorted.sort_by_key(|g| (g.j, g.i));
        for s in sorted {
            if !left.iter().any(|x| std::ptr::eq(*x, s)) { continue }
            let (si, sj) = (s.i as i32, s.j as i32);
            let mut i1 = si;
            while has(&left, i1 + 1, sj) { i1 += 1; }
            let mut j1 = sj;
            while (si..=i1).all(|i| has(&left, i, j1 + 1)) { j1 += 1; }
            left.retain(|x| !((x.j as i32) >= sj && (x.j as i32) <= j1 && (x.i as i32) >= si && (x.i as i32) <= i1));
            let side = |k: usize| { let mut out = vec![]; for j in sj..=j1 { for i in si..=i1 { if (k == 0 && j == sj) || (k == 2 && j == j1) || (k == 1 && i == i1) || (k == 3 && i == si) { out.push(at(i + DIRS[k][0], j + DIRS[k][1])) } } } out };
            let shared = [0, 1, 2, 3].map(|k| side(k).into_iter().all(|n| ingroup(n)));
            let streets = [0, 1, 2, 3].map(|k| { let out = side(k); let n = out[out.len() >> 1]; !shared[k] && n.is_some_and(|n| Carte::walkable(n) && n.ty != "house") });
            let e = at(i1, j1).unwrap();
            let r = R { x0: s.x - M / 2.0, z0: s.z - M / 2.0, x1: e.x + M / 2.0, z1: e.z + M / 2.0 };
            let free = (0..4).map(|k| if shared[k] { 0.0 } else if k % 2 == 1 { r.z1 - r.z0 } else { r.x1 - r.x0 }).sum();
            rects.push(Piece { r, free, piece, o: Opts { storeys, stucco, roof, seed: si * 101 + sj + salt, shared, streets, links: vec![], stairs: false }, score: 0.0 });
        }
    }
    // facing sides of two pieces at most a storey apart, one of 2 storeys or more, with only street between: a bridge on some of them, at most two a piece;
    // a piece whose stairs would fill a street anywhere gets a bridge when it can: the stairs of the house across serve it
    let room = room(c);
    for x in rects.iter_mut() { x.score = climb(&x.r, &x.o, Some(&room)).plan.map_or(999.0, |p| p.score); }
    let cramped = |rects: &Vec<Piece>, piece: usize| rects.iter().all(|x| x.piece != piece || x.score >= 10.0);
    let mut near: Vec<Pont> = vec![];
    for (ia, a) in rects.iter().enumerate() { for (ib, b) in rects.iter().enumerate() { for k in [1usize, 2] { // A's east side facing B's west, or A's south facing B's north
        let ax = k != 1;
        let (a1, b0) = if ax { (a.r.z1, b.r.z0) } else { (a.r.x1, b.r.x0) };
        let lo = if ax { a.r.x0.max(b.r.x0) } else { a.r.z0.max(b.r.z0) };
        let hi = if ax { a.r.x1.min(b.r.x1) } else { a.r.z1.min(b.r.z1) };
        if a.piece == b.piece || a.o.storeys.max(b.o.storeys) < 2 || a.o.storeys.abs_diff(b.o.storeys) > 1 || a.o.shared[k] || b.o.shared[(k + 2) % 4] || hi - lo < 3.0 || b0 - a1 < 2.0 || b0 - a1 > 9.0 { continue }
        let m = lo + 1.5 + hash(a.o.seed, b.o.seed) * (hi - lo - 3.0);
        let between = |u: f64| (if ax { c.cell_at(m, u) } else { c.cell_at(u, m) }).is_some_and(|c| c.ty == "house");
        if (0..(b0 - a1).round() as i32).any(|j| between(a1 + 0.5 + j as f64)) { continue }
        let deep = |x: &Piece, s: usize| x.o.shared[(s + 2) % 4] || (if ax { x.r.z1 - x.r.z0 } else { x.r.x1 - x.r.x0 }) >= 2.5; // user 04/12: a bridge lands on a roof deeper than it is wide
        if !deep(a, k) || !deep(b, (k + 2) % 4) { continue }
        let (fa, fb) = (frame(&a.r, &a.o), frame(&b.r, &b.o));
        let (p, q) = if ax { ([m, fa.top[2][1]], [m, fb.top[0][1]]) } else { ([fa.top[1][0], m], [fb.top[0][0], m]) };
        if (q[0] - p[0]).hypot(q[1] - p[1]) < ((fa.r - fb.r).abs() / 0.27).round() * 0.3 + 1.0 { continue } // room for the steps between two heights
        near.push(Pont { a: ia, b: ib, k, m, p, q, ra: fa.r, rb: fb.r });
    } } }
    let mut root: Vec<usize> = (0..rects.len()).collect();
    fn find(root: &mut Vec<usize>, k: usize) -> usize { if root[k] == k { k } else { let r = find(root, root[k]); root[k] = r; r } }
    let (mut joined, mut count, mut bridges, mut skip) = (std::collections::HashSet::new(), std::collections::HashMap::<usize, i32>::new(), vec![], false); // past the cramped pieces, every other candidate only
    near.sort_by(|x, y| hash(rects[x.a].o.seed, 7).partial_cmp(&hash(rects[y.a].o.seed, 7)).unwrap());
    for b in near {
        let (pa, pb) = (rects[b.a].piece, rects[b.b].piece);
        let key = (pa.min(pb), pa.max(pb));
        if joined.contains(&key) || *count.get(&pa).unwrap_or(&0) > 1 || *count.get(&pb).unwrap_or(&0) > 1 { continue }
        if !cramped(&rects, pa) && !cramped(&rects, pb) { skip = !skip; if !skip { continue } }
        joined.insert(key);
        for p in [pa, pb] { *count.entry(p).or_insert(0) += 1; }
        rects[b.a].o.links.push((b.k, b.m));
        rects[b.b].o.links.push(((b.k + 2) % 4, b.m));
        let (ra, rb) = (find(&mut root, b.a), find(&mut root, b.b));
        root[ra] = rb;
        bridges.push(b);
    }
    // a stairway per set of pieces joined by bridges, where it fits best, the bridges known; none rather than one blocking an alley: those roofs stay out of reach
    let rank: Vec<f64> = rects.iter().map(|x| climb(&x.r, &x.o, Some(&room)).plan.map_or(999.0, |p| p.score) - x.free * 0.01).collect();
    let mut best: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for (n, x) in rects.iter().enumerate() {
        let first = rects.iter().position(|y| y.piece == x.piece).unwrap();
        let c = find(&mut root, first);
        if best.get(&c).is_none_or(|&b| rank[n] < rank[b]) { best.insert(c, n); }
    }
    for n in 0..rects.len() { rects[n].o.stairs = best.values().any(|&b| b == n) && rank[n] < 100.0; }
    (rects, bridges)
}

#[cfg(test)]
mod tests {
    use super::*;
    // the same JSON, numbers within 1e-9 (the JS writes 2 where Rust writes 2.0)
    pub fn pareil(a: &serde_json::Value, b: &serde_json::Value) -> bool {
        use serde_json::Value::*;
        match (a, b) {
            (Number(x), Number(y)) => (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() < 1e-9,
            (Array(x), Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| pareil(x, y)),
            _ => a == b,
        }
    }
    #[test]
    fn ville_comme_le_js() {
        // the town's plan (town.js: layout of the cells strictly inside ±55 m, SALT 50) against temoins/kit.json
        let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/kit.json")).unwrap()).unwrap();
        let c = Carte::new();
        let (rects, bridges) = layout(&c, |c| c.x > -55.0 && c.x < 55.0 && c.z > -55.0 && c.z < 55.0, 50);
        let f = |v: &serde_json::Value| v.as_f64().unwrap();
        let js = j["layout"]["rects"].as_array().unwrap();
        assert_eq!(rects.len(), js.len());
        let room = room(&c);
        for (x, e) in rects.iter().zip(js) {
            let o = &x.o;
            let mine = serde_json::json!([[x.r.x0, x.r.z0, x.r.x1, x.r.z1], x.free, x.piece, o.storeys, o.stucco, o.roof, o.seed, o.shared, o.streets, o.links.iter().map(|l| serde_json::json!([l.0, l.1])).collect::<Vec<_>>(), o.stairs]);
            assert!(pareil(&mine, &e[0]), "pièce {mine} {}", e[0]);
            let cl = climb(&x.r, o, Some(&room));
            let p = cl.plan.as_ref().map(|p| serde_json::json!([p.path, p.s0, p.tread, p.score, p.sw]));
            let p = p.unwrap_or(serde_json::Value::Null);
            assert!(cl.steps as f64 == f(&e[1][0]) && (cl.lift - f(&e[1][1])).abs() < 1e-12 && pareil(&p, &e[1][2]), "escalier {p} {}", e[1]);
        }
        let jb = j["layout"]["bridges"].as_array().unwrap();
        assert_eq!(bridges.len(), jb.len());
        for (b, e) in bridges.iter().zip(jb) { let mine = serde_json::json!([b.a, b.b, b.k, b.m, b.p, b.q, b.ra, b.rb]); assert!(pareil(&mine, e), "pont {mine} {e}"); }
    }
}
