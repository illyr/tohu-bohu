// The world's drawn textures (kit.js canvasTexture and its users: stones, planks, tiles, terraces, the doormat, the sign; the desert's lava, walls and roof;
// the mountain's water, fall and sea; the countryside's bay), drawn as the JS draws them on a 2D canvas: Toile is that canvas's calls on tiny-skia (Skia, as Chrome).
use super::carte::{hash, shade};
use tiny_skia::{Color, FillRule, LineCap, Mask, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

/// a drawn texture: RGBA bytes, sRGB, not premultiplied (as the JS's canvas hands three.js)
pub struct Dessin { pub w: u32, pub h: u32, pub rgba: Vec<u8> }

// the part of CanvasRenderingContext2D the textures use; colours 0xRRGGBB, with an alpha for rgba()
pub struct Toile { px: Pixmap, path: PathBuilder, empty: bool, t: Transform, clip: Option<Mask>, pile: Vec<(Transform, Option<Mask>)>, fill: Color, stroke: Color, width: f32, cap: LineCap }
fn colour(hex: u32, a: f32) -> Color { Color::from_rgba8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, (a * 255.0).round() as u8) }
impl Toile {
    pub fn new(w: u32, h: u32) -> Toile { Toile { px: Pixmap::new(w, h).unwrap(), path: PathBuilder::new(), empty: true, t: Transform::identity(), clip: None, pile: vec![], fill: Color::BLACK, stroke: Color::BLACK, width: 1.0, cap: LineCap::Butt } }
    pub fn fill_style(&mut self, hex: u32) { self.fill = colour(hex, 1.0); }
    pub fn fill_rgba(&mut self, hex: u32, a: f32) { self.fill = colour(hex, a); }
    pub fn stroke_style(&mut self, hex: u32) { self.stroke = colour(hex, 1.0); }
    pub fn line_width(&mut self, w: f64) { self.width = w as f32; }
    pub fn round_cap(&mut self) { self.cap = LineCap::Round; }
    pub fn scale(&mut self, sx: f64, sy: f64) { self.t = self.t.pre_scale(sx as f32, sy as f32); }
    fn paint(c: Color) -> Paint<'static> { let mut p = Paint::default(); p.set_color(c); p.anti_alias = true; p }
    pub fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let Some(r) = Rect::from_xywh(x as f32, y as f32, w as f32, h as f32) else { return };
        self.px.fill_path(&PathBuilder::from_rect(r), &Self::paint(self.fill), FillRule::Winding, self.t, self.clip.as_ref());
    }
    pub fn stroke_rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let Some(r) = Rect::from_xywh(x as f32, y as f32, w as f32, h as f32) else { return };
        let s = Stroke { width: self.width, line_cap: self.cap, ..Stroke::default() };
        self.px.stroke_path(&PathBuilder::from_rect(r), &Self::paint(self.stroke), &s, self.t, self.clip.as_ref());
    }
    pub fn translate(&mut self, x: f64, y: f64) { self.t = self.t.pre_translate(x as f32, y as f32); }
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) { self.move_to(x, y); for (u, v) in [(x + w, y), (x + w, y + h), (x, y + h)] { self.path.line_to(u as f32, v as f32) } self.close(); }
    // fillRect with a createLinearGradient from (0, y0) to (0, y1), two stops (colour, alpha)
    pub fn fill_rect_v(&mut self, x: f64, y: f64, w: f64, h: f64, y0: f64, y1: f64, a: (u32, f32), b: (u32, f32)) {
        let Some(r) = Rect::from_xywh(x as f32, y as f32, w as f32, h as f32) else { return };
        let stops = vec![tiny_skia::GradientStop::new(0.0, colour(a.0, a.1)), tiny_skia::GradientStop::new(1.0, colour(b.0, b.1))];
        let Some(sh) = tiny_skia::LinearGradient::new(tiny_skia::Point::from_xy(0.0, y0 as f32), tiny_skia::Point::from_xy(0.0, y1 as f32), stops, tiny_skia::SpreadMode::Pad, Transform::identity()) else { return };
        let mut p = Paint::default(); p.shader = sh; p.anti_alias = true;
        self.px.fill_path(&PathBuilder::from_rect(r), &p, FillRule::Winding, self.t, self.clip.as_ref());
    }
    pub fn begin_path(&mut self) { (self.path, self.empty) = (PathBuilder::new(), true); }
    pub fn move_to(&mut self, x: f64, y: f64) { self.path.move_to(x as f32, y as f32); self.empty = false; }
    pub fn line_to(&mut self, x: f64, y: f64) { if self.empty { self.move_to(x, y) } else { self.path.line_to(x as f32, y as f32) } } // the canvas: a lineTo on an empty path moves
    pub fn quad_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) { if self.empty { self.move_to(cx, cy) } self.path.quad_to(cx as f32, cy as f32, x as f32, y as f32); }
    pub fn close(&mut self) { self.path.close(); }
    // the canvas's arc and ellipse, clockwise on the screen: a line to its start, then cubic quarters; a sweep past a whole turn is a whole turn
    pub fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, a0: f64, a1: f64) {
        let tau = std::f64::consts::TAU;
        let sweep = if a1 - a0 >= tau { tau } else { (a1 - a0).rem_euclid(tau) };
        let at = |a: f64| (cx + rx * a.cos(), cy + ry * a.sin());
        let (x, y) = at(a0);
        self.line_to(x, y);
        let n = (sweep / (tau / 4.0)).ceil().max(1.0) as usize;
        let d = sweep / n as f64;
        let k = 4.0 / 3.0 * (d / 4.0).tan();
        for i in 0..n {
            let (s, e) = (a0 + d * i as f64, a0 + d * (i + 1) as f64);
            let ((sx, sy), (ex, ey)) = (at(s), at(e));
            let (c1, c2) = ((sx - k * rx * s.sin(), sy + k * ry * s.cos()), (ex + k * rx * e.sin(), ey - k * ry * e.cos()));
            self.path.cubic_to(c1.0 as f32, c1.1 as f32, c2.0 as f32, c2.1 as f32, ex as f32, ey as f32);
        }
    }
    pub fn arc(&mut self, cx: f64, cy: f64, r: f64, a0: f64, a1: f64) { self.ellipse(cx, cy, r, r, a0, a1); }
    fn shape(&self) -> Option<tiny_skia::Path> { self.path.clone().finish() }
    pub fn fill(&mut self) { if let Some(p) = self.shape() { self.px.fill_path(&p, &Self::paint(self.fill), FillRule::Winding, self.t, self.clip.as_ref()); } }
    pub fn stroke(&mut self) {
        let s = Stroke { width: self.width, line_cap: self.cap, ..Stroke::default() };
        if let Some(p) = self.shape() { self.px.stroke_path(&p, &Self::paint(self.stroke), &s, self.t, self.clip.as_ref()); }
    }
    pub fn save(&mut self) { self.pile.push((self.t, self.clip.clone())); }
    pub fn restore(&mut self) { if let Some((t, c)) = self.pile.pop() { (self.t, self.clip) = (t, c); } }
    pub fn clip(&mut self) {
        let Some(p) = self.shape() else { return };
        match &mut self.clip { Some(m) => m.intersect_path(&p, FillRule::Winding, true, self.t), None => { let mut m = Mask::new(self.px.width(), self.px.height()).unwrap(); m.fill_path(&p, FillRule::Winding, true, self.t); self.clip = Some(m); } }
    }
    pub fn dessin(self) -> Dessin {
        let (w, h) = (self.px.width(), self.px.height());
        let rgba = self.px.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
        Dessin { w, h, rgba }
    }
}
impl Dessin {
    // as the JS's exporter stores a texture in monde.bin: a PNG data URL
    pub fn png(&self) -> String {
        let mut b = vec![];
        let mut e = png::Encoder::new(&mut b, self.w, self.h);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().and_then(|mut w| w.write_image_data(&self.rgba)).expect("PNG");
        use base64::Engine;
        format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b))
    }
}
fn dessiner(w: u32, h: u32, f: impl FnOnce(&mut Toile, f64, f64)) -> Dessin { let mut g = Toile::new(w, h); f(&mut g, w as f64, h as f64); g.dessin() }
fn hf(a: f64, b: f64) -> f64 { hash(a as i32, b as i32) } // hash on JS numbers: Math.imul truncates them to integers

pub const STONE: u32 = 0x8E9AAE;
pub const PINK: u32 = 0xE8A0A0;
pub const TEAL: u32 = 0x2F8F8A;
pub const VIOLET: u32 = 0x6E5A8A;

// an irregular rounded stone: corners pulled in and rounded, each by its own amount, sides bowed a little; the path only, the caller fills it
pub fn pebble(g: &mut Toile, x: f64, y: f64, w: f64, h: f64, s: i32, round: f64) {
    let j = |k: i32, a: f64| hash(s, k) * a;
    let r = w.min(h) * round * (0.6 + j(9, 0.8));
    let c = [(x + j(1, w * 0.06), y + j(2, h * 0.1)), (x + w - j(3, w * 0.06), y + j(4, h * 0.1)), (x + w - j(5, w * 0.06), y + h - j(6, h * 0.1)), (x + j(7, w * 0.06), y + h - j(8, h * 0.1))];
    let toward = |p: (f64, f64), q: (f64, f64)| { let d = (q.0 - p.0).hypot(q.1 - p.1); let d = if d == 0.0 { 1.0 } else { d }; let t = r.min(d / 2.2) / d; (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t) };
    let side = |g: &mut Toile, a: (f64, f64), b: (f64, f64), k: i32| {
        let l = (b.0 - a.0).hypot(b.1 - a.1); let l = if l == 0.0 { 1.0 } else { l };
        let o = (j(10 + k, 0.1) - 0.05) * l;
        g.quad_to((a.0 + b.0) / 2.0 - ((b.1 - a.1) / l) * o, (a.1 + b.1) / 2.0 + ((b.0 - a.0) / l) * o, b.0, b.1);
    };
    g.begin_path();
    let (mut last, mut first) = ((0.0, 0.0), (0.0, 0.0));
    for i in 0..4 {
        let (p, a, b) = (c[i], toward(c[i], c[(i + 3) % 4]), toward(c[i], c[(i + 1) % 4]));
        if i > 0 { side(g, last, a, i as i32); } else { g.move_to(a.0, a.1); first = a; }
        g.quad_to(p.0, p.1, b.0, b.1);
        last = b;
    }
    side(g, last, first, 4);
    g.close();
}

pub fn stone() -> Dessin {
    dessiner(256, 256, |g, w, _| {
        g.fill_style(0x5E6676);
        g.fill_rect(0.0, 0.0, w, w);
        let (mut y, mut row) = (0.0, 0);
        while y < w {
            let h = (w - y).min(30.0 + (hash(row, 4) * 16.0).floor());
            let (mut x, mut k) = (-(hash(row, 5) * 60.0).floor(), 0);
            while x < w {
                let (sw, s) = (34.0 + (hash(row, k + 6) * 62.0).floor(), row * 97 + k);
                let (up, down) = (hash(s, 20) * 4.0, hash(s, 21) * 4.0); // each stone its own height in the row: the joints wander
                let dxs: &[f64] = if x < 0.0 { &[0.0, w] } else if x + sw > w { &[0.0, -w] } else { &[0.0] }; // wraps, so the texture tiles
                for &dx in dxs {
                    g.fill_style(shade(STONE, (hash(k, row + 3) - 0.5) * 0.3));
                    pebble(g, x + dx + 2.0, y + 2.0 + up, sw - 4.0, h - 4.0 - up - down, s, 0.35);
                    g.fill();
                    g.save(); g.clip(); g.fill_rgba(0xFFFFFF, 0.12); g.fill_rect(x + dx, y + up, sw, 6.0); g.restore(); // the light on its top, inside its outline
                }
                x += sw; k += 1;
            }
            y += h; row += 1;
        }
    })
}
// boards a little warped: seams that wave (one whole wave across, so it tiles), a slanted butt joint, round knots
pub fn plank() -> Dessin {
    dessiner(128, 128, |g, w, _| {
        g.fill_style(0x3E2618); g.fill_rect(0.0, 0.0, w, w);
        let seam = |k: i32, x: f64| k as f64 * 16.0 + ((x / w) * 6.283 + hash(k % 8, 3) * 6.283).sin() * 1.6;
        for k in 0..8 {
            g.fill_style(shade(0x8A5A34, (hash(k, 1) - 0.5) * 0.25));
            g.begin_path(); g.move_to(0.0, seam(k, 0.0) + 0.5);
            let mut x = 4.0; while x <= w { g.line_to(x, seam(k, x) + 0.5); x += 4.0; }
            let mut x = w; while x >= 0.0 { g.line_to(x, seam(k + 1, x) - 1.5); x -= 4.0; }
            g.fill();
            let (cut, lean) = ((hash(k, 2) * w).floor(), (hash(k, 4) - 0.5) * 5.0);
            g.stroke_style(0x3E2618); g.line_width(1.6); g.begin_path(); g.move_to(cut, seam(k, cut)); g.line_to(cut + lean, seam(k + 1, cut)); g.stroke();
            g.fill_style(0x2A1A10); g.begin_path(); g.ellipse((cut + 10.0 + hash(k, 5) * 30.0) % w, k as f64 * 16.0 + 6.0 + hash(k, 6) * 4.0, 1.4 + hash(k, 7) * 1.4, 1.0 + hash(k, 8), 0.0, 7.0); g.fill();
        }
    })
}
// roof tiles, light, so the roof's colour tints it
// kit.stall's awning: cream with stripes of its colour
pub fn stripes(colour: u32) -> Dessin {
    dessiner(64, 64, |g, w, _| { g.fill_style(0xF6F0E4); g.fill_rect(0.0, 0.0, w, w); g.fill_style(colour); let mut k = 0.0; while k < w { g.fill_rect(k, 0.0, 8.0, w); k += 16.0; } })
}
pub fn tile() -> Dessin {
    dessiner(128, 128, |g, w, _| {
        g.fill_style(0xB8ACA4); g.fill_rect(0.0, 0.0, w, w);
        let (mut y, mut row) = (0.0, 0);
        while y < w {
            let (mut x, mut k) = ((row % 2) as f64 * -10.0, 0);
            while x < w {
                let (a, b, d) = ((hash(k, row + 30) - 0.5) * 3.0, (hash(row, k + 31) - 0.5) * 3.0, 15.0 + hash(k + 32, row) * 4.0); // each tile a little off: its sides, its droop
                g.fill_style(shade(0xF4EEE8, (hash(k, row) - 0.5) * 0.22));
                g.begin_path();
                g.move_to(x + 1.0, y); g.line_to(x + 19.0, y);
                g.quad_to(x + 20.0, y + 5.0, x + 19.0 + b * 0.4, y + 10.0 + b);
                g.quad_to(x + 10.0 + (a - b), y + d, x + 1.0 + a * 0.4, y + 10.0 + a);
                g.quad_to(x, y + 5.0, x + 1.0, y);
                g.fill();
                x += 20.0; k += 1;
            }
            y += 16.0; row += 1;
        }
    })
}
// a terrace floor, 3 m a tile: terracotta tiles (tiles) or stone flags, uneven
pub fn terrace(tiles: bool) -> Dessin {
    dessiner(256, 256, |g, w, _| {
        let (joint, tile, rows) = if tiles { (0x6E3426, 0xB8604A, (26.0, 40.0)) } else { (0x5E5E64, 0xB4AEA4, (44.0, 72.0)) };
        g.fill_style(joint); g.fill_rect(0.0, 0.0, w, w);
        let (mut y, mut row) = (0.0, 0);
        while y < w {
            let h = (w - y).min(rows.0 + (hash(row, 61) * (rows.1 - rows.0)).floor());
            let (mut x, mut k) = (-(hash(row, 62) * 40.0).floor(), 0);
            while x < w {
                let tw = (h * (0.9 + hash(row, k + 63) * 0.9)).round();
                g.fill_style(shade(tile, (hash(k, row + 64) - 0.5) * 0.3));
                let dxs: &[f64] = if x < 0.0 { &[x, x + w] } else { &[x] }; // wraps, so the texture tiles
                for &dx in dxs { pebble(g, dx + 2.0, y + 2.0, tw - 4.0, h - 4.0, row * 89 + k + if tiles { 0 } else { 5000 }, if tiles { 0.2 } else { 0.3 }); g.fill(); }
                x += tw; k += 1;
            }
            y += h; row += 1;
        }
    })
}
// a doormat in the shape of a shield, as in front of LBA's shops
pub fn mat() -> Dessin {
    dessiner(160, 112, |g, _, _| {
        for (s, col) in [(1.0, 0xF0E6D0), (0.78, PINK), (0.6, 0xF0E0A0), (0.38, TEAL)] {
            g.fill_style(col);
            g.begin_path();
            g.move_to(80.0 - 70.0 * s, 56.0 - 46.0 * s);
            g.line_to(80.0 + 70.0 * s, 56.0 - 46.0 * s);
            g.quad_to(80.0 + 70.0 * s, 56.0 + 30.0 * s, 80.0, 56.0 + 52.0 * s);
            g.quad_to(80.0 - 70.0 * s, 56.0 + 30.0 * s, 80.0 - 70.0 * s, 56.0 - 46.0 * s);
            g.fill();
        }
    })
}
// a shop sign: the disc as emblem, three lines in a made-up script
pub fn sign() -> Dessin {
    dessiner(256, 144, |g, w, h| {
        g.fill_style(0xEFE4CC); g.fill_rect(0.0, 0.0, w, h);
        for k in 0..60 { g.fill_rgba(0x5A3C1E, 0.08); g.fill_rect(hash(k, 1) * w, hash(k, 2) * h, 6.0 + hash(k, 3) * 20.0, 3.0); }
        g.stroke_style(0x5A3A22); g.line_width(8.0); g.stroke_rect(4.0, 4.0, w - 8.0, h - 8.0);
        for (r, c) in [(32.0, VIOLET), (20.0, PINK), (7.0, 0xEFE4CC)] { g.fill_style(c); g.begin_path(); g.arc(56.0, 72.0, r, 0.0, 7.0); g.fill(); }
        g.stroke_style(0x3E2A1E); g.line_width(4.0); g.round_cap();
        for line in 0..3 {
            let (mut x, mut k) = (104.0, 0);
            while x < w - 30.0 {
                let (y, n) = (36.0 + line as f64 * 34.0, 2 + (hash(line, k) * 2.0).floor() as i32);
                g.begin_path();
                for s in 0..n { let (a, b) = (hash(k + s, line + 5) * 12.0, hash(line + s, k + 9) * 16.0); if s > 0 { g.line_to(x + a, y + b) } else { g.move_to(x + a, y + b) } }
                g.stroke();
                x += 16.0 + if hash(k, line + 2) < 0.2 { 10.0 } else { 0.0 }; // a gap between words
                k += 1;
            }
        }
    })
}

// ---- the desert's
// glowing orange, dark crust plates drifting on it, yellow where it is hottest
pub fn lava() -> Dessin {
    dessiner(256, 256, |g, w, _| {
        g.fill_style(0xF05A28); g.fill_rect(0.0, 0.0, w, w);
        for k in 0..90 { g.fill_style(if k % 3 != 0 { 0xFF9A30 } else { 0xFFD040 }); g.begin_path(); g.arc(hash(k, 1) * w, hash(k, 2) * w, 3.0 + hash(k, 3) * 10.0, 0.0, 7.0); g.fill(); }
        for k in 0..26 {
            let (cx, cy, r) = (hash(k, 4) * w, hash(k, 5) * w, 10.0 + hash(k, 6) * 22.0);
            g.fill_style(if k % 2 != 0 { 0x4A2420 } else { 0x5E2E22 });
            g.begin_path();
            for a in 0..7 { let (t, s) = ((a as f64 / 7.0) * 6.283, r * (0.6 + hash(k, a + 7) * 0.5)); g.line_to(cx + t.cos() * s, cy + t.sin() * s); }
            g.fill();
        }
    })
}
// the ruins' walls: two tiles 4 m wide and high on an atlas (a window's, a door's), cream stucco over adobe, a band painted with flowers, black holes torn by shells
pub fn wall() -> Dessin {
    const M: f64 = 64.0;
    let yy = |h: f64| (4.0 - h) * M;
    let arch = |g: &mut Toile, x: f64, y: f64, w: f64, h: f64| { g.begin_path(); g.move_to(x, y + h); g.line_to(x, y + w / 2.0); g.arc(x + w / 2.0, y + w / 2.0, w / 2.0, std::f64::consts::PI, 0.0); g.line_to(x + w, y + h); g.close(); };
    dessiner(1024, 512, |g, _, _| {
        g.scale(2.0, 2.0);
        g.fill_style(0xEEDCBE); g.fill_rect(0.0, 0.0, 512.0, 256.0);
        for k in 0..70 { if k % 2 != 0 { g.fill_rgba(0xBE9664, 0.12) } else { g.fill_rgba(0xFFFAEB, 0.2) }; g.begin_path(); g.arc(hash(k, 80) * 512.0, hash(k, 81) * 256.0, 6.0 + hash(k, 82) * 22.0, 0.0, 7.0); g.fill(); }
        for k in 0..9 { // plaster fallen off, the adobe under it
            let (cx, cy, r) = (hash(k, 83) * 512.0, 40.0 + hash(k, 84) * 180.0, 8.0 + hash(k, 85) * 14.0);
            g.fill_style(0xD2B088); g.stroke_style(0xB8946C); g.begin_path();
            for a in 0..7 { g.line_to(cx + (a as f64 * 0.9).cos() * r * (0.6 + hash(k, a + 86) * 0.7), cy + (a as f64 * 0.9).sin() * r * (0.5 + hash(a, k + 86) * 0.5)); }
            g.close(); g.fill(); g.stroke();
        }
        g.fill_style(0xD6BC96); g.fill_rect(0.0, yy(0.45), 512.0, 0.45 * M); // a plinth
        g.fill_style(0xF8EEDC); g.fill_rect(0.0, yy(2.9), 512.0, 0.45 * M);
        g.fill_style(0xB88A6A); g.fill_rect(0.0, yy(2.9), 512.0, 2.0); g.fill_rect(0.0, yy(2.45) - 2.0, 512.0, 2.0);
        let (mut x, mut k) = (8.0, 0);
        while x < 512.0 {
            let y = yy(2.675);
            g.fill_style(0x6A8A3A); g.fill_rect(x + 5.0, y - 1.0, 6.0, 2.0);
            g.fill_style(if k % 2 != 0 { 0x3A6AA8 } else { 0xC84A3A });
            for a in 0..4 { g.begin_path(); g.arc(x + (a as f64 * 1.571).cos() * 3.0, y + (a as f64 * 1.571).sin() * 3.0, 2.4, 0.0, 7.0); g.fill(); }
            g.fill_style(0xF0C850); g.begin_path(); g.arc(x, y, 1.5, 0.0, 7.0); g.fill();
            x += 16.0; k += 1;
        }
        g.fill_style(0xC8A47C); g.fill_rect(0.0, 0.0, 512.0, 0.12 * M); // the top row: the adobe a broken top shows
        let (wx, ww) = (2.1 * M, 0.8 * M); // tile 0: an arched window in a wooden frame, a cross, dark inside
        g.fill_style(0x8A6040); arch(g, wx - 5.0, yy(2.3) - 5.0, ww + 10.0, 1.2 * M + 10.0); g.fill();
        g.fill_style(0x2A2026); arch(g, wx, yy(2.3), ww, 1.2 * M); g.fill();
        g.fill_style(0x8A6040); g.fill_rect(wx + ww / 2.0 - 2.0, yy(2.3) + 6.0, 4.0, 1.2 * M - 6.0); g.fill_rect(wx, yy(1.65), ww, 4.0);
        g.fill_style(0x3A8A88); g.fill_rect(256.0 + 2.0 * M - 9.0, yy(2.45), M + 18.0, 2.45 * M); // tile 1: a doorway in a teal frame, the hole cut in the wall itself
        g.fill_style(0x2A2026); g.fill_rect(256.0 + 2.0 * M, yy(2.2), M, 2.2 * M);
        g.fill_style(0xF2ECE0); g.fill_rect(256.0 + 2.4 * M, yy(2.45), 0.2 * M, 0.25 * M);
        for (x, h, r) in [(0.8, 1.8, 0.32), (3.3, 0.95, 0.24), (3.1, 3.35, 0.2), (4.9, 3.2, 0.3), (7.5, 1.5, 0.34), (5.2, 0.9, 0.18)] {
            let (cx, cy) = (x * M, yy(h));
            g.stroke_style(0x8A6A50); g.line_width(1.2);
            for c in 0..3 { // cracks out of the hole
                g.begin_path(); g.move_to(cx, cy);
                let (mut px, mut py) = (cx, cy);
                for k in 0..4 { let a = c as f64 * 2.1 + (hf(c as f64 + x, k as f64) - 0.5) * 1.4; px += a.cos() * 7.0; py += a.sin() * 7.0; g.line_to(px, py); }
                g.stroke();
            }
            g.fill_style(0x1E1618); g.begin_path();
            for k in 0..16 { let (a, s) = ((k as f64 / 16.0) * 6.283, r * M * if k % 2 != 0 { 0.35 } else { 0.75 + hf(x * 10.0, k as f64) * 0.5 }); g.line_to(cx + a.cos() * s, cy + a.sin() * s); }
            g.fill();
        }
    })
}
// teal tiles 0.5 m, a light diamond at each corner, a violet dot in each middle: 2 m a repeat
pub fn roof() -> Dessin {
    dessiner(256, 256, |g, w, _| {
        let t = w / 4.0;
        g.fill_style(shade(0x3A8A88, -0.25)); g.fill_rect(0.0, 0.0, w, w);
        for i in 0..=4 { for j in 0..=4 {
            let (x, y) = (i as f64 * t, j as f64 * t);
            g.fill_style(shade(0x3A8A88, (hash(i % 4, j % 4 + 90) - 0.5) * 0.18)); pebble(g, x + 1.5, y + 1.5, t - 3.0, t - 3.0, (i % 4) * 4 + (j % 4) + 300, 0.25); g.fill(); // each tile a little off, its corners round
            let q = 6.5 + hash(i % 4, j % 4 + 91) * 3.0;
            g.fill_style(0xC8E6D8); g.begin_path(); g.move_to(x, y - q); g.quad_to(x + 1.0, y - 1.0, x + q, y); g.quad_to(x + 1.0, y + 1.0, x, y + q); g.quad_to(x - 1.0, y + 1.0, x - q, y); g.quad_to(x - 1.0, y - 1.0, x, y - q); g.fill();
            g.fill_style(0x7A4E92); g.begin_path(); g.arc(x + t / 2.0, y + t / 2.0, 3.5, 0.0, 7.0); g.fill();
        } }
    })
}

// ---- the mountain's (and the countryside's) water
// swells as long ellipses on a ground colour, then flecks of foam: the torrents' water, the gorge's sea, the coast's bay
fn houle(w: u32, base: u32, (n, cols, s, rx, ry): (i32, [u32; 2], i32, [f64; 2], [f64; 2]), (m, foam, fs, frx, fry): (i32, u32, i32, [f64; 2], [f64; 2])) -> Dessin {
    dessiner(w, w, |g, w, _| {
        g.fill_style(base); g.fill_rect(0.0, 0.0, w, w);
        for k in 0..n { g.fill_style(cols[(k % 2) as usize]); g.begin_path(); g.ellipse(hash(k, s) * w, hash(k, s + 1) * w, rx[0] + hash(k, s + 2) * rx[1], ry[0] + hash(k, s + 3) * ry[1], 0.0, 7.0); g.fill(); }
        for k in 0..m { g.fill_style(foam); g.begin_path(); g.ellipse(hash(k, fs) * w, hash(k, fs + 1) * w, frx[0] + hash(k, fs + 2) * frx[1], fry[0] + hash(k, fs + 3) * fry[1], 0.0, 7.0); g.fill(); }
    })
}
// the torrents, brooks and ponds: dark green teal, soft swells, little foam
pub fn water() -> Dessin { houle(256, 0x2A5E62, (14, [0x265258, 0x306664], 1, [30.0, 50.0], [4.0, 6.0]), (5, 0xD8EAE4, 5, [2.0, 4.0], [1.0, 1.5])) }
// the sea down the gorge: deep blue, paler swells, a few flecks of foam
pub fn sea() -> Dessin { houle(512, 0x245E92, (120, [0x1E5084, 0x3478A8], 13, [20.0, 60.0], [3.0, 5.0]), (60, 0xE4F2F4, 17, [2.0, 7.0], [1.0, 1.5])) }
// the coast's sea: a deep muted teal, soft swells, a few flecks of foam
pub fn bay() -> Dessin { houle(512, 0x24707C, (120, [0x1E6070, 0x2E8088], 13, [20.0, 60.0], [3.0, 5.0]), (25, 0xCFE4E0, 17, [2.0, 5.0], [1.0, 1.2])) }
// the fall: white and pale teal streaks running down
pub fn fall() -> Dessin {
    dessiner(128, 256, |g, w, _| {
        g.fill_style(0xBFE6E2); g.fill_rect(0.0, 0.0, w, 256.0);
        for k in 0..50 { g.fill_style(if k % 3 != 0 { 0xF4FBFA } else { 0x7CC8C2 }); g.fill_rect(hash(k, 9) * w, hash(k, 10) * 256.0 - 60.0, 2.0 + hash(k, 11) * 6.0, 60.0 + hash(k, 12) * 160.0); }
    })
}

// ---- a house's façade atlas (kit.js atlas): one bay of one storey per kind, 2 m × 3 m drawn at 2×, in the house's stucco and its frames' colour
pub const BAY: f64 = 128.0;
pub const FRAMES: [u32; 5] = [0x5A3A22, 0x5A3A22, 0x2E4E4A, 0x4E3E66, 0xE8DCC4]; // a house's window frames (kit.js house look.frame)
pub const SH: f64 = 192.0;
pub const KINDS: [&str; 10] = ["door", "low", "lowBlank", "high", "highBlank", "square", "lowSquare", "twin", "round", "doorSquare"];
fn arch(g: &mut Toile, x: f64, y: f64, w: f64, h: f64) { g.begin_path(); g.move_to(x, y + h); g.line_to(x, y + w / 2.0); g.arc(x + w / 2.0, y + w / 2.0, w / 2.0, std::f64::consts::PI, 0.0); g.line_to(x + w, y + h); g.close(); }
fn boxed(g: &mut Toile, x: f64, y: f64, w: f64, h: f64) { g.begin_path(); g.rect(x, y, w, h); }
fn glazed(g: &mut Toile, x: f64, y: f64, w: f64, h: f64, k: usize, frame: u32, shape: fn(&mut Toile, f64, f64, f64, f64, f64)) { // a window in a wooden frame, a coloured shape on the glass
    g.fill_style(frame); shape(g, x, y, w, h, 0.0); g.fill();
    g.fill_style(0x3E5E74); shape(g, x + 5.0, y + 5.0, w - 10.0, h - 10.0, 0.0); g.fill();
    g.fill_style(0x6E90A6); g.begin_path(); g.move_to(x + 9.0, y + h - 10.0); g.line_to(x + 9.0, y + 30.0); g.line_to(x + 22f64.min(w - 8.0), y + 22.0); g.line_to(x + 22f64.min(w - 8.0), y + h - 30.0); g.fill();
    g.fill_style(frame); g.fill_rect(x + w / 2.0 - 2.0, y + 8.0, 4.0, h - 10.0); g.fill_rect(x + 5.0, y + h * 0.55, w - 10.0, 4.0);
    g.fill_style([PINK, VIOLET, 0xE0B050][k % 3]); g.begin_path(); g.move_to(x + w * 0.62, y + h * 0.3); g.line_to(x + w * 0.8, y + h * 0.42); g.line_to(x + w * 0.6, y + h * 0.46); g.fill();
}
fn arch_(g: &mut Toile, x: f64, y: f64, w: f64, h: f64, _: f64) { arch(g, x, y, w, h) }
fn box_(g: &mut Toile, x: f64, y: f64, w: f64, h: f64, _: f64) { boxed(g, x, y, w, h) }
fn chips(g: &mut Toile, stucco: u32, seed: i32, n: i32) { // plaster fallen off: the stone under it shows
    for k in 0..n {
        let (cx, cy, r) = (hash(seed, k) * BAY, 10.0 + hash(k, seed) * (SH - 60.0), 10.0 + hash(seed + k, 3) * 16.0);
        g.save();
        g.begin_path();
        for a in 0..7 { let af = a as f64; g.line_to(cx + (af * 0.9).cos() * r * (0.6 + hash(k, a + seed) * 0.7), cy + (af * 0.9).sin() * r * (0.5 + hash(a + seed, k) * 0.6)); }
        g.close();
        g.stroke_style(shade(stucco, 0.4)); g.line_width(3.0); g.stroke();
        g.clip();
        g.fill_style(0x9AA4B4); g.fill_rect(cx - 2.0 * r, cy - 2.0 * r, 4.0 * r, 4.0 * r);
        g.fill_style(0x6E7888); g.fill_rect(cx - 2.0 * r, cy - 2.0 * r, 4.0 * r, 4.0 * r);
        let (mut y, mut row) = (cy - 2.0 * r, 0);
        while y < cy + 2.0 * r {
            let (mut x, mut q) = (cx - 2.0 * r - hash(row, seed) * 10.0, 0);
            while x < cx + 2.0 * r { let sw = 11.0 + hash(q + seed, row) * 9.0; g.fill_style(shade(0x9AA4B4, (hash(row, q + seed) - 0.5) * 0.2)); pebble(g, x + 1.0, y + 1.0, sw - 2.0, 7.5, seed * 31 + row * 7 + q, 0.35); g.fill(); x += sw; q += 1; }
            y += 9.0; row += 1;
        }
        g.restore();
    }
}
pub fn atlas(stucco: u32, frame: u32) -> Dessin {
    dessiner((KINDS.len() as f64 * BAY * 2.0) as u32, (SH * 2.0) as u32, |g, _, _| {
        g.scale(2.0, 2.0);
        for (v, kind) in KINDS.iter().enumerate() {
            let vi = v as i32;
            g.save();
            g.translate(v as f64 * BAY, 0.0);
            g.begin_path(); g.rect(0.0, 0.0, BAY, SH); g.clip();
            g.fill_style(stucco); g.fill_rect(0.0, 0.0, BAY, SH);
            for k in 0..400 { if hash(k, vi) < 0.5 { g.fill_rgba(0x462D19, 0.07) } else { g.fill_rgba(0xFFFAF0, 0.1) } g.fill_rect(hash(k, vi + 1) * BAY, hash(k, vi + 2) * SH, 2.0 + hash(k, vi + 3) * 4.0, 2.0); }
            g.fill_rect_v(0.0, SH - 70.0, BAY, 70.0, SH - 70.0, SH, (0x462D19, 0.0), (0x462D19, 0.18));
            chips(g, stucco, vi * 17 + 3, if kind.ends_with("Blank") { 3 } else { 1 });
            if kind.starts_with("door") || kind.starts_with("low") { // the ground floor's teal plank skirt
                g.fill_style(TEAL); g.fill_rect(0.0, SH - 40.0, BAY, 40.0);
                g.stroke_style(shade(TEAL, -0.35)); g.line_width(1.5);
                let (mut x, mut q) = (4.0, 0);
                while x < BAY { let l = (hash(vi, q + 41) - 0.5) * 2.5; g.begin_path(); g.move_to(x, SH - 40.0); g.quad_to(x + l, SH - 20.0, x - l * 0.5, SH); g.stroke(); x += 9.0 + hash(q, vi + 40) * 5.0; q += 1; }
                g.fill_style(shade(TEAL, 0.3)); g.fill_rect(0.0, SH - 43.0, BAY, 4.0);
            }
            if kind.starts_with("door") {
                let (shape, top): (fn(&mut Toile, f64, f64, f64, f64), f64) = if *kind == "door" { (arch, 34.0) } else { (boxed, 40.0) };
                g.fill_style(frame); shape(g, 30.0, top, 68.0, SH - top); g.fill();
                g.fill_style(0x3E6E8A); shape(g, 37.0, top + 7.0, 54.0, SH - top - 7.0); g.fill();
                g.fill_style(0x2E5268);
                let (mut x, mut q) = (44.0 + hash(vi, 60) * 4.0, 0);
                while x < 88.0 { g.fill_rect(x, 56.0 + hash(q, vi + 62) * 10.0, 1.5 + hash(vi + q, 63), SH - 66.0); x += 7.0 + hash(q, vi + 61) * 7.0; q += 1; } // boards of their own widths
                if *kind == "doorSquare" { g.fill_style(0x6E90A6); g.fill_rect(41.0, 51.0, 46.0, 12.0); g.fill_style(frame); g.fill_rect(37.0, 63.0, 54.0, 4.0); } // a fanlight
                g.fill_style(0xE0B050); g.fill_rect(80.0, 120.0, 5.0, 5.0);
            } else {
                match *kind {
                    "low" => glazed(g, 36.0, 22.0, 56.0, 128.0, v, frame, arch_),
                    "high" => glazed(g, 38.0, 34.0, 52.0, 98.0, v + 1, frame, arch_),
                    "square" => glazed(g, 36.0, 40.0, 56.0, 84.0, v, frame, box_),
                    "lowSquare" => glazed(g, 36.0, 30.0, 56.0, 110.0, v, frame, box_),
                    "twin" => { glazed(g, 30.0, 40.0, 30.0, 84.0, 1, frame, arch_); glazed(g, 68.0, 40.0, 30.0, 84.0, 2, frame, arch_); }
                    "round" => { // an oculus, its glass in four
                        g.fill_style(frame); g.begin_path(); g.arc(64.0, 80.0, 22.0, 0.0, 7.0); g.fill();
                        g.fill_style(0x3E5E74); g.begin_path(); g.arc(64.0, 80.0, 17.0, 0.0, 7.0); g.fill();
                        g.fill_style(frame); g.fill_rect(62.0, 63.0, 4.0, 34.0); g.fill_rect(47.0, 78.0, 34.0, 4.0);
                    }
                    "highBlank" => { g.fill_style(shade(stucco, -0.3)); g.begin_path(); g.arc(64.0, 80.0, 9.0, 0.0, 7.0); g.fill(); } // a round vent
                    _ => {}
                }
            }
            g.restore();
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comme_le_js() {
        // each texture against the nearest of the same size among those the JS put in monde.bin (its canvas through Chrome's Skia): the mean gap per channel, out of 255
        let f = crate::monde::fichier::lire::<crate::monde::fichier::Monde>(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/monde-js.bin"));
        let js: Vec<(u32, u32, Vec<u8>)> = f.monde.textures.iter().map(|t| { let i = crate::monde::fichier::image(t); (i.width(), i.height(), i.data.unwrap_or_default()) }).collect();
        let mut pire = vec![];
        for (nom, d) in [("stone", stone()), ("plank", plank()), ("tile", tile()), ("tiles", terrace(true)), ("flags", terrace(false)), ("mat", mat()), ("sign", sign()), ("lava", lava()), ("wall", wall()), ("roof", roof()), ("water", water()), ("sea", sea()), ("bay", bay()), ("fall", fall()), ("atlas", { // the town's first house's façades
            let c = super::super::carte::Carte::new();
            let (p, _) = super::super::maisons::layout(&c, |c| c.x > -55.0 && c.x < 55.0 && c.z > -55.0 && c.z < 55.0, 50);
            let o = &p[0].o;
            atlas(o.stucco, FRAMES[(hash(o.seed, 36) * 5.0).floor() as usize])
        })] {
            let ecart = js.iter().filter(|(w, h, p)| (*w, *h) == (d.w, d.h) && p.len() == d.rgba.len())
                .map(|(_, _, p)| p.iter().zip(&d.rgba).map(|(a, b)| (*a as f64 - *b as f64).abs()).sum::<f64>() / p.len() as f64)
                .fold(f64::INFINITY, f64::min);
            pire.push(format!("{nom} {ecart:.2}"));
            assert!(ecart < 1.5, "{nom} : écart moyen {ecart:.2} sur 255 ({pire:?})");
        }
        println!("textures : {pire:?}");
    }
    #[test]
    fn png_et_fichier_aller_retour() {
        // a texture through PNG comes back the same; monde.bin read, written and read again says the same
        use crate::monde::fichier::{ecrire, image, lire, Monde, Tex};
        let d = sign();
        let i = image(&Tex { png: d.png(), repeat: [1.0; 2], offset: [0.0; 2], wrap: [1000; 2], srgb: true });
        let r = i.data.unwrap_or_default();
        assert!(r == d.rgba, "{} {} {:?} {:?}", r.len(), d.rgba.len(), &r[..8], &d.rgba[..8]);
        let f = lire::<Monde>(concat!(env!("CARGO_MANIFEST_DIR"), "/temoins/monde-js.bin"));
        let p = std::env::temp_dir().join(format!("tohu-monde-aller-retour-{}.bin", std::process::id())); // one a run: two test runs at once shared it
        ecrire(p.to_str().unwrap(), &f);
        let g = lire::<Monde>(p.to_str().unwrap());
        let _ = std::fs::remove_file(&p);
        assert!(serde_json::to_value(&f.monde).unwrap() == serde_json::to_value(&g.monde).unwrap()); // as values: the uniforms' map has no order
        assert!(f.blob == g.blob);
    }
}
