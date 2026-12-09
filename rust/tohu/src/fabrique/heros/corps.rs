// The 8 playable species with no polygon (poc/corps.js before): each piece a list of primitives (ellipsoids, rounded boxes, cones, capsules, bands) on the rig of
// especes.rs (torso at the hip, head, two arms, two legs, tail, weapon), written as GLSL signed distances the hero shader sphere-traces. Change a body here:
// ecrire_heros (mod.rs) writes its shaders and its numbers again. Arms and legs are written for the left side (+x), mirrored for the right; the weapon in the right hand (arm0, -x)
use super::super::lisse::hypot;
use std::f64::consts::PI;

pub type V3 = [f64; 3];
pub type M3 = [[f64; 3]; 3];
pub type Boule = (V3, f64); // a ball: centre, radius

// ---- little 3D maths, for placing primitives (three.js's order: scale, then the ops one after the other), as the JS's: same sums in the same order
fn rot(ax: char, a: f64) -> M3 {
    let (c, s) = (a.cos(), a.sin());
    match ax { 'x' => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]], 'y' => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]], _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]] }
}
fn mul(a: &M3, b: &M3) -> M3 { std::array::from_fn(|i| std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j])) }
fn app(a: &M3, v: V3) -> V3 { std::array::from_fn(|i| a[i][0] * v[0] + a[i][1] * v[1] + a[i][2] * v[2]) }
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sc(v: V3, k: f64) -> V3 { v.map(|x| x * k) }
fn nrm(v: V3) -> V3 { let l = hypot(&v); v.map(|x| x / l) }
fn crs(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub const I3: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
#[derive(Clone, Copy)]
pub enum Op { T(V3), R(char, f64) }
fn mv(x: f64, y: f64, z: f64) -> Op { Op::T([x, y, z]) }
fn rx(a: f64) -> Op { Op::R('x', a) }
fn ry(a: f64) -> Op { Op::R('y', a) }
fn rz(a: f64) -> Op { Op::R('z', a) }
fn place(ops: &[Op]) -> (V3, M3) {
    let (mut c, mut m) = ([0.0; 3], I3);
    for o in ops { match *o { Op::T(t) => c = add(c, t), Op::R(ax, a) => { let r = rot(ax, a); c = app(&r, c); m = mul(&r, &m); } } }
    (c, m)
}
fn tf(ops: &[Op], p: V3) -> V3 { ops.iter().fold(p, |v, o| match *o { Op::T(t) => add(v, t), Op::R(ax, a) => app(&rot(ax, a), v) }) }
// a point on a body's front (or back, side -1), to stud it
fn ell_z(c: V3, r: V3, x: f64, y: f64, side: f64) -> f64 { c[2] + side * r[2] * (1.0 - ((x - c[0]) / r[0]).powi(2) - ((y - c[1]) / r[1]).powi(2)).max(0.0).sqrt() }

// ---- the primitives. m: a colour's name in the species' palette; k: how wide it melts into what is before it (times the Fondu slider); x2: mirrored in x
#[derive(Clone, Copy, PartialEq)]
pub enum Sorte { E, B, Y, R, N, F }
#[derive(Clone)]
pub struct Prim {
    pub t: Sorte, pub m: &'static str, pub k: f64, pub c: V3, pub mm: Option<M3>,
    pub r: V3, pub h: V3, pub rd: f64, pub rt: f64, pub rb: f64, pub hh: f64, pub sz: f64, pub a: V3, pub b: V3, pub r0: f64, pub r1: f64, pub flat: Option<f64>, pub fz: f64,
    pub hw: f64, pub th: f64, pub front: Option<f64>, pub x2: bool, pub eye: bool, pub xs: Option<f64>, pub xf: bool, pub hand: bool, pub dig: bool,
    pub grin: Option<Box<Prim>>, pub fname: String, pub at: V3, pub tilt: f64, pub fballs: Vec<Boule>,
}
impl Prim {
    fn new(t: Sorte, m: &'static str, k: f64, ops: Option<&[Op]>) -> Prim {
        let (c, mm) = match ops { Some(o) => { let (c, m) = place(o); (c, Some(m)) } None => ([0.0; 3], None) };
        Prim { t, m, k, c, mm, r: [0.0; 3], h: [0.0; 3], rd: 0.0, rt: 0.0, rb: 0.0, hh: 0.0, sz: 1.0, a: [0.0; 3], b: [0.0; 3], r0: 0.0, r1: 0.0, flat: None, fz: 0.0,
            hw: 0.0, th: 0.0, front: None, x2: false, eye: false, xs: None, xf: false, hand: false, dig: false, grin: None, fname: String::new(), at: [0.0; 3], tilt: 0.0, fballs: vec![] }
    }
    fn k(mut self, k: f64) -> Prim { self.k = k; self }
    fn x2(mut self) -> Prim { self.x2 = true; self }
    fn eye(mut self) -> Prim { self.eye = true; self }
    fn xs(mut self, v: f64) -> Prim { self.xs = Some(v); self }
    fn xf(mut self) -> Prim { self.xf = true; self }
    fn hand(mut self) -> Prim { self.hand = true; self }
    fn dig(mut self) -> Prim { self.dig = true; self }
    fn flat(mut self, v: f64) -> Prim { self.flat = Some(v); self }
    fn fz(mut self, v: f64) -> Prim { self.fz = v; self }
    fn sz(mut self, v: f64) -> Prim { self.sz = v; self }
    fn front(mut self, v: f64) -> Prim { self.front = Some(v); self }
    // grin: the primitive moved in the leer's program only (an ellipsoid's radii and centre, a cone's ends)
    fn grin_e(mut self, r: V3, c: V3) -> Prim { let mut g = self.clone(); g.r = r; g.c = c; self.grin = Some(Box::new(g)); self }
    fn grin_r(mut self, a: V3, b: V3) -> Prim { let mut g = self.clone(); g.a = a; g.b = b; self.grin = Some(Box::new(g)); self }
}
fn e(r: V3, m: &'static str, ops: &[Op]) -> Prim { Prim { r, ..Prim::new(Sorte::E, m, 0.03, Some(ops)) } } // ellipsoid
fn s0(r: f64, m: &'static str, c: V3) -> Prim { e([r, r, r], m, &[mv(c[0], c[1], c[2])]) } // ball
fn bx(w: f64, h: f64, d: f64, m: &'static str, ops: &[Op]) -> Prim { Prim { h: [w / 2.0, h / 2.0, d / 2.0], rd: w.min(h).min(d) * 0.25, ..Prim::new(Sorte::B, m, 0.0, Some(ops)) } } // rounded box, as kit.js's B
fn y(rt: f64, rb: f64, h: f64, m: &'static str, ops: &[Op]) -> Prim { Prim { rt, rb, hh: h / 2.0, ..Prim::new(Sorte::Y, m, 0.0, Some(ops)) } } // cylinder or cone frustum, as THREE's
fn rc(a: V3, b: V3, r0: f64, r1: f64, m: &'static str) -> Prim { Prim { a, b, r0, r1, ..Prim::new(Sorte::R, m, 0.0, None) } } // a cone with a ball at each end; flat: squashed to a slab of that half thickness at z = fz
fn band(hw: f64, th: f64, m: &'static str, ops: &[Op]) -> Prim { Prim { hw, th, ..Prim::new(Sorte::N, m, 0.0, Some(ops)) } } // a band hugging what the piece has so far (belts, sashes); front: only where z > front·|x|
fn chain(pts: &[V3], r0: f64, r1: f64, m: &'static str, k: f64) -> Vec<Prim> {
    let n = (pts.len() - 1) as f64;
    (1..pts.len()).map(|i| { let kk = (i - 1) as f64; rc(pts[i - 1], pts[i], r0 + ((r1 - r0) * kk) / n, r0 + ((r1 - r0) * (kk + 1.0)) / n, m).k(k) }).collect()
}
fn cone(r: f64, h: f64, m: &'static str, ops: &[Op]) -> Prim { rc(tf(ops, [0.0, -h / 2.0, 0.0]), tf(ops, [0.0, h / 2.0, 0.0]), r, r * 0.12, m) }
// n digits from a hand at h, spread across x, reaching (dx·offset, dy, dz): sticks, and a nail at each tip when nail = (radius, length, colour)
fn digits(h: V3, n: usize, spread: f64, [dx, dy, dz]: V3, r: f64, m: &'static str, nail: Option<(f64, f64, &'static str)>) -> Vec<Prim> {
    (0..n).flat_map(|k| {
        let f = k as f64 - (n as f64 - 1.0) / 2.0;
        let a = [h[0] + f * spread, h[1], h[2]];
        let t = [a[0] + f * dx, a[1] + dy, a[2] + dz];
        let d = [f * dx, dy, dz];
        let l = hypot(&d);
        let mut v = vec![rc(a, t, r, r * 0.75, m).k(0.01).dig()];
        if let Some((nr, nl, nm)) = nail { v.push(rc(t, add(t, d.map(|x| (x / l) * nl)), nr, nr * 0.15, nm).dig()); }
        v
    }).collect()
}
// the hand that holds the weapon, closed on it (« une lance ou un objet se tiennent par les doigts »), in arm0's frame (the right arm, the weapon's parent).
// at: the grip, in the weapon's frame; big_r: the handle's radius; ax: the handle's axis, a fist round it (fingers curled round, the thumb across them);
// no ax: a cup round a ball of radius big_r (the varan's fire), claws spread round it. c, tilt: the frog's gourd brought into the paw in the eye
#[derive(Clone)]
pub struct Poigne { pub at: V3, pub ax: Option<V3>, pub big_r: f64, pub n: usize, pub r: f64, pub spread: f64, pub m: &'static str, pub nail: Option<(f64, f64, &'static str)>, pub c: V3, pub tilt: f64 }
fn grip(g: &Poigne, wr: &M3, wp: V3) -> Vec<Prim> {
    let c0 = add(app(wr, g.at), wp);
    let r = g.r;
    let mut out = vec![];
    let seg = |out: &mut Vec<Prim>, pts: &[V3], r0: f64, r1: f64, k: f64| out.extend(chain(pts, r0, r1, g.m, k));
    let nail = |out: &mut Vec<Prim>, p: V3, q: V3| if let Some((nr, nl, nm)) = g.nail { out.push(rc(q, add(q, sc(nrm(add(q, sc(p, -1.0))), nl)), nr, nr * 0.15, nm)); };
    if let Some(ax) = g.ax {
        let a = nrm(app(wr, ax));
        let u = nrm(add([0.0, 1.0, 0.0], sc(a, -a[1])));
        let mut v = nrm(crs(a, u));
        if v[0] < 0.0 { v = sc(v, -1.0); } // u: to the wrist; v: to the body (+x): a right hand (the other way read as a left one)
        let rr = g.big_r + r * 0.95;
        let at = |o: f64, th: f64, k: f64| add(add(c0, sc(a, o)), add(sc(u, rr * k * th.cos()), sc(v, rr * k * th.sin())));
        let span = (g.spread * (g.n as f64 - 1.0)) / 2.0;
        // the back of the fist, thick at the thumb, thinning to the little finger (its round end there read as a thumb at the back: « le pouce est devant »)
        out.push(rc(add(at(-span, 0.0, 1.3), sc(a, r * 0.5)), add(at(span, 0.0, 1.45), sc(a, r * 0.4)), r * 1.1, r * 1.7, g.m).k(0.02));
        for k in 0..g.n {
            let o = -span + k as f64 * g.spread;
            let p: Vec<V3> = [0.35, 1.3, 2.25, 3.1].iter().map(|&th| at(o, th, 1.0)).collect();
            seg(&mut out, &p, r, r * 0.85, 0.012);
            nail(&mut out, p[2], p[3]);
        }
        let t: Vec<V3> = [[0.0, 1.25], [-0.9, 1.05], [-1.8, 1.0], [-2.6, 1.0]].iter().map(|&[th, k]| at(span + g.spread * 0.95, th, k)).collect(); // the thumb, round the other way at the tip's end
        seg(&mut out, &t, r * 1.2, r * 0.95, 0.012);
        nail(&mut out, t[2], t[3]);
    } else {
        let u = nrm([0.0, 1.0, -0.5]);
        let e1 = nrm(crs(u, [1.0, 0.0, 0.0]));
        let e2 = crs(u, e1);
        let rr = g.big_r + r;
        out.push(s0(r * 2.2, g.m, add(c0, sc(u, rr + r * 0.6))).k(0.02)); // the palm over the ball
        for k in 0..g.n { // the claws down round it to just over its middle, spread over the half away from the eye (« le doigt du milieu traverse la fiole »)
            let ph = -1.08 + (k as f64 / (g.n as f64 - 1.0)) * PI;
            let d = add(sc(e1, ph.cos()), sc(e2, ph.sin()));
            let p: Vec<V3> = [0.3, 0.75, 1.12, 1.42].iter().map(|&th: &f64| add(c0, add(sc(u, rr * th.cos()), sc(d, rr * th.sin())))).collect();
            seg(&mut out, &p, r, r * 0.8, 0.012);
            nail(&mut out, p[2], p[3]);
        }
    }
    out
}

// ---- the palette: linear colours, and per colour: gloss, fur (light wraps, fuzzy rim), glow. Shared by all species, in this order: the GLSL's PAL and PROP
pub struct Palette { pub pal: Vec<V3>, pub prop: Vec<V3> }
fn lin(hex: &str) -> V3 { [1, 3, 5].map(|i| (u32::from_str_radix(&hex[i..i + 2], 16).unwrap() as f64 / 255.0).powf(2.2)) }
pub type Couleurs = Vec<(&'static str, usize)>;
impl Palette {
    fn new() -> Palette { Palette { pal: vec![[0.0; 3], [0.0; 3], [0.0; 3], lin("#9A1E2C"), lin("#F0E6D0")], prop: vec![[0.0; 3], [0.0; 3], [0.0; 3], [0.7, 0.0, 0.0], [0.3, 0.0, 0.0]] } } // 1 grass, 2 plinth, 3 wound, 4 bone
    fn ajouter(&mut self, cols: &[(&'static str, &str, f64, f64, f64)]) -> Couleurs {
        cols.iter().map(|&(n, hex, g, f, e)| { self.pal.push(lin(hex)); self.prop.push([g, f, e]); (n, self.pal.len() - 1) }).collect()
    }
}
fn col(cols: &Couleurs, n: &str) -> usize { cols.iter().find(|c| c.0 == n).unwrap_or_else(|| panic!("couleur {n}")).1 }
const WOUND: usize = 3;
const BONE: usize = 4;
const BLACK: &str = "#2A1E3A";
const VIOLET: &str = "#6E5A8A";
const CREAM: &str = "#F2E8D8";
const WOOD: &str = "#7A4A2A";
const STONE: &str = "#8E9AAE";
// the wounds' and deaths' own colours, shared by all. ESS: the essence's fire, in the hero's region colour (EC); T…: the tattoos' own colours (« couleur crotte pour crotte »)
const GM: [(&str, &str, f64, f64, f64); 37] = [("ICE", "#BFEFFF", 0.9, 0.0, 0.25), ("FROST", "#E6F6FF", 0.5, 0.3, 0.12), ("QUILLC", "#3A3040", 0.4, 0.0, 0.0), ("CHAR", "#1C1512", 0.1, 0.0, 0.0),
    ("EMBER", "#FF5A10", 0.0, 0.0, 1.2), ("BRUISE", "#5A3468", 0.2, 0.0, 0.0), ("ACIDB", "#7A8A28", 0.5, 0.0, 0.0), ("ACID", "#9AF060", 0.6, 0.0, 0.8), ("WOODC", WOOD, 0.1, 0.0, 0.0),
    ("GOO", "#6EC032", 0.8, 0.0, 0.15), ("ASH", "#5E5852", 0.0, 0.6, 0.0), ("STONEC", STONE, 0.1, 0.0, 0.0), ("GUTS", "#C8505E", 0.5, 0.0, 0.0), ("EYEWHITE", "#F4F2EE", 0.6, 0.0, 0.0),
    ("XEYE", "#1A1420", 0.3, 0.0, 0.0), ("CRACK", "#2A5A80", 0.6, 0.0, 0.0), ("SCARF", VIOLET, 0.0, 1.0, 0.0), ("SNARL", "#3A1620", 0.2, 0.0, 0.0), ("TEETH", "#F6F4EE", 0.5, 0.0, 0.0),
    ("TONGUE", "#A84860", 0.5, 0.0, 0.0), ("MOUTHR", "#9A2E44", 0.3, 0.0, 0.0), ("BLOODP", "#5A0A16", 0.9, 0.0, 0.0), ("PINSTEEL", "#DDE2EA", 1.0, 0.0, 0.0), ("PINHEAD", "#D11F3C", 0.75, 0.0, 0.0),
    ("TRAW", "#C42A32", 0.6, 0.0, 0.0), ("TMOUST", "#4A2C18", 0.3, 0.0, 0.0), ("TTARGET", "#D8302A", 0.4, 0.0, 0.0), ("TDUNG", "#7B4A22", 0.5, 0.0, 0.0), ("TSNAIL", "#E09A38", 0.5, 0.0, 0.0),
    ("TTHUMB", "#F2C230", 0.4, 0.0, 0.0), ("TEARS", "#9C9AAE", 0.3, 0.0, 0.0), ("XRAY", "#FFD83A", 0.0, 0.0, 0.6), ("BONEX", "#F4FBFF", 0.3, 0.0, 0.9), ("VANISH", "#F0DCFF", 0.0, 0.0, 2.2), ("ESS", "#FFFFFF", 0.0, 0.0, 0.7),
    ("", "", 0.0, 0.0, 0.0), ("", "", 0.0, 0.0, 0.0)];
const NGM: usize = 35;

// ---- the leer of the feats' cards, only in a program built with GRIN 1: the eye on +x the lids close on ([centre], [radii]), the mouth [x, y, width] where the face is the front-most,
// the lids' colour, the brows'; high: brows lower (on the frog's bulbs); big: brows bigger (the walrus', unread at card size); dark: the mouth's colour
pub struct Grin { pub eye: [V3; 2], pub mouth: V3, pub lid: &'static str, pub brow: &'static str, pub big: f64, pub high: f64, pub dark: &'static str }

/// a species' body: where its pivots hang (as especes.rs's At, but the weapon as held by the smooth body), its colours, its pieces as primitives
pub struct Espece {
    pub key: &'static str, pub name: &'static str, pub scale: f64, pub hip: f64, pub leg: [f64; 2], pub head: V3, pub ear: [f64; 4], pub arm: V3, pub tail: V3, pub weapon: [f64; 6],
    pub lift: Option<f64>, pub on_torso: bool, pub wr: V3, pub grip: Option<Poigne>, pub fp_grip: Option<Poigne>, pub cols: Vec<(&'static str, &'static str, f64, f64, f64)>, pub grin: Grin,
    pub torso: Vec<Prim>, pub head_p: Vec<Prim>, pub ear_p: Option<Vec<Prim>>, pub arm_p: Vec<Prim>, pub leg_p: Vec<Prim>, pub tail_p: Option<Vec<Prim>>, pub weapon_p: Vec<Prim>,
}
fn c(n: &'static str, hex: &'static str, g: f64, f: f64, e: f64) -> (&'static str, &'static str, f64, f64, f64) { (n, hex, g, f, e) }
fn base(key: &'static str, name: &'static str, scale: f64, hip: f64, leg: [f64; 2], head: V3, arm: V3, weapon: [f64; 6], wr: V3, grin: Grin) -> Espece {
    Espece { key, name, scale, hip, leg, head, ear: [0.0; 4], arm, tail: [0.0; 3], weapon, lift: None, on_torso: false, wr, grip: None, fp_grip: None, cols: vec![], grin,
        torso: vec![], head_p: vec![], ear_p: None, arm_p: vec![], leg_p: vec![], tail_p: None, weapon_p: vec![] }
}
fn cat(v: Vec<Vec<Prim>>) -> Vec<Prim> { v.concat() }

// the walrus: its harpoon held past its middle (« au milieu minimum »), the fist at 0; the leer: smaller snout, tusks splayed out of its way, roots still in the skin
fn morse() -> Espece {
    let grin = Grin { eye: [[0.12, 0.22, 0.2], [0.03, 0.04, 0.035]], mouth: [0.0, 0.0, 0.26], lid: "skin", brow: "#3A2420", big: 1.6, high: 1.0, dark: "SNARL" };
    Espece {
        grip: Some(Poigne { at: [0.0; 3], ax: Some([0.0, 1.0, 0.0]), big_r: 0.025, n: 4, r: 0.026, spread: 0.046, m: "dark", nail: Some((0.014, 0.04, "ivory")), c: [0.0; 3], tilt: 0.0 }),
        cols: vec![c("skin", "#9A7262", 0.15, 0.0, 0.0), c("dark", "#6E4E44", 0.15, 0.0, 0.0), c("pad", "#C49A86", 0.1, 0.0, 0.0), c("ivory", "#F2EAD6", 0.5, 0.0, 0.0), c("cap", VIOLET, 0.0, 1.0, 0.0),
            c("brim", CREAM, 0.0, 1.0, 0.0), c("strap", "#4A3428", 0.2, 0.0, 0.0), c("wood", WOOD, 0.1, 0.0, 0.0), c("ice", "#9ADCF0", 0.9, 0.0, 0.5), c("eye", BLACK, 1.0, 0.0, 0.0)],
        torso: vec![e([0.42, 0.462, 0.357], "skin", &[mv(0.0, 0.4, 0.0)]), e([0.3, 0.33, 0.165], "pad", &[mv(0.0, 0.36, 0.22)]), band(0.035, 0.02, "strap", &[rz(0.6), mv(0.0, 0.45, 0.0)])],
        head_p: vec![e([0.2625, 0.2375, 0.25], "skin", &[mv(0.0, 0.14, 0.0)]), e([0.11, 0.0935, 0.099], "pad", &[mv(0.075, 0.06, 0.2)]).x2().grin_e([0.08, 0.06, 0.08], [0.06, 0.105, 0.2]),
            rc([0.07, 0.04, 0.25], [0.07, -0.24, 0.25], 0.03, 0.006, "ivory").x2().grin_r([0.17, 0.03, 0.15], [0.27, -0.22, 0.22]),
            s0(0.04, "eye", [0.0, 0.13, 0.27]).k(0.005), e([0.03, 0.04, 0.035], "eye", &[mv(0.12, 0.22, 0.2)]).x2().k(0.0).eye(), y(0.21, 0.25, 0.16, "cap", &[mv(0.0, 0.36, -0.01)]),
            s0(0.07, "cap", [0.0, 0.48, -0.01]).k(0.02), y(0.255, 0.26, 0.05, "brim", &[mv(0.0, 0.29, -0.01)])],
        arm_p: cat(vec![chain(&[[0.0, 0.0, 0.0], [0.06, -0.22, 0.03], [0.06, -0.42, 0.1]], 0.12, 0.085, "skin", 0.03), vec![e([0.115, 0.15, 0.05], "dark", &[mv(0.06, -0.56, 0.12)]).hand()],
            digits([0.06, -0.62, 0.13], 4, 0.04, [0.004, -0.06, 0.02], 0.02, "dark", Some((0.014, 0.04, "ivory")))]),
        leg_p: vec![e([0.16, 0.192, 0.176], "skin", &[mv(0.0, -0.16, 0.0)]), bx(0.24, 0.08, 0.34, "dark", &[mv(0.03, -0.36, 0.07)]).k(0.02)],
        weapon_p: vec![rc([0.0, -1.0, 0.0], [0.0, 0.7, 0.0], 0.025, 0.025, "wood"), y(0.035, 0.035, 0.08, "strap", &[mv(0.0, 0.68, 0.0)]), rc([0.0, 0.73, 0.0], [0.0, 0.96, 0.0], 0.06, 0.006, "ice"),
            bx(0.14, 0.03, 0.03, "ice", &[rz(-0.6), mv(0.05, 0.76, 0.0)]).x2()],
        ..base("morse", "Morse", 1.3, 0.4, [0.18, 0.0], [0.0, 0.8, 0.06], [0.4, 0.58, 0.02], [0.06, -0.5, 0.12, 1.65, 0.0, 0.0], [0.2, 0.11, 0.15], grin)
    }
}
fn manchot() -> Espece {
    let grin = Grin { eye: [[0.08, 0.15, 0.155], [0.06, 0.06, 0.04]], mouth: [0.0, 0.06, 0.26], lid: "black", brow: "#E8E4DC", big: 1.0, high: 1.0, dark: "MOUTHR" };
    Espece {
        cols: vec![c("black", "#1E1A2A", 0.25, 0.0, 0.0), c("white", "#F4F2EE", 0.1, 0.5, 0.0), c("orange", "#E8863A", 0.3, 0.0, 0.0), c("scarf", VIOLET, 0.0, 1.0, 0.0), c("ice", "#B8ECF8", 0.9, 0.0, 0.5), c("eye", BLACK, 1.0, 0.0, 0.0)],
        torso: vec![e([0.28, 0.434, 0.252], "black", &[mv(0.0, 0.4, 0.0)]), e([0.2208, 0.336, 0.168], "white", &[mv(0.0, 0.36, 0.09)]).k(0.02), y(0.15, 0.19, 0.07, "scarf", &[mv(0.0, 0.78, 0.0)]),
            bx(0.14, 0.04, 0.16, "black", &[rx(0.5), mv(0.0, 0.08, -0.26)]).k(0.03)],
        head_p: vec![s0(0.19, "black", [0.0, 0.12, 0.0]), e([0.06, 0.06, 0.03], "white", &[mv(0.08, 0.15, 0.155)]).x2().k(0.0), s0(0.03, "eye", [0.08, 0.15, 0.18]).x2().k(0.0).eye(),
            rc([0.0, 0.08, 0.165], [0.0, 0.08, 0.32], 0.05, 0.008, "orange").k(0.01)],
        arm_p: vec![e([0.032, 0.21, 0.085], "black", &[mv(0.0, -0.2, 0.0), rz(0.18)]).k(0.02), e([0.02, 0.185, 0.062], "white", &[mv(-0.014, -0.21, -0.02), rz(0.18)]).k(0.01)],
        leg_p: vec![y(0.04, 0.05, 0.1, "orange", &[mv(0.0, -0.04, 0.0)]), bx(0.13, 0.04, 0.2, "orange", &[mv(0.0, -0.1, 0.06)]).k(0.02)],
        weapon_p: vec![rc([0.0; 3], [0.0, 0.154, 0.0], 0.05, 0.005, "ice"), rc([0.0; 3], [0.0, -0.154, 0.0], 0.05, 0.005, "ice")],
        ..base("manchot", "Manchot", 0.7, 0.12, [0.1, 0.02], [0.0, 0.8, 0.0], [0.27, 0.62, 0.0], [0.07, -0.4, 0.05, 0.4, 0.0, 0.0], [0.14, 0.05, 0.045], grin)
    }
}
// the fennec: its boomerang turned (weapon ry 2.17) so the branch in its fist runs ahead like a shaft, and set back so the fist ends the forearm (held on the slant, the wrist looked broken)
fn fennec() -> Espece {
    let grin = Grin { eye: [[0.085, 0.2, 0.15], [0.0405, 0.0585, 0.035]], mouth: [0.0, 0.068, 0.21], lid: "fur", brow: "#5A3418", big: 1.0, high: 1.0, dark: "SNARL" };
    Espece {
        ear: [0.1, 0.28, -0.02, 0.35], tail: [0.0, 0.08, -0.15],
        grip: Some(Poigne { at: [0.05, 0.0, -0.03], ax: Some([0.6f64.cos(), 0.0, -0.6f64.sin()]), big_r: 0.032, n: 4, r: 0.017, spread: 0.024, m: "cream", nail: None, c: [0.0; 3], tilt: 0.0 }),
        cols: vec![c("fur", "#DDAA66", 0.0, 1.0, 0.0), c("cream", "#F6E6C8", 0.0, 1.0, 0.0), c("ear", "#E8A890", 0.1, 0.5, 0.0), c("eye", BLACK, 1.0, 0.0, 0.0), c("scarf", VIOLET, 0.0, 1.0, 0.0),
            c("belt", "#6A4028", 0.2, 0.0, 0.0), c("gold", "#E8C050", 0.9, 0.0, 0.0), c("wood", WOOD, 0.15, 0.0, 0.0)],
        torso: vec![e([0.2, 0.22, 0.17], "fur", &[mv(0.0, 0.21, 0.0)]), e([0.13, 0.1625, 0.078], "cream", &[mv(0.0, 0.21, 0.1)]).k(0.02), band(0.03, 0.02, "belt", &[mv(0.0, 0.05, 0.0)]),
            bx(0.08, 0.07, 0.03, "gold", &[mv(0.0, 0.05, ell_z([0.0, 0.21, 0.0], [0.2, 0.22, 0.17], 0.0, 0.05, 1.0) + 0.027)]), y(0.13, 0.17, 0.08, "scarf", &[mv(0.0, 0.4, 0.0)]),
            bx(0.07, 0.2, 0.03, "scarf", &[rz(0.15), mv(0.05, 0.31, -0.15)]).k(0.01), bx(0.07, 0.16, 0.03, "scarf", &[rz(-0.2), mv(-0.02, 0.32, -0.15)]).k(0.01)],
        head_p: vec![e([0.209, 0.1805, 0.19], "fur", &[mv(0.0, 0.16, 0.0)]), rc([0.0, 0.1, 0.13], [0.0, 0.1, 0.35], 0.085, 0.03, "cream").k(0.03), e([0.13, 0.08, 0.09], "cream", &[mv(0.0, 0.09, 0.11)]),
            s0(0.034, "eye", [0.0, 0.115, 0.35]).k(0.005), e([0.0405, 0.0585, 0.035], "eye", &[mv(0.085, 0.2, 0.15)]).x2().k(0.0).eye()],
        ear_p: Some(vec![rc([0.0, 0.02, 0.0], [0.0, 0.36, 0.0], 0.1, 0.015, "fur").flat(0.025), rc([0.0, 0.05, 0.022], [0.0, 0.3, 0.022], 0.065, 0.01, "ear").flat(0.012).fz(0.022)]),
        arm_p: cat(vec![chain(&[[0.0, 0.0, 0.0], [0.04, -0.17, 0.01], [0.05, -0.32, 0.05]], 0.065, 0.045, "fur", 0.03), vec![e([0.05, 0.04, 0.055], "cream", &[mv(0.05, -0.355, 0.065)]).k(0.02).hand(),
            y(0.054, 0.054, 0.028, "gold", &[rx(-0.25), mv(0.047, -0.29, 0.042)])], digits([0.05, -0.38, 0.095], 4, 0.022, [0.004, -0.025, 0.02], 0.017, "cream", None)]),
        leg_p: cat(vec![vec![e([0.1, 0.15, 0.11], "fur", &[mv(0.0, -0.1, 0.0)])], chain(&[[0.0, -0.18, 0.0], [0.0, -0.49, -0.02]], 0.055, 0.04, "fur", 0.03), vec![bx(0.12, 0.07, 0.22, "cream", &[mv(0.0, -0.525, 0.05)]).k(0.02)]]),
        tail_p: Some(vec![s0(0.07, "fur", [0.0; 3]), e([0.114, 0.114, 0.24], "fur", &[rx(-0.25), mv(0.0, 0.0, -0.27)]).k(0.04), e([0.08, 0.08, 0.104], "eye", &[mv(0.0, 0.08, -0.5)]).k(0.02)]),
        weapon_p: [-1.0, 1.0].iter().flat_map(|&s: &f64| vec![bx(0.3, 0.03, 0.07, "wood", &[mv(0.13, 0.0, 0.0), ry(s * 0.6)]), bx(0.06, 0.035, 0.072, "scarf", &[mv(0.2, 0.0, 0.0), ry(s * 0.6)])]).collect(),
        ..base("fennec", "Fennec", 0.86, 0.56, [0.1, 0.0], [0.0, 0.44, 0.0], [0.19, 0.33, 0.0], [0.05, -0.39, 0.007, 0.0, 2.17, 0.0], [0.09, 0.06, 0.09], grin)
    }
}
fn varan() -> Espece {
    let l = [rx(0.35), mv(0.0, 0.28, 0.06)];
    let lo = |ops: &[Op]| [ops, &l[..]].concat();
    let grin = Grin { eye: [[0.1, 0.145, 0.1], [0.035, 0.035, 0.035]], mouth: [0.0, 0.08, 0.16], lid: "scale", brow: "#22261A", big: 1.0, high: 1.0, dark: "SNARL" };
    let tail = [[0.0, 0.0, 0.0], [0.0, -0.2, -0.3], [0.05, -0.42, -0.6], [0.15, -0.5, -0.95], [0.3, -0.52, -1.2]];
    Espece {
        tail: [0.0, 0.04, -0.12], lift: Some(0.9),
        grip: Some(Poigne { at: [0.0; 3], ax: None, big_r: 0.09, n: 4, r: 0.014, spread: 0.0, m: "scale", nail: Some((0.009, 0.04, "claw")), c: [0.0; 3], tilt: 0.0 }),
        cols: vec![c("scale", "#7E8A5A", 0.3, 0.0, 0.0), c("band", "#4E5A3A", 0.3, 0.0, 0.0), c("belly", "#D0C894", 0.2, 0.0, 0.0), c("claw", CREAM, 0.4, 0.0, 0.0), c("sash", VIOLET, 0.0, 1.0, 0.0),
            c("eye", "#E8C040", 1.0, 0.0, 0.2), c("black", BLACK, 1.0, 0.0, 0.0), c("tongue", "#D86078", 0.5, 0.0, 0.0), c("fire", "#A82800", 0.0, 0.0, 0.35), c("flame", "#C06808", 0.0, 0.0, 0.35)],
        torso: cat(vec![vec![e([0.22, 0.341, 0.198], "scale", &l), e([0.153, 0.238, 0.102], "belly", &lo(&[mv(0.0, -0.02, 0.08)])).k(0.02)],
            [-0.2, -0.07, 0.06, 0.19].iter().map(|&t| bx(0.05, 0.07, 0.07, "band", &lo(&[mv(0.0, t, ell_z([0.0; 3], [0.22, 0.34, 0.2], 0.0, t, -1.0))])).k(0.02)).collect(),
            vec![y(0.2, 0.21, 0.08, "sash", &[mv(0.0, 0.06, 0.03)]).sz(0.9), bx(0.1, 0.18, 0.02, "sash", &[mv(0.0, -0.04, 0.22)])]]),
        head_p: vec![e([0.12, 0.114, 0.138], "scale", &[mv(0.0, 0.1, 0.06)]), rc([0.0, 0.07, 0.13], [0.0, 0.07, 0.35], 0.075, 0.048, "scale").k(0.04), bx(0.12, 0.04, 0.22, "belly", &[mv(0.0, 0.025, 0.2)]).k(0.02),
            bx(0.07, 0.03, 0.07, "band", &[rz(-0.25), mv(0.07, 0.19, 0.11)]).x2().k(0.01), s0(0.035, "eye", [0.1, 0.145, 0.1]).x2().k(0.0), bx(0.01, 0.045, 0.02, "black", &[mv(0.134, 0.145, 0.11)]).x2().eye().xs(0.03).xf(),
            s0(0.012, "black", [0.025, 0.09, 0.355]).x2().k(0.0), bx(0.015, 0.008, 0.08, "tongue", &[mv(0.0, 0.03, 0.38)]), bx(0.015, 0.008, 0.07, "tongue", &[ry(0.35), mv(0.015, 0.03, 0.44)]).x2()],
        arm_p: cat(vec![chain(&[[0.0, 0.0, 0.0], [0.03, -0.14, 0.06], [0.03, -0.28, 0.12]], 0.06, 0.045, "scale", 0.03), vec![e([0.0525, 0.0336, 0.042], "scale", &[mv(0.03, -0.31, 0.13)]).k(0.02).hand()],
            digits([0.03, -0.31, 0.13], 4, 0.022, [0.015, -0.06, 0.035], 0.013, "scale", Some((0.009, 0.04, "claw"))),
            vec![y(0.064, 0.064, 0.024, "band", &[rx(0.4), mv(0.015, -0.08, 0.03)]), y(0.053, 0.053, 0.022, "band", &[rx(0.4), mv(0.03, -0.22, 0.095)])]]),
        leg_p: cat(vec![vec![e([0.13, 0.169, 0.156], "scale", &[mv(0.0, -0.08, 0.0)])], chain(&[[0.0, -0.18, 0.02], [0.0, -0.3, 0.1], [0.0, -0.47, 0.04]], 0.07, 0.05, "scale", 0.03),
            vec![bx(0.14, 0.06, 0.2, "scale", &[mv(0.0, -0.47, 0.1)]).k(0.02)], [-1.0, 0.0, 1.0].iter().map(|&k: &f64| rc([k * 0.045, -0.48, 0.19], [k * 0.045, -0.48, 0.27], 0.02, 0.004, "claw")).collect()]),
        tail_p: Some(cat(vec![chain(&tail, 0.14, 0.03, "scale", 0.03), tail[1..4].iter().enumerate().map(|(k, &[x, yy, z])| bx(0.04, 0.05, 0.05, "band", &[mv(x, yy + 0.1 - k as f64 * 0.02, z)]).k(0.01)).collect()])),
        weapon_p: vec![s0(0.09, "fire", [0.0; 3]).k(0.0), rc([0.0, 0.05, 0.0], [0.0, 0.2, 0.0], 0.06, 0.005, "flame").k(0.02)],
        ..base("varan", "Varan", 1.0, 0.5, [0.15, -0.02], [0.0, 0.56, 0.2], [0.22, 0.42, 0.14], [0.03, -0.38, 0.17, 0.0, 0.0, 0.0], [0.09, 0.055, 0.11], grin)
    }
}
fn bouquetin() -> Espece {
    let grin = Grin { eye: [[0.085, 0.2, 0.15], [0.026, 0.034, 0.03]], mouth: [0.0, 0.065, 0.16], lid: "fur", brow: "#4A3828", big: 1.0, high: 1.0, dark: "SNARL" };
    Espece {
        tail: [0.0, 0.1, -0.2],
        cols: vec![c("fur", "#A08262", 0.0, 1.0, 0.0), c("dark", "#6E5440", 0.0, 1.0, 0.0), c("cream", "#EFE2C8", 0.0, 1.0, 0.0), c("horn", "#D8C8A0", 0.3, 0.0, 0.0), c("hoof", "#3A3030", 0.4, 0.0, 0.0),
            c("cloth", VIOLET, 0.0, 0.6, 0.0), c("leather", "#6A4028", 0.2, 0.0, 0.0), c("stone", "#C8A848", 0.1, 0.0, 0.45), c("eye", BLACK, 1.0, 0.0, 0.0)],
        torso: vec![e([0.26, 0.325, 0.221], "fur", &[mv(0.0, 0.3, 0.0)]), e([0.17, 0.221, 0.0935], "cream", &[mv(0.0, 0.28, 0.13)]).k(0.02), band(0.035, 0.02, "cloth", &[rz(-0.6), mv(0.0, 0.32, 0.0)]),
            band(0.03, 0.02, "leather", &[mv(0.0, 0.08, 0.0)])],
        head_p: cat(vec![vec![y(0.09, 0.12, 0.16, "fur", &[mv(0.0, 0.04, 0.0)]).k(0.04), e([0.135, 0.15, 0.1725], "fur", &[mv(0.0, 0.16, 0.04)]).k(0.04), e([0.068, 0.064, 0.115], "cream", &[mv(0.0, 0.1, 0.17)]),
            s0(0.03, "eye", [0.0, 0.12, 0.275]).k(0.005), e([0.026, 0.034, 0.03], "eye", &[mv(0.085, 0.2, 0.15)]).x2().k(0.0).eye(), cone(0.04, 0.14, "dark", &[rx(PI), mv(0.0, 0.0, 0.19)]).k(0.02),
            cone(0.035, 0.12, "dark", &[rz(-1.3), mv(0.15, 0.22, 0.0)]).x2().k(0.01)],
            chain(&[[0.05, 0.27, 0.02], [0.08, 0.42, -0.02], [0.1, 0.53, -0.13], [0.11, 0.55, -0.27], [0.1, 0.48, -0.38]], 0.05, 0.02, "horn", 0.01).into_iter().map(Prim::x2).collect()]),
        arm_p: cat(vec![chain(&[[0.0, 0.0, 0.0], [0.04, -0.2, 0.01], [0.05, -0.38, 0.06]], 0.08, 0.055, "fur", 0.03), vec![e([0.068, 0.0442, 0.068], "cream", &[mv(0.05, -0.37, 0.065)]).k(0.02)],
            [-1.0, 1.0].iter().map(|&d: &f64| e([0.0315, 0.0483, 0.0462], "hoof", &[mv(0.05 + d * 0.022, -0.43, 0.075)]).k(0.01)).collect()]),
        leg_p: cat(vec![vec![e([0.13, 0.195, 0.1495], "fur", &[mv(0.0, -0.14, 0.0)])], chain(&[[0.0, -0.26, 0.02], [0.0, -0.5, -0.06], [0.0, -0.74, 0.0]], 0.07, 0.05, "dark", 0.03),
            vec![y(0.065, 0.085, 0.09, "hoof", &[mv(0.0, -0.775, 0.02)]).k(0.01)]]),
        tail_p: Some(vec![cone(0.06, 0.14, "dark", &[rx(-2.2)]).k(0.02)]),
        weapon_p: vec![bx(0.24, 0.2, 0.22, "stone", &[mv(0.0, -0.06, 0.0)])],
        ..base("bouquetin", "Bouquetin", 1.25, 0.82, [0.13, 0.0], [0.0, 0.6, 0.05], [0.29, 0.52, 0.0], [0.05, -0.5, 0.08, 0.0, 0.3, 0.0], [0.1, 0.075, 0.12], grin)
    }
}
fn chouette() -> Espece {
    let (c0, r0) = ([0.0, 0.32, 0.14], [0.23, 0.299, 0.1265]);
    let grin = Grin { eye: [[0.085, 0.2, 0.235], [0.07, 0.07, 0.035]], mouth: [0.0, 0.035, 0.26], lid: "face", brow: "#4A3628", big: 1.0, high: 1.0, dark: "SNARL" };
    Espece {
        cols: vec![c("feather", "#8A6A50", 0.0, 1.0, 0.0), c("dark", "#5E4636", 0.0, 1.0, 0.0), c("face", "#EADFC8", 0.0, 1.0, 0.0), c("chest", "#D8C6A6", 0.0, 1.0, 0.0), c("beak", "#D8A848", 0.5, 0.0, 0.0),
            c("iris", "#F2B030", 1.0, 0.0, 0.15), c("mantle", VIOLET, 0.0, 1.0, 0.0), c("feet", "#D8B060", 0.2, 0.0, 0.0), c("talon", "#3A3030", 0.5, 0.0, 0.0), c("blade", "#C8D0DA", 1.0, 0.0, 0.0), c("eye", BLACK, 1.0, 0.0, 0.0)],
        torso: cat(vec![vec![e([0.3, 0.39, 0.27], "feather", &[mv(0.0, 0.36, 0.0)]), e(r0, "chest", &[mv(c0[0], c0[1], c0[2])]).k(0.02)],
            [[-0.08, 0.22], [0.06, 0.3], [-0.03, 0.4], [0.1, 0.18], [0.0, 0.14], [-0.11, 0.34], [0.12, 0.4]].iter().map(|&[x, yy]| e([0.0308, 0.0154, 0.011], "dark", &[mv(x, yy, ell_z(c0, r0, x, yy, 1.0))]).k(0.0)).collect(),
            vec![y(0.2, 0.33, 0.16, "mantle", &[mv(0.0, 0.66, 0.0)]).sz(0.9)], [-1.0, 0.0, 1.0].iter().map(|&k: &f64| bx(0.07, 0.02, 0.24, "dark", &[ry(k * 0.3), rx(-0.5), mv(k * 0.05, 0.08, -0.28)]).k(0.01)).collect()]),
        head_p: vec![e([0.275, 0.23, 0.2375], "feather", &[mv(0.0, 0.18, 0.0)]), e([0.23, 0.2, 0.07], "face", &[mv(0.0, 0.17, 0.17)]), y(0.07, 0.07, 0.03, "iris", &[rx(PI / 2.0), mv(0.085, 0.2, 0.235)]).x2(),
            e([0.04, 0.04, 0.02], "eye", &[mv(0.085, 0.2, 0.255)]).x2().k(0.0).eye(), cone(0.035, 0.1, "beak", &[rx(PI + 0.4), mv(0.0, 0.1, 0.25)]).k(0.01), cone(0.05, 0.16, "dark", &[rz(-0.4), mv(0.17, 0.4, 0.0)]).x2().k(0.02)],
        arm_p: cat(vec![vec![e([0.0532, 0.266, 0.14], "feather", &[mv(0.02, -0.2, -0.02), rz(0.12)]).k(0.02)],
            (0..5).map(|j| { let j = j as f64; e([0.014, 0.11 - (j - 1.5).abs() * 0.012, 0.036], "dark", &[rx(0.18 * (j - 2.0)), mv(0.03, -0.42 + j * 0.018, -0.08 + j * 0.042), rz(0.12)]).k(0.01) }).collect()]),
        leg_p: cat(vec![vec![e([0.08, 0.104, 0.08], "chest", &[mv(0.0, -0.08, 0.0)])], [-1.0, 0.0, 1.0].iter().map(|&k: &f64| bx(0.035, 0.035, 0.12, "feet", &[ry(k * 0.4), mv(k * 0.04, -0.2, 0.06)]).k(0.01)).collect(),
            [-1.0, 0.0, 1.0].iter().map(|&k: &f64| cone(0.015, 0.05, "talon", &[rx(PI / 2.0 + 0.6), mv(k * 0.065, -0.21, 0.13)])).collect()]),
        weapon_p: cat(vec![[-1.0, 0.0, 1.0].iter().flat_map(|&k: &f64| vec![e([0.035, 0.18, 0.012], "blade", &[mv(0.0, 0.22, 0.0), rz(k * 0.4)]).k(0.0), bx(0.012, 0.3, 0.016, "dark", &[mv(0.0, 0.2, 0.006), rz(k * 0.4)])]).collect(),
            vec![y(0.03, 0.03, 0.1, "mantle", &[])]]),
        ..base("chouette", "Chouette", 0.92, 0.22, [0.1, 0.02], [0.0, 0.7, 0.0], [0.3, 0.58, 0.0], [0.06, -0.42, 0.1, 1.3, 1.57, 0.0], [0.15, 0.06, 0.07], grin)
    }
}
fn grenouille() -> Espece {
    let (c0, r0) = ([0.0, 0.22, 0.0], [0.3105, 0.27, 0.2565]);
    let grin = Grin { eye: [[0.15, 0.19, 0.1], [0.07, 0.07, 0.07]], mouth: [0.0, 0.035, 0.5], lid: "skin", brow: "#2E5020", big: 1.0, high: 0.55, dark: "SNARL" };
    Espece {
        on_torso: true,
        fp_grip: Some(Poigne { c: [-0.04, -0.355, 0.16], at: [0.0, -0.04, 0.0], ax: None, big_r: 0.08, n: 4, r: 0.02, spread: 0.0, m: "skin", nail: None, tilt: 2.1 }),
        cols: vec![c("skin", "#6EA040", 0.6, 0.0, 0.0), c("dark", "#3E6A2A", 0.6, 0.0, 0.0), c("belly", "#E6DE9E", 0.4, 0.0, 0.0), c("eye", "#D8E060", 1.0, 0.0, 0.0), c("mouth", "#3A2A30", 0.2, 0.0, 0.0),
            c("kerchief", VIOLET, 0.0, 1.0, 0.0), c("gourd", "#B08048", 0.3, 0.0, 0.0), c("cork", WOOD, 0.1, 0.0, 0.0), c("acid", "#9AF060", 0.6, 0.0, 1.2), c("black", BLACK, 1.0, 0.0, 0.0)],
        torso: cat(vec![vec![e(r0, "skin", &[mv(c0[0], c0[1], c0[2])]), e([0.22, 0.2, 0.11], "belly", &[mv(0.0, 0.18, 0.12)]).k(0.02)],
            [[-0.12, 0.3], [0.1, 0.36], [0.03, 0.2], [-0.06, 0.42], [0.18, 0.24]].iter().map(|&[x, yy]| e([0.045, 0.045, 0.018], "dark", &[mv(x, yy, ell_z(c0, r0, x, yy, -1.0))]).k(0.0)).collect(),
            vec![y(0.17, 0.2, 0.05, "kerchief", &[mv(0.0, 0.45, 0.0)]), rc([0.0, 0.44, 0.22], [0.0, 0.31, 0.22], 0.1, 0.01, "kerchief").flat(0.02).fz(0.22)]]),
        head_p: vec![e([0.299, 0.138, 0.23], "skin", &[mv(0.0, 0.06, 0.02)]), e([0.26, 0.08, 0.19], "belly", &[mv(0.0, 0.0, 0.04)]).k(0.02), band(0.008, 0.006, "mouth", &[mv(0.0, 0.035, 0.0)]).front(0.28),
            s0(0.085, "skin", [0.14, 0.17, 0.06]).x2().k(0.04), s0(0.07, "eye", [0.15, 0.19, 0.1]).x2().k(0.0), bx(0.07, 0.025, 0.02, "black", &[mv(0.155, 0.19, 0.17)]).x2().eye().xs(0.04)],
        arm_p: cat(vec![chain(&[[0.0, 0.0, 0.0], [0.05, -0.12, 0.06], [0.04, -0.24, 0.1]], 0.05, 0.035, "skin", 0.03), vec![e([0.0375, 0.021, 0.033], "skin", &[mv(0.04, -0.255, 0.11)]).k(0.02).hand()],
            digits([0.04, -0.255, 0.11], 4, 0.024, [0.016, -0.05, 0.028], 0.009, "skin", Some((0.016, 0.001, "dark"))),
            vec![e([0.016, 0.016, 0.0064], "dark", &[mv(0.05, -0.06, 0.045)]).k(0.0), e([0.016, 0.016, 0.0064], "dark", &[mv(0.015, -0.15, 0.08)]).k(0.0)]]),
        leg_p: cat(vec![vec![e([0.143, 0.117, 0.182], "skin", &[mv(0.03, -0.08, 0.02)])], chain(&[[0.05, -0.12, 0.12], [0.06, -0.26, -0.06]], 0.065, 0.045, "skin", 0.03),
            vec![bx(0.15, 0.04, 0.28, "skin", &[mv(0.06, -0.3, 0.06)]).k(0.02)], [-1.0, 0.0, 1.0].iter().map(|&k: &f64| s0(0.025, "dark", [0.06 + k * 0.05, -0.3, 0.21]).k(0.0)).collect()]),
        weapon_p: vec![s0(0.08, "gourd", [0.0, -0.04, 0.0]).k(0.0), s0(0.05, "gourd", [0.0, 0.06, 0.0]), y(0.02, 0.025, 0.04, "cork", &[mv(0.0, 0.12, 0.0)]), y(0.082, 0.082, 0.03, "acid", &[mv(0.0, -0.04, 0.0)])],
        ..base("grenouille", "Grenouille", 0.8, 0.32, [0.17, -0.04], [0.0, 0.44, 0.06], [0.28, 0.34, 0.06], [0.3, 0.12, 0.02, 0.0, 0.0, 0.0], [0.15, 0.045, 0.11], grin)
    }
}
fn lapin() -> Espece {
    let (c0, r0, up) = ([0.0, 0.22, 0.0], [0.2, 0.24, 0.176], [-(0.4f64.sin()), 0.4f64.cos()]);
    let grin = Grin { eye: [[0.08, 0.19, 0.13], [0.036, 0.052, 0.032]], mouth: [0.0, 0.05, 0.13], lid: "fur", brow: "#7A6A5C", big: 1.0, high: 1.0, dark: "SNARL" };
    Espece {
        ear: [0.07, 0.29, -0.02, 0.15], tail: [0.0, 0.06, -0.19],
        grip: Some(Poigne { at: [0.0, 0.02, 0.0], ax: Some([0.0, 1.0, 0.0]), big_r: 0.03, n: 3, r: 0.02, spread: 0.026, m: "white", nail: None, c: [0.0; 3], tilt: 0.0 }),
        cols: vec![c("fur", "#E8E0D4", 0.0, 1.0, 0.0), c("back", "#A89888", 0.0, 1.0, 0.0), c("pink", "#E8A0A8", 0.2, 0.4, 0.0), c("vest", VIOLET, 0.05, 0.5, 0.0), c("button", "#E8C050", 0.9, 0.0, 0.0),
            c("quiver", "#6A4028", 0.2, 0.0, 0.0), c("quill", "#3A3040", 0.4, 0.0, 0.0), c("white", "#FFFFFF", 0.0, 1.0, 0.0), c("eye", BLACK, 1.0, 0.0, 0.0)],
        torso: cat(vec![vec![e(r0, "vest", &[mv(c0[0], c0[1], c0[2])]), e([0.104, 0.182, 0.078], "fur", &[mv(0.0, 0.24, 0.1)]).k(0.02)],
            [0.14, 0.24, 0.34].iter().map(|&yy| s0(0.018, "button", [0.09, yy, ell_z(c0, r0, 0.09, yy, 1.0)]).k(0.0)).collect(), vec![y(0.06, 0.05, 0.42, "quiver", &[rz(0.4), mv(-0.04, 0.3, -0.2)])],
            [-0.03, 0.0, 0.03].iter().map(|&k: &f64| cone(0.015, 0.16, "quill", &[rz(0.4), mv(-0.04 + up[0] * 0.29 + k, 0.3 + up[1] * 0.29, -0.2 + k)])).collect()]),
        head_p: vec![e([0.17, 0.1615, 0.17], "fur", &[mv(0.0, 0.15, 0.0)]), s0(0.065, "white", [0.05, 0.08, 0.13]).x2(), s0(0.025, "pink", [0.0, 0.12, 0.19]).k(0.005), bx(0.05, 0.05, 0.015, "white", &[mv(0.0, 0.03, 0.17)]),
            e([0.036, 0.052, 0.032], "eye", &[mv(0.08, 0.19, 0.13)]).x2().k(0.0).eye()],
        ear_p: Some(vec![e([0.063, 0.252, 0.0315], "back", &[mv(0.0, 0.24, 0.0)]).k(0.0), e([0.04, 0.16, 0.015], "pink", &[mv(0.0, 0.24, 0.02)]).k(0.0)]),
        arm_p: cat(vec![chain(&[[0.0, 0.0, 0.0], [0.03, -0.15, 0.02], [0.04, -0.29, 0.06]], 0.055, 0.04, "fur", 0.03), vec![e([0.048, 0.0408, 0.0552], "white", &[mv(0.04, -0.32, 0.07)]).k(0.02).hand()],
            [-1.0, 0.0, 1.0].iter().map(|&o: &f64| s0(0.019, "white", [0.04 + o * 0.022, -0.35, 0.105]).k(0.01).dig()).collect()]),
        leg_p: cat(vec![vec![e([0.12, 0.162, 0.15], "fur", &[mv(0.0, -0.12, 0.0)])], chain(&[[0.0, -0.26, -0.02], [0.0, -0.42, -0.04]], 0.05, 0.04, "fur", 0.03), vec![bx(0.13, 0.07, 0.34, "fur", &[mv(0.0, -0.425, 0.08)]).k(0.02)]]),
        tail_p: Some(vec![s0(0.08, "white", [0.0; 3])]),
        weapon_p: [-1.0, 0.0, 1.0].iter().map(|&k: &f64| cone(0.018, 0.3, "quill", &[mv(0.0, 0.15, 0.0), rz(k * 0.3)])).collect(),
        ..base("lapin", "Lapin", 0.92, 0.46, [0.11, -0.03], [0.0, 0.46, 0.02], [0.19, 0.36, 0.0], [0.04, -0.34, 0.08, 1.6, 0.0, -0.25], [0.09, 0.05, 0.1], grin)
    }
}
pub fn especes() -> Vec<Espece> { vec![morse(), manchot(), fennec(), varan(), bouquetin(), chouette(), grenouille(), lapin()] }

// ---- bounds: each primitive as balls in its piece's frame
pub fn balls(p: &Prim) -> Vec<Boule> {
    if let Some(g) = &p.grin { let mut a = p.clone(); a.grin = None; let mut g = (**g).clone(); g.grin = None; return [balls(&a), balls(&g)].concat(); }
    let b: Vec<Boule> = match p.t {
        Sorte::E => vec![(p.c, p.r[0].max(p.r[1]).max(p.r[2]))], Sorte::B => vec![(p.c, hypot(&p.h))], Sorte::Y => vec![(p.c, hypot(&[p.rt.max(p.rb), p.hh]))],
        Sorte::R => vec![(p.a, p.r0), (p.b, p.r1)], Sorte::F => p.fballs.clone(), Sorte::N => vec![],
    };
    if p.x2 { let m = mirror(&b); [b, m].concat() } else { b }
}
fn all_balls(ps: &[Prim]) -> Vec<Boule> { ps.iter().flat_map(balls).collect() }
#[derive(Clone, Copy)]
pub struct Hull { pub c: V3, pub r: f64 }
pub fn hull(bs: &[Boule]) -> Hull {
    let lo: V3 = std::array::from_fn(|i| bs.iter().map(|(c, r)| c[i] - r).fold(f64::INFINITY, f64::min));
    let hi: V3 = std::array::from_fn(|i| bs.iter().map(|(c, r)| c[i] + r).fold(f64::NEG_INFINITY, f64::max));
    let c: V3 = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.0);
    Hull { c, r: bs.iter().map(|(q, r)| hypot(&[q[0] - c[0], q[1] - c[1], q[2] - c[2]]) + r).fold(f64::NEG_INFINITY, f64::max) }
}
// a part's true reach along axis i, from its shape: the balls round it overshoot (a walrus lay 40 cm above the ground on them, « en lévitation »)
fn reach(p: &Prim, i: usize) -> [f64; 2] {
    let h = match (&p.grin, &p.mm) {
        (None, Some(m)) => {
            let e = |j: usize, r: f64| app(m, std::array::from_fn(|k| if k == j { r } else { 0.0 }))[i];
            let up = e(1, 1.0);
            match p.t {
                Sorte::E => Some(hypot(&std::array::from_fn::<f64, 3, _>(|j| e(j, p.r[j])))),
                Sorte::B => Some((0..3).fold(0.0, |t, j| t + e(j, p.h[j]).abs())),
                Sorte::Y => Some(p.rt.max(p.rb) * (1.0 - up * up).max(0.0).sqrt() + p.hh * up.abs()),
                _ => None,
            }
        }
        _ => None,
    };
    match h {
        Some(h) => [p.c[i] - h, p.c[i] + h],
        None => { let bs = balls(p); [bs.iter().map(|(c, r)| c[i] - r).fold(f64::INFINITY, f64::min), bs.iter().map(|(c, r)| c[i] + r).fold(f64::NEG_INFINITY, f64::max)] }
    }
}
fn moved(bs: &[Boule], m: &M3, t: V3) -> Vec<Boule> { bs.iter().map(|&(c, r)| (add(app(m, c), t), r)).collect() }
fn mirror(bs: &[Boule]) -> Vec<Boule> { bs.iter().map(|&(c, r)| ([-c[0], c[1], c[2]], r)).collect() }
fn around(bs: &[Boule]) -> f64 { bs.iter().map(|(c, r)| hypot(c) + r).fold(f64::NEG_INFINITY, f64::max) } // a ball round the pivot holding the piece however it turns
fn lo(bs: &[Boule], i: usize) -> f64 { bs.iter().map(|(c, r)| c[i] - r).fold(f64::INFINITY, f64::min) }
fn hi(bs: &[Boule], i: usize) -> f64 { bs.iter().map(|(c, r)| c[i] + r).fold(f64::NEG_INFINITY, f64::max) }

// ---- GLSL writing
/// JS's toFixed(4): the decimal nearest the double's exact value, a tie rounded away from zero (Rust's formatting rounds it to even); -0 written 0
pub fn f(x: f64) -> String {
    let x = if x == 0.0 { 0.0 } else { x };
    let y = x.abs() * 10000.0;
    let tie = (x.abs() * 32.0).fract() == 0.0 && ((x.abs() * 32.0) as u64) % 2 == 1 && (y.fract() - 0.5).abs() < 1e-9; // exactly k + ½ ten-thousandths
    if tie { let n = y.ceil() as u64; return format!("{}{}.{:04}", if x < 0.0 { "-" } else { "" }, n / 10000, n % 10000); }
    format!("{x:.4}")
}
fn v3(a: V3) -> String { format!("vec3({})", a.map(f).join(", ")) }
fn is_i(m: &M3) -> bool { (0..3).all(|i| (0..3).all(|j| (m[i][j] - if i == j { 1.0 } else { 0.0 }).abs() < 1e-6)) }
fn m3(r: &M3) -> String { format!("mat3({})", r.iter().flatten().map(|&x| f(x)).collect::<Vec<_>>().join(", ")) } // R's transpose (GLSL fills columns): from the piece's frame to the primitive's
fn local(p: &Prim, q: &str) -> String {
    let m = p.mm.unwrap_or(I3);
    if is_i(&m) { format!("({q} - {})", v3(p.c)) } else { format!("({} * ({q} - {}))", m3(&m), v3(p.c)) }
}
fn stmt(p: &Prim, cols: &Couleurs, xeye: usize) -> String {
    if let Some(g) = &p.grin {
        let mut a = p.clone(); a.grin = None; let mut g = (**g).clone(); g.grin = None;
        return format!("\n#if GRIN\n  {}\n#else\n  {}\n#endif\n", stmt(&g, cols, xeye), stmt(&a, cols, xeye));
    }
    let q = if p.x2 { "qs" } else { "q" };
    let m = format!("{}.0", if p.t == Sorte::F { 0 } else { col(cols, p.m) });
    let k = format!("K * {}", f(p.k));
    match p.t {
        Sorte::N => return format!("{{ vec3 L = {}; d = max(a.x - {}, abs(L.y) - {});{} }} a = S(a, d, {m}, 0.0);", local(p, q), f(p.th), f(p.hw),
            p.front.map_or(String::new(), |fr| format!(" d = max(d, {} * abs(L.x) - L.z);", f(fr)))),
        Sorte::F => return format!("a = S2(a, {}(roll(rx({q} - {}, tw), {})), {k});", p.fname, v3(p.at), f(p.tilt)),
        _ => {}
    }
    let e = match p.t {
        Sorte::E => format!("sdEll({}, {})", local(p, q), v3(p.r)),
        Sorte::B => format!("sdRBox({}, {}, {})", local(p, q), v3(p.h), f(p.rd)),
        Sorte::Y => format!("sdCCone({}{}, {}, {}, {}) - 0.006", local(p, q), if p.sz != 1.0 { format!(" * vec3(1.0, 1.0, {})", f(1.0 / p.sz)) } else { String::new() }, f(p.hh), f(p.rb), f(p.rt)),
        _ => match p.flat {
            Some(fl) => format!("max(sdRC({q}, {}, {}, {}, {}), abs({q}.z - {}) - {}) - 0.006", v3(p.a), v3(p.b), f(p.r0), f(p.r1), f(p.fz), f(fl)),
            None => format!("sdRC({q}, {}, {}, {}, {})", v3(p.a), v3(p.b), f(p.r0), f(p.r1)),
        },
    };
    if p.eye { // dead, the eye is an X (in the eye's own plane, or across x for the varan's slit)
        let l = local(p, q);
        let xs = p.xs.unwrap_or_else(|| { let v = if p.t == Sorte::E { p.r } else { p.h }; v[0].max(v[1]) * 1.1 });
        return format!("if (XE) {{ d = sdX({}, {}) + XG; a = S(a, d, {xeye}.0, 0.0); }} else {{ d = EYEUP({e}, {}); a = S(a, d, {m}, {k}); }}", if p.xf { format!("({l}).zyx") } else { l }, f(xs), f(xs * 0.3));
    }
    format!("d = {e}; a = S(a, d, {m}, {k});")
}
// a piece: its bounding ball first (only what is more than 25 cm off is skipped: 5 cm, measured, is no faster), then its primitives melted in turn
fn piece(name: &str, prims: &[Prim], cols: &Couleurs, xeye: usize, pre: &str, post: &str) -> String {
    let b = hull(&all_balls(prims));
    format!("vec2 {name}(vec3 q) {{\n  float bd = length(q - {}); if (bd > {}) return vec2(bd - {}, 0.0);\n  vec3 qs = vec3(abs(q.x), q.y, q.z); vec2 a = vec2(1e3, 0.0); float d;{pre}\n  {}{post}\n  return a;\n}}",
        v3(b.c), f(b.r + 0.25), f(b.r), prims.iter().map(|p| stmt(p, cols, xeye)).collect::<Vec<_>>().join("\n  "))
}
// the leer's GLSL, at the end of the head piece: the mouth dug in the skin, then the lids and the brows over it. The viewer's left eye (-x) wide under a raised arched brow,
// the right one squinting (half shut, a lower lid pushed up) under a low brow frowning toward the nose
fn grin_code(sp: &Espece, cols: &Couleurs) -> String {
    let g = &sp.grin;
    let ([cx, cy, cz], [rx, ry, rz]) = (g.eye[0], g.eye[1]);
    let (z0, hi, bb) = (0.02, g.high, g.big);
    let t = ry * 0.5 * bb;
    let (lm, bm) = (format!("{}.0", col(cols, g.lid)), format!("{}.0", col(cols, "brow")));
    let r = v3([rx * 1.15 + 0.006, ry * 1.15 + 0.006, rz * 1.15 + 0.008]);
    let eyes: Vec<String> = [(-cx, false), (cx, true)].iter().map(|&(x, k)| {
        let side = x.signum();
        let cc = v3([x, cy, cz]);
        format!("a = lid(q, a, {cc}, {r}, {}, {}, {lm});{}\n  a = brow(q, a, h0.x, vec2({}, {}), {}, {}, {}, {}, {}, {}, {bm});",
            f(side * if k { 0.4 } else { 0.15 }), f(if k { 0.0 } else { 0.59 }), if k { format!(" a = lidLo(q, a, {cc}, {r}, {}, 0.6, {lm});", f(-side * 0.1)) } else { String::new() },
            f(x + side * rx * if k { 0.1 } else { -0.1 }), f(cy + ry * if k { 1.1 } else { 1.5 } * hi), f(rx * 1.4 * bb), f(t * 0.5), f(t * if k { 0.25 } else { 0.6 }), f(side * if k { 0.45 } else { 0.12 }), f(side), f(z0))
    }).collect();
    let om = (g.mouth[2] * 0.5).max(g.eye[1][1] * 1.8).max(0.05).min(0.1); // the « o »: wider than an eye, readable from the death cam
    format!("\n#if DEAD\n  if (SUR > 0.0) {{ vec2 p = (q.xy - vec2({}, {})) / vec2(0.8, 1.0); float m2 = max(length(p) - {} * SUR, {} - q.z), cut = min(-m2, a.x + 0.03); if (cut > a.x) a = vec2(cut, {}); }} // the « o »: dug in the skin, as the leer's mouth\n#endif\n#if GRIN\n  vec2 h0 = a; a = grinMouth(q, a, h0.x, vec2({}, {}), {}, {}, {});\n  {}\n#endif",
        f(g.mouth[0]), f(g.mouth[1] - om * 0.4), f(om), f(z0), g.dark, f(g.mouth[0]), f(g.mouth[1]), f(g.mouth[2]), f(z0), g.dark, eyes.join("\n  "))
}

/// what the shader's tables, the poses and the deaths read of a species, in its own units (heros.js and the Rust's heros/ read them from jeu.json)
pub struct Consts {
    pub pb: [Vec<Boule>; 2], pub g: [f64; 4], pub g2: [f64; 2], pub rig: [f64; 4], pub o: [V3; 6], pub st: [V3; 6], pub b: Hull, pub bs: Hull, pub bl: Hull, pub rd: f64, pub ar: [f64; 6], pub cut: [(V3, f64, V3); 2],
    pub tall: f64, pub room: f64, pub torso_w: f64, pub hp: V3, pub a0: V3, pub a1: V3, pub l0: V3, pub l1: V3, pub hip: f64, pub zb: f64, pub zf: f64, pub hz: V3, pub al: f64, pub aw: f64, pub lr: f64,
}
/// a species made ready: its palette's numbers, its scale, its left eyeball (x, y, z, radius in its frame: the deaths leave the eyes behind), its GLSL and numbers
pub struct Pret { pub sp: Espece, pub cols: Couleurs, pub s: f64, pub ph: f64, pub eye: [f64; 4], pub code: String, pub c: Consts }
fn eye_of(sp: &Espece) -> [f64; 4] {
    let e = sp.head_p.iter().find(|p| p.m == "eye" && p.x2).unwrap();
    [e.c[0], sp.hip + sp.head[1] + e.c[1], sp.head[2] + e.c[2], e.r[0].max(e.r[1]).max(e.r[2])]
}
// a hero's pieces, by number: 0 torso (tail and gourd with it), 1 head, 2 right arm (weapon), 3 left arm, 4 right leg, 5 left leg
fn glsl_who(sp: &Espece, i: usize, cols: &Couleurs, xeye: usize, ph: f64) -> (String, Consts) {
    let (k, hip, hp) = (sp.key, sp.hip, sp.head);
    let (a0, a1) = ([-sp.arm[0], sp.arm[1], sp.arm[2]], sp.arm);
    let (l0, l1) = ([-sp.leg[0], hip, sp.leg[1]], [sp.leg[0], hip, sp.leg[1]]);
    let [wx, wy, wz, wrx, wry, wrz] = sp.weapon;
    let wp = [-wx, wy, wz];
    let wr = mul(&mul(&rot('x', wrx), &rot('y', -wry)), &rot('z', -wrz));
    let on_torso = sp.on_torso;
    let lift = if on_torso { 0.0 } else { sp.lift.unwrap_or(0.15) };
    let mut code = String::new();
    // the head, with its ears on their own pivots
    let mut head = sp.head_p.clone();
    if let Some(ear) = &sp.ear_p {
        let [ex, ey, ez, tilt] = sp.ear;
        code += &(piece(&format!("{k}_ear"), ear, cols, xeye, "", "") + "\n");
        head.push(Prim { fname: format!("{k}_ear"), at: [ex, ey, ez], tilt, x2: true, k: 0.02, fballs: moved(&all_balls(ear), &rot('z', -tilt), [ex, ey, ez]), ..Prim::new(Sorte::F, "", 0.02, None) });
    }
    code += &(piece(&format!("{k}_head"), &head, cols, xeye, if sp.ear_p.is_some() { "\n  float tw = max(0.0, sin(UT * 1.3) - 0.85) * 2.0;" } else { "" }, &grin_code(sp, cols)) + "\n");
    code += &[piece(&format!("{k}_torso"), &sp.torso, cols, xeye, "", ""), piece(&format!("{k}_arm"), &sp.arm_p, cols, xeye, "", ""), piece(&format!("{k}_leg"), &sp.leg_p, cols, xeye, "", ""),
        piece(&format!("{k}_weapon"), &sp.weapon_p, cols, xeye, "", "")].map(|s| s + "\n").concat();
    if let Some(t) = &sp.tail_p { code += &(piece(&format!("{k}_tail"), t, cols, xeye, "", "") + "\n"); }
    let fist = if on_torso { None } else { sp.grip.as_ref().map(|g| grip(g, &wr, wp)) };
    // the frog's gourd, carried on the torso, comes into the paw in the eye, the paw cupped under its belly, the fingers curled up round it (« faudrait qu'elle tienne bien son arme »)
    let fg = if on_torso { sp.fp_grip.as_ref() } else { None };
    let gr = rot('x', fg.map_or(0.0, |g| g.tilt));
    let gp = fg.map(|g| add(g.c, sc(app(&gr, g.at), -1.0)));
    let fp_fist = fg.map(|g| grip(g, &gr, gp.unwrap()));
    if let Some(fi) = fist.as_ref().or(fp_fist.as_ref()) {
        let armg: Vec<Prim> = sp.arm_p.iter().filter(|p| !p.dig && !p.hand).cloned().collect();
        code += &format!("{}\n{}\n", piece(&format!("{k}_armg"), &armg, cols, xeye, "", ""), piece(&format!("{k}_fist"), fi, cols, xeye, "", ""));
    }
    // in the eye (FPV) the weapon shrinks round its grip (WS), and a weapon carried on the torso (the frog's gourd) comes into the paw, at the hand, standing up in the eye
    let arm0 = if fist.is_some() { format!("S2({k}_armg(vec3(-l.x, l.y, l.z)), {k}_fist(l), K * 0.02)") } else { format!("{k}_arm(vec3(-l.x, l.y, l.z))") };
    let then = match fg {
        Some(g) => format!(" if (FPV) {{ vec3 g = (l - {c}) / WS; vec2 h = {k}_fist(g + {c}); a = S2({k}_armg(vec3(-l.x, l.y, l.z)), vec2(h.x * WS, h.y), K * 0.02); vec2 w = {k}_weapon({} * g + {}); a = S2(a, vec2(w.x * WS, w.y), 0.0); }}", m3(&gr), v3(g.at), c = v3(g.c)),
        None if on_torso => String::new(),
        None => format!(" vec2 w = {k}_weapon({} * (l - {}) / WS); a = S2(a, vec2(w.x * WS, w.y), 0.0);", m3(&wr), v3(wp)),
    };
    code += &format!("vec2 {k}_arm0(vec3 l) {{ vec2 a = {arm0};{then} return a; }}\n");
    // balls in each piece's own frame, for the bounds and for laying the cut pieces on the ground
    let b_head = all_balls(&head);
    let b_arm = all_balls(&sp.arm_p);
    let b_weapon = all_balls(&sp.weapon_p);
    let b_arm0 = [mirror(&b_arm), fist.as_ref().map_or(vec![], |f| all_balls(f)), if on_torso { vec![] } else { moved(&b_weapon, &wr, wp) }].concat();
    let b_leg = all_balls(&sp.leg_p);
    // the cut pieces lie before the body, the head first, then the four limbs in a row: a limb on its back pointing at the camera, the head on its left cheek, crown to the right
    let b_torso = all_balls(&sp.torso);
    let front = b_torso.iter().map(|(c, r)| c[2] + r).chain(b_leg.iter().map(|(c, r)| c[2] + r + sp.leg[1])).fold(f64::NEG_INFINITY, f64::max) + 0.06; // beyond the belly and the toes
    let limbs: [(usize, Vec<Boule>); 4] = [(2, b_arm0.clone()), (4, mirror(&b_leg)), (5, b_leg.clone()), (3, b_arm.clone())];
    let wide = limbs.iter().fold(-0.05, |t, (_, bs)| t + hi(bs, 0) - lo(bs, 0) + 0.05);
    let front2 = front + hi(&b_head, 2) - lo(&b_head, 2) + 0.05;
    let mut o = [[0.0; 3]; 6];
    o[1] = [-(lo(&b_head, 1) + hi(&b_head, 1)) / 2.0, hi(&b_head, 0), front - lo(&b_head, 2)];
    let mut x = -wide / 2.0;
    for (pc, bs) in &limbs { o[*pc] = [x - lo(bs, 0), -lo(bs, 2), front2 + hi(bs, 1)]; x += hi(bs, 0) - lo(bs, 0) + 0.05; }
    let b_of = [b_torso.clone(), b_head.clone(), b_arm0.clone(), b_arm.clone(), mirror(&b_leg), b_leg.clone()];
    let s = sp.scale;
    let tall = (hip + hp[1] + hi(&b_head, 1)) * s;
    let room = wide.max(hi(&b_head, 1) - lo(&b_head, 1)) * s; // the space this hero needs between its neighbours
    let drop = -lo(&b_torso, 1) + 0.01; // with no leg left, the torso sits on the ground
    // what a death needs, in the hero's own units: height, back and front of the torso, the height to cut in two, the half width, a third of the torso
    let tall_u = hip + hp[1] + hi(&b_head, 1);
    let zb = -sp.torso.iter().map(|p| reach(p, 2)[0]).fold(f64::INFINITY, f64::min);
    let zf = sp.torso.iter().map(|p| reach(p, 2)[1]).fold(f64::NEG_INFINITY, f64::max);
    let yc = hip + (lo(&b_torso, 1) + hi(&b_torso, 1)) / 2.0;
    let xw = hi(&b_torso, 0).max(a1[0] + hi(&b_arm, 0));
    let xc = hi(&b_torso, 0) / 3.0;
    let tail_ball: Vec<Boule> = sp.tail_p.as_ref().map_or(vec![], |t| vec![(sp.tail, around(&all_balls(t)))]);
    let held_on_torso = if on_torso { moved(&b_weapon, &wr, wp) } else { vec![] };
    let body = [b_torso.clone(), vec![(hp, around(&b_head) + 0.02), (a0, around(&b_arm0)), (a1, around(&b_arm))], tail_ball.clone(), held_on_torso.clone()].concat();
    let standing = [moved(&body, &I3, [0.0, hip, 0.0]), moved(&body, &I3, [0.0, drop, 0.0]), vec![(l0, around(&b_leg)), (l1, around(&b_leg))]].concat();
    let laid: Vec<Boule> = (1..6).map(|pc| (o[pc], around(&b_of[pc]))).collect();
    let (b, bs, bl) = (hull(&[standing.clone(), laid.clone()].concat()), hull(&standing), hull(&laid)); // all, the body alone (what a death moves), the pieces laid before it
    let rd = hypot(&b.c) + tall_u + zb.max(zf).max(xw) + 1.6; // dead, it falls, rolls, a stone drops on it
    let b_trunk = [b_torso.clone(), tail_ball, held_on_torso].concat();
    let ar = [around(&b_trunk), around(&b_head) + 0.02, around(&b_arm0), around(&b_arm), around(&b_leg), around(&b_leg)]; // a ball round each piece's pivot, holding it however it turns
    // the paws in the eye: their balls, those in sight bounded each frame
    let pb2 = match (fg, &fp_fist) { (Some(_), Some(ff)) => [b_arm0.clone(), all_balls(ff), moved(&b_weapon, &gr, gp.unwrap())].concat(), _ => b_arm0.clone() };
    // a lost arm (left) and leg leave a long stub (exaggerated, seen from afar): the cut point, the radius, the way on to the hand or foot
    let cut = [(&b_arm, 0.6, sp.wr[1]), (&b_leg, 0.58, sp.wr[2])].map(|(bs, fr, r)| {
        let lb = bs.iter().skip(1).fold(bs[0], |m, b| if b.0[1] - b.1 < m.0[1] - m.1 { *b } else { m }).0;
        (lb.map(|v| v * fr), r, lb.map(|v| v * (1.0 - fr)))
    });
    let cs = Consts { pb: [pb2, b_arm.clone()], g: [tall_u, zb, zf, yc], g2: [xw, xc], rig: [hip, drop, lift, ph], o, st: [[0.0; 3], hp, a0, a1, [l0[0], 0.0, l0[2]], [l1[0], 0.0, l1[2]]], b, bs, bl, rd, ar, cut,
        tall, room, torso_w: hi(&b_torso, 0), hp, a0, a1, l0, l1, hip, zb, zf, hz: [lo(&b_head, 2), hi(&b_head, 2), hi(&b_head, 1)], al: -lo(&b_arm, 1), aw: (hi(&b_arm, 0) - lo(&b_arm, 0)) / 2.0, lr: (hi(&b_leg, 0) - lo(&b_leg, 0)) / 2.0 };
    code += &format!("vec2 {k}_trunk(vec3 l, float u) {{ vec2 b = {k}_torso(l);{}{} return b; }}\n",
        if sp.tail_p.is_some() { format!(" b = S2(b, {k}_tail(yaw(l - {}, sin(u * 1.6) * 0.3)), K * 0.02);", v3(sp.tail)) } else { String::new() },
        if on_torso { format!(" b = S2(b, {k}_weapon({} * (l - {})), 0.0);", m3(&wr), v3(wp)) } else { String::new() });
    // the usual case, whole and unhurt, written out straight for this hero: much faster than the shared code with its tables
    let p = |pc: usize, call: String, kk: &str| format!("a = S2(a, {call} + vec2(0.0, {}.0), {kk});", 1000 * (pc + 1));
    code += &format!("vec2 {k}_alive(vec3 q, float u) {{\n  vec4 Q = vec4(q, 1.0); // each piece in its frame: F, its pose (the game's, or the idle one here)\n  vec2 a = {k}_trunk(Q * F[{}], u) + vec2(0.0, 1000.0);\n  {}\n  {}\n  {}\n  {}\n  {}\n  return a;\n}}\n",
        i * 6, p(1, format!("{k}_head(Q * F[{}])", i * 6 + 1), "K * 0.03"), p(2, format!("{k}_arm0(Q * F[{}])", i * 6 + 2), "K * 0.02"), p(3, format!("{k}_arm(Q * F[{}])", i * 6 + 3), "K * 0.02"),
        p(4, format!("{k}_leg(Q * F[{}])", i * 6 + 4), "K * 0.02"), p(5, format!("{k}_leg(Q * F[{}])", i * 6 + 5), "K * 0.02"));
    (code, cs)
}

/// the shader's text (corps.glsl, its holes filled) and every species made ready, in this order: the shaders' SP
pub struct Heros { pub fs: String, pub especes: Vec<Pret> }
pub fn heros() -> Heros {
    let mut pal = Palette::new();
    let gm = pal.ajouter(&GM[..NGM]);
    let xeye = col(&gm, "XEYE");
    let prets: Vec<Pret> = especes().into_iter().enumerate().map(|(i, sp)| {
        let mut cs = sp.cols.clone();
        cs.push(("brow", sp.grin.brow, 0.0, 0.5, 0.0));
        let cols = pal.ajouter(&cs);
        let ph = i as f64 * 1.7;
        let (code, c) = glsl_who(&sp, i, &cols, xeye, ph);
        Pret { s: sp.scale, ph, eye: eye_of(&sp), cols, code, c, sp }
    }).collect();
    let who = prets.iter().map(|p| p.code.as_str()).collect::<Vec<_>>().join("\n");
    // the heroes side by side on an arc facing the camera (the POC's row), each given the room its pieces need: only its width is left, the plinth's
    let mut x = 0.0;
    for i in 1..prets.len() { x += (prets[i - 1].c.room + prets[i].c.room) / 2.0 + 0.1; }
    let span = x + (prets[0].c.room + prets[7].c.room) / 2.0;
    let all = |g: &dyn Fn(&Pret) -> String| prets.iter().map(g).collect::<Vec<_>>().join(", ");
    let h4 = |h: &Hull| format!("vec4({}, {}, {}, {})", f(h.c[0]), f(h.c[1]), f(h.c[2]), f(h.r));
    let tables = [
        format!("const vec4 GD[8] = vec4[]({});", all(&|p| format!("vec4({})", p.c.g.map(f).join(", ")))),
        format!("const vec2 GD2[8] = vec2[]({});", all(&|p| format!("vec2({})", p.c.g2.map(f).join(", ")))),
        format!("const vec4 RIG[8] = vec4[]({});", all(&|p| format!("vec4({})", p.c.rig.map(f).join(", ")))),
        format!("const vec4 BND[8] = vec4[]({});", all(&|p| h4(&p.c.b))),
        format!("const vec4 BS[8] = vec4[]({});", all(&|p| h4(&p.c.bs))),
        format!("const vec4 BL[8] = vec4[]({});", all(&|p| h4(&p.c.bl))),
        format!("const vec2 SC[8] = vec2[]({});", all(&|p| format!("vec2({}, {})", f(p.s), f(p.c.rd)))),
        format!("const vec3 WRv[8] = vec3[]({});", all(&|p| v3(p.sp.wr))),
        format!("const vec3 OFS[48] = vec3[]({});", all(&|p| p.c.o.map(v3).join(", "))),
        format!("const vec3 STC[48] = vec3[]({});", all(&|p| p.c.st.map(v3).join(", "))),
        format!("const float AR[48] = float[]({});", all(&|p| p.c.ar.map(f).join(", "))),
        format!("const vec4 CUT[16] = vec4[]({});", all(&|p| p.c.cut.map(|(q, r, _)| format!("vec4({}, {}, {}, {})", f(q[0]), f(q[1]), f(q[2]), f(r))).join(", "))),
        format!("const vec3 CUTD[16] = vec3[]({});", all(&|p| p.c.cut.map(|(_, _, d)| v3(d)).join(", "))),
        format!("const vec4 EYE[8] = vec4[]({});", all(&|p| format!("vec4({})", p.eye.map(f).join(", ")))),
    ].join("\n");
    let alive = prets.iter().enumerate().map(|(i, p)| format!("#if SP < 0 || SP == {i}\n  if (si == {i}) return {}_alive(q, u);\n#endif", p.sp.key)).collect::<Vec<_>>().join("\n");
    let piece_of = prets.iter().enumerate().map(|(i, p)| { let k = p.sp.key; format!("#if SP < 0 || SP == {i}\n  if (si == {i}) {{ if (pc == 0) return {k}_trunk(l, u); if (pc == 1) return {k}_head(l); if (pc == 2) return {k}_arm0(l); if (pc == 3) return {k}_arm(l); return {k}_leg(l); }}\n#endif") }).collect::<Vec<_>>().join("\n");
    let noms = [("WOUND", WOUND), ("BONE", BONE)].into_iter().chain(gm.iter().copied()).map(|(n, v)| format!("const float {n} = {v}.0;")).collect::<Vec<_>>().join("\n");
    let fs = include_str!("corps.glsl")
        .replace("@NPAL@", &pal.pal.len().to_string()).replace("@PAL@", &pal.pal.iter().map(|&c| v3(c)).collect::<Vec<_>>().join(", ")).replace("@PROP@", &pal.prop.iter().map(|&c| v3(c)).collect::<Vec<_>>().join(", "))
        .replace("@NOMS@", &noms).replace("@PLINTH@", &f(5.6 / (span / 2.0 + 1.3))).replace("@WHO@", &who).replace("@TABLES@", &tables).replace("@ALIVE@", &alive).replace("@PIECEOF@", &piece_of);
    Heros { fs, especes: prets }
}
