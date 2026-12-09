// vignette.js route/ways/node: a bot's way over the 2 m cells, half a cell at a time by the walker's own rule (can, groundAt), never into lava, void or falls, up by the jumpers.
// A* by buckets, cost 1 a step; a node is a cell at a height for a body that tall, its ways kept once found (the world stands still).
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};
use crate::marche::sol::Sol;

pub struct Noeud { pub c: usize, pub x: f32, pub z: f32, pub y: f32, next: Option<Vec<usize>> }

#[derive(Resource, Default)]
pub struct Chemins { pub n: Vec<Noeud>, cle: HashMap<(u32, usize, i64), usize>, pub tremplin: HashMap<usize, usize> }

const SOUFFLE: usize = 6000; // out of breath: the way to the nearest node reached (the JS also stops at 4 ms; a frame here is not the browser's)

impl Chemins {
    pub fn new(sol: &Sol) -> Chemins {
        let tremplin = sol.tremplins.iter().enumerate().filter_map(|(k, p)| sol.case(p.x, p.z).map(|c| (c, k))).collect(); // padOf: the last pad of a cell, as a JS Map
        Chemins { tremplin, ..default() }
    }
    fn noeud(&mut self, sol: &Sol, c: usize, y: f32, tall: u32) -> usize {
        let k = (tall, c, (y as f64 * 2.0 + 0.5).floor() as i64); // Math.round
        if let Some(&n) = self.cle.get(&k) { return n; }
        let (x, z) = sol.centre(c);
        self.n.push(Noeud { c, x, z, y, next: None });
        self.cle.insert(k, self.n.len() - 1);
        self.n.len() - 1
    }
    fn ways(&mut self, sol: &Sol, n: usize, tall: u32) -> Vec<usize> {
        if let Some(w) = &self.n[n].next { return w.clone(); }
        let (nx, nz, ny, c) = (self.n[n].x, self.n[n].z, self.n[n].y, self.n[n].c);
        let h = tall as f32 / 4.0;
        let mut out = vec![];
        for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let (mx, mz) = (nx + dx, nz + dz);
            let Some(to) = sol.case(nx + dx * 2.0, nz + dz * 2.0) else { continue };
            let (tx, tz) = sol.centre(to);
            if sol.deep(mx, mz) || sol.deep(tx, tz) || !sol.can(mx, mz, ny, (nx, nz), h, false) { continue; }
            let y = sol.ground_at(mx, mz, ny);
            if sol.can(tx, tz, y, (nx, nz), h, false) { let g = sol.ground_at(tx, tz, y); out.push(self.noeud(sol, to, g, tall)); }
        }
        if let Some(&p) = self.tremplin.get(&c) {
            let p = &sol.tremplins[p];
            if let Some(to) = sol.case(p.tx, p.tz) { let g = sol.ground_at(p.tx, p.tz, f32::INFINITY); out.push(self.noeud(sol, to, g, tall)); }
        }
        self.n[n].next = Some(out.clone());
        out
    }
    // from (x, z) standing at gy, `height` tall, toward (tx, tz): the nodes, or None (off the map, or nowhere to go)
    pub fn route(&mut self, sol: &Sol, (x, z, gy, height): (f32, f32, f32, f32), tx: f32, tz: f32) -> Option<Vec<usize>> {
        let tall = (height * 4.0).ceil() as u32;
        let (here, goal) = (sol.case(x, z)?, sol.case(tx, tz)?);
        let (gx, gz) = sol.centre(goal);
        let start = self.noeud(sol, here, gy, tall);
        let left = |s: &Chemins, n: usize| ((s.n[n].x - gx).abs() + (s.n[n].z - gz).abs()) / 2.0;
        let (mut cost, mut prev, mut done) = (HashMap::from([(start, 0u32)]), HashMap::<usize, usize>::new(), HashSet::new());
        let mut open: Vec<Vec<usize>> = vec![vec![start]];
        let (mut end, mut seen, mut f) = (start, 0, 0);
        while f < open.len() && self.n[end].c != goal && seen < SOUFFLE {
            let mut i = 0;
            while i < open[f].len() { // the bucket grows as it is walked, as a JS for…of
                let n = open[f][i];
                i += 1;
                if !done.insert(n) { continue; }
                if left(self, n) < left(self, end) { end = n; }
                seen += 1;
                if self.n[n].c == goal || seen >= SOUFFLE { break; }
                let g = cost[&n] + 1;
                for m in self.ways(sol, n, tall) {
                    if g < *cost.get(&m).unwrap_or(&u32::MAX) {
                        cost.insert(m, g);
                        prev.insert(m, n);
                        let b = (g as f32 + left(self, m)).round() as usize;
                        if open.len() <= b { open.resize(b + 1, vec![]); }
                        open[b].push(m);
                    }
                }
            }
            f += 1;
        }
        if end == start { return None; }
        let mut path = vec![end];
        while let Some(&p) = prev.get(path.last().unwrap()) { path.push(p); }
        path.reverse();
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    // TOHU_MARCHE=<folder of exporter-marche.mjs's routes.json>: the JS's ways, from each bot to random cells, three sizes, met in the same order
    #[test]
    fn routes_comme_le_js() {
        let Ok(dir) = crate::reglages::temoin("TOHU_MARCHE") else { return };
        #[derive(serde::Deserialize)]
        struct R { x: f32, z: f32, gy: f32, height: f32, tx: f32, tz: f32, path: Option<Vec<[f32; 3]>> }
        let sol = crate::marche::sol::Sol::lire(&format!("{}/marche.json", crate::ASSETS));
        let rs: Vec<R> = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/routes.json")).unwrap()).unwrap();
        let mut ch = super::Chemins::new(&sol);
        let mut faux = 0;
        for (k, r) in rs.iter().enumerate() {
            let got: Option<Vec<[f32; 3]>> = ch.route(&sol, (r.x, r.z, r.gy, r.height), r.tx, r.tz).map(|p| p.iter().map(|&n| [ch.n[n].x, ch.n[n].z, ch.n[n].y]).collect());
            let same = match (&got, &r.path) { (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (0..3).all(|i| (p[i] - q[i]).abs() < 0.01)), (None, None) => true, _ => false };
            if !same { faux += 1; eprintln!("  chemin {k} : js {} nœuds, rust {}", r.path.as_ref().map_or(0, |p| p.len()), got.as_ref().map_or(0, |p| p.len())); }
        }
        eprintln!("{} chemins, {faux} faux", rs.len());
        assert_eq!(faux, 0);
    }
}
