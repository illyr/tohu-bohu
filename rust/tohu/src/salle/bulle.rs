// The speech bubble of the films (cine.js bulle): the speaker's name, then tohubien glyphs (never translated, user 06/12) in the species' ink, shown word by word
// while the voice speaks (sons::parler), the swearing red and shaking. The glyphs: cine.js ALPHA, 30 signs of 2 or 3 hand strokes from one seed, drawn here
// into a white image per word, tinted by the node. shortcut: a rounded box with the species' rim, not the JS's wobbly superellipse with its tail to the mouth.
use crate::hud::{hex, Cartes, Look};
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use std::sync::OnceLock;

// each species inks the alphabet its own way (cine.js PLUME, ESPECES' order): angular strokes, slant in degrees, weight
const PLUME: [(bool, f32, f32); 8] = [(true, -6.0, 2.7), (true, 5.0, 2.2), (false, 10.0, 2.0), (false, -4.0, 2.8), (true, 0.0, 3.0), (false, 8.0, 1.8), (false, -10.0, 2.6), (false, 13.0, 1.9)];
const S: f32 = 3.0; // pixels per glyph unit (a sign 13 × 27 units, shown about 1 px per unit)
const PAD: f32 = 6.0;

fn alpha() -> &'static Vec<Vec<Vec<Vec2>>> {
    static A: OnceLock<Vec<Vec<Vec<Vec2>>>> = OnceLock::new();
    A.get_or_init(|| {
        let mut s = 20261206u64;
        let mut r = move || { s = s * 16807 % 2147483647; s as f32 / 2147483647.0 };
        fn p(r: &mut impl FnMut() -> f32, x0: f32, x1: f32, y0: f32, y1: f32) -> Vec2 { let x = x0 + r() * (x1 - x0); Vec2::new(x, y0 + r() * (y1 - y0)) }
        (0..30).map(|_| {
            let mut g = vec![vec![p(&mut r, 2.0, 10.0, 2.0, 7.0), p(&mut r, 0.0, 12.0, 8.0, 15.0), p(&mut r, 2.0, 10.0, 17.0, 22.0)],
                vec![p(&mut r, 0.0, 4.0, 6.0, 18.0), p(&mut r, 4.0, 8.0, 2.0, 22.0), p(&mut r, 8.0, 12.0, 6.0, 18.0)]];
            if r() < 0.45 { g.push(if r() < 0.5 { vec![p(&mut r, 3.0, 9.0, 1.0, 4.0)] } else { vec![p(&mut r, 6.0, 12.0, 14.0, 20.0), p(&mut r, 9.0, 13.0, 17.0, 23.0), p(&mut r, 4.0, 9.0, 20.0, 23.0)] }); }
            g
        }).collect()
    })
}

pub(super) fn hache(s: &str) -> u32 { s.encode_utf16().fold(2166136261u32, |h, c| (h ^ c as u32).wrapping_mul(16777619)) }

// one word of n signs (cine.js glyphes): white strokes on clear, round caps, slanted
fn mot(txt: &str, n: usize, (ang, pente, epais): (bool, f32, f32)) -> Image {
    let h = hache(txt);
    let sk = pente.to_radians().tan();
    let mut segs: Vec<(Vec2, Vec2)> = Vec::new();
    for i in 0..n {
        let o = Vec2::new(i as f32 * 13.0 + 1.0, ((h >> i) & 3) as f32 - 1.5);
        for q in &alpha()[(hache(&format!("{txt}{i}")) % 30) as usize] {
            let pts: Vec<Vec2> = match q.len() {
                1 => vec![q[0], q[0] + Vec2::X * 0.1],
                _ if ang => q.clone(),
                _ => (0..=10).map(|k| { let t = k as f32 / 10.0; q[0] * (1.0 - t) * (1.0 - t) + q[1] * 2.0 * (1.0 - t) * t + q[2] * t * t }).collect(),
            };
            let px = |p: Vec2| { let p = p + o; Vec2::new((p.x + sk * p.y + PAD) * S, (p.y + 2.0 + PAD / 3.0) * S) };
            segs.extend(pts.windows(2).map(|w| (px(w[0]), px(w[1]))));
        }
    }
    let (w, ht) = (((n as f32 * 13.0 + 2.0 * PAD) * S) as u32, ((27.0 + 2.0 * PAD / 3.0) * S) as u32);
    let rad = epais * 1.15 * 0.5 * S;
    let mut dist = vec![f32::MAX; (w * ht) as usize];
    for &(a, b) in &segs { // each segment only over its own box
        let (lo, hi) = (a.min(b) - rad - 1.0, a.max(b) + rad + 1.0);
        let ab = b - a;
        for y in (lo.y.max(0.0) as u32)..(hi.y.max(0.0) as u32).min(ht) {
            for x in (lo.x.max(0.0) as u32)..(hi.x.max(0.0) as u32).min(w) {
                let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let t = ((c - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
                let d = &mut dist[(y * w + x) as usize];
                *d = d.min(c.distance(a + ab * t));
            }
        }
    }
    let data: Vec<u8> = dist.iter().flat_map(|d| [255, 255, 255, ((rad + 0.5 - d).clamp(0.0, 1.0) * 255.0) as u8]).collect();
    Image::new(Extent3d { width: w, height: ht, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

/// a line said: from t0 film seconds, its words shown over voix seconds, the voice started with it
#[derive(Component)]
pub(super) struct Bulle { pub t0: f32, pub voix: f32, pub sp: usize, pub rouge: bool, pub dit: bool }
#[derive(Component)]
pub(super) struct Signe(pub f32); // shown from that film time
#[derive(Component)]
pub(super) struct Secoue; // the swearing's words shake

// the bubble, under parent: id seeds its words (a line always gets the same signs), g its signs, toi: the player's own animal
#[allow(clippy::too_many_arguments)]
pub(super) fn bulle(commands: &mut Commands, images: &mut Assets<Image>, look: &Look, c: &Cartes, parent: Entity, sp: usize, id: u32, g: usize, voix: f32, t0: f32, rouge: bool, toi: bool) -> Entity {
    let hue = hex(&c.especes[sp].hue);
    let mix = |a: Color, b: Color, k: f32| Color::from(Srgba::from(a).mix(&Srgba::from(b), k)); // the CSS's color-mix in srgb
    let encre = if rouge { hex("#c42a2a") } else { mix(hex("#1d1426"), hue, 0.68) };
    let b = commands.spawn((Bulle { t0, voix, sp, rouge, dit: false }, Visibility::Hidden, ChildOf(parent),
        Node { flex_direction: FlexDirection::Column, max_width: Val::Px(290.0), padding: UiRect::new(Val::Px(20.0), Val::Px(20.0), Val::Px(12.0), Val::Px(15.0)), row_gap: Val::Px(4.0),
            border: UiRect::all(Val::Px(4.0)), border_radius: BorderRadius::all(Val::Px(30.0)), ..default() },
        BackgroundColor(hex("#fff8ea")), BorderColor::all(hue), Outline::new(Val::Px(2.5), Val::ZERO, hex("#1f1629")),
        BoxShadow::new(hex("#00000070"), Val::Px(0.0), Val::Px(7.0), Val::Px(0.0), Val::Px(10.0)), UiTransform::default())).id();
    let nom = if toi { format!("{} · toi", c.especes[sp].nick) } else { c.especes[sp].nick.clone() };
    commands.spawn((Text::new(nom), look.shantell(13.0), TextColor(mix(Color::BLACK, hue, 0.6)), ChildOf(b)));
    let bloc = commands.spawn((Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(-4.0), row_gap: Val::Px(-2.0), ..default() }, ChildOf(b))).id();
    let (mut n, mut i, mut mots) = (g, 0, Vec::new());
    while n > 0 { let k = n.min(2 + (hache(&format!("{id}:{i}")) % 4) as usize); mots.push((format!("{id}-{i}"), k)); n -= k; i += 1; }
    let h = if rouge { 29.0 } else { 27.0 };
    for (j, (txt, k)) in mots.iter().enumerate() {
        let im = images.add(mot(txt, *k, PLUME[sp]));
        let w = (*k as f32 * 13.0 + 2.0 * PAD) * h / 27.0;
        let mut e = commands.spawn((Signe(t0 + voix * j as f32 / mots.len() as f32), Visibility::Hidden, ImageNode { image: im, color: encre, ..default() },
            Node { width: Val::Px(w), height: Val::Px(h + 4.0 * h / 27.0), ..default() }, UiTransform::default(), ChildOf(bloc)));
        if rouge { e.insert(Secoue); }
    }
    b
}

// the bubbles at film time t: popped in with a bounce, the voice at their start, the words in turn, the swearing shaking
pub(super) fn tenir(t: f32, bulles: &mut Query<(&mut Bulle, &mut Visibility, &mut UiTransform), Without<Signe>>, signes: &mut Query<(&Signe, &mut Visibility, &mut UiTransform, Has<Secoue>), Without<Bulle>>) {
    for (mut b, mut v, mut tr) in bulles.iter_mut() {
        let u = (t - b.t0) / 0.42;
        *v = if u >= 0.0 { Visibility::Inherited } else { Visibility::Hidden };
        tr.scale = Vec2::splat(if (0.0..1.0).contains(&u) { 1.0 + 0.3 * (1.0 - u) * (u * 9.0).sin() - 0.6 * (1.0 - u).powi(4) } else { 1.0 });
        if u >= 0.0 && !b.dit { b.dit = true; crate::sons::parler(b.sp, b.voix, b.rouge); }
    }
    for (s, mut v, mut tr, sec) in signes.iter_mut() {
        *v = if t >= s.0 { Visibility::Inherited } else { Visibility::Hidden };
        if sec { tr.translation = Val2::px(((t * 70.0).sin() * 1.5).round(), ((t * 53.0).cos() * 1.2).round()); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the alphabet: 30 signs of 2 or 3 strokes inside their 13 × 27 cell; a word's image has ink, and the same text the same signs
    #[test]
    fn alphabet_et_mots() {
        let a = alpha();
        assert_eq!(a.len(), 30);
        assert!(a.iter().all(|g| (2..=3).contains(&g.len()) && g.iter().flatten().all(|p| (0.0..=13.0).contains(&p.x) && (0.0..=23.0).contains(&p.y))));
        assert!(a.iter().any(|g| g.len() == 3) && a.iter().any(|g| g.len() == 2));
        let m = mot("3-0", 4, PLUME[2]);
        let encre = m.data.as_ref().unwrap().chunks(4).filter(|p| p[3] > 128).count();
        assert!(encre > 300, "{encre}");
        assert_eq!(m.data, mot("3-0", 4, PLUME[2]).data);
        assert_eq!(hache("a"), 0xe40c292c);
    }
}
