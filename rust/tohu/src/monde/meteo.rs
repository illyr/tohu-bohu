// Each region's weather (vignette.js WEATHER and weather()): where the eye stands picks a sky, a fog, a sun, a sky light, clouds or high streaks and snow,
// and the world eases towards it in a few seconds (a jump of the eye takes it at once). The clouds and the streaks drift east at 2.5 m/s, wrapping every 640 m,
// their shadows with them (monde.wesl reads the same clock). The snow falls round the eye where the weather has some (neige.wesl).
use super::{construire::{Nuee, Portee}, materiaux::{Ciel, Eau, MeteoBuf, MondeMat}, neige::{neige, Neige, NeigeTag}};
use bevy::{
    camera::visibility::VisibilityRange,
    prelude::*,
    render::storage::ShaderBuffer,
};

// zenith, horizon (the fog's colour too), the fog's reach, the sun, its strength, the hemisphere's sky and ground, its strength, the clouds' cover,
// how much sun their shadows take, their colour and glow (where they show: elsewhere they keep the last ones), the snow, the high streaks
struct W { zenith: &'static str, horizon: &'static str, reach: f32, sun: &'static str, power: f32, sky: &'static str, ground: &'static str, fill: f32, clouds: f32, shade: f32, cloud: Option<(&'static str, &'static str)>, snow: f32, streaks: f32 }
const CENTRE: usize = 0;
const WEATHER: [W; 5] = [
    W { zenith: "4F86C6", horizon: "D4DEE6", reach: 150., sun: "FFF0D4", power: 2.9, sky: "C2D6EA", ground: "7A6A56", fill: 1.9, clouds: 0.75, shade: 0.5, cloud: Some(("F4F5F6", "C2CAD2")), snow: 0., streaks: 0. }, // centre
    W { zenith: "E9A95E", horizon: "FBE2AE", reach: 175., sun: "FFD8A0", power: 3.4, sky: "FFE4B4", ground: "B07444", fill: 1.2, clouds: 0., shade: 0., cloud: None, snow: 0., streaks: 0. }, // desert
    W { zenith: "2F6F8F", horizon: "F0C6CF", reach: 150., sun: "FFC2A0", power: 2.8, sky: "9EC4E8", ground: "7C8ED4", fill: 1.9, clouds: 0., shade: 0., cloud: None, snow: 1., streaks: 1. }, // froid
    W { zenith: "2F8FE8", horizon: "E4F2DC", reach: 170., sun: "FFF6DC", power: 3.3, sky: "CFE8FF", ground: "86B040", fill: 2.0, clouds: 0.8, shade: 0.45, cloud: Some(("A4AAB0", "E4EAF0")), snow: 0., streaks: 0. }, // campagne
    W { zenith: "3A74B8", horizon: "E8D8B2", reach: 175., sun: "FFE6B0", power: 3.0, sky: "BCD6F0", ground: "8A7A40", fill: 1.6, clouds: 0., shade: 0., cloud: None, snow: 0., streaks: 0. }, // montagne
];
const DESERT: usize = 1; const FROID: usize = 2; const CAMPAGNE: usize = 3; const MONTAGNE: usize = 4;
pub(super) const NOMS: [&str; 5] = ["centre", "desert", "froid", "campagne", "montagne"];

// carte.js cellAt(x, z).zone: the 2 m cell's centre, in design units (K), by zoneOf; off the map, none (the last one stays)
pub(super) fn zone(x: f32, z: f32) -> Option<usize> {
    const K: f32 = 1.1; const M: f32 = 2.0; const HALF: f32 = 165.0; const N: i32 = 165;
    let (i, j) = (((x + HALF) / M).floor() as i32, ((z + HALF) / M).floor() as i32);
    if i < 0 || j < 0 || i >= N || j >= N { return None; }
    let (u, v) = (((i as f32 + 0.5) * M - HALF) / K, ((j as f32 + 0.5) * M - HALF) / K);
    Some(if u.abs().max(v.abs()) < 50.0 { CENTRE } else if v.abs() >= u.abs() { if v < 0.0 { FROID } else { CAMPAGNE } } else if u < 0.0 { MONTAGNE } else { DESERT })
}

// the weather now, in linear colours as three.js lerps them
#[derive(Clone, Copy, PartialEq)]
struct T { zenith: Vec3, horizon: Vec3, reach: f32, sun: Vec3, power: f32, sky: Vec3, ground: Vec3, fill: f32, clouds: f32, shade: f32, cloud: Vec3, glow: Vec3, snow: f32, streaks: f32 }
fn lin(h: &str) -> Vec3 { LinearRgba::from(Srgba::hex(h).unwrap()).to_vec3() }
impl T {
    fn of(w: &W, was: &T) -> T {
        let (cloud, glow) = w.cloud.map_or((was.cloud, was.glow), |(c, g)| (lin(c), lin(g)));
        T { zenith: lin(w.zenith), horizon: lin(w.horizon), reach: w.reach, sun: lin(w.sun), power: w.power, sky: lin(w.sky), ground: lin(w.ground), fill: w.fill, clouds: w.clouds, shade: w.shade, cloud, glow, snow: w.snow, streaks: w.streaks }
    }
    fn lerp(&self, o: &T, k: f32) -> T {
        let (v, f) = (|a: Vec3, b: Vec3| a.lerp(b, k), |a: f32, b: f32| a + (b - a) * k);
        T { zenith: v(self.zenith, o.zenith), horizon: v(self.horizon, o.horizon), reach: f(self.reach, o.reach), sun: v(self.sun, o.sun), power: f(self.power, o.power), sky: v(self.sky, o.sky), ground: v(self.ground, o.ground), fill: f(self.fill, o.fill),
            clouds: f(self.clouds, o.clouds), shade: f(self.shade, o.shade), cloud: v(self.cloud, o.cloud), glow: v(self.glow, o.glow), snow: f(self.snow, o.snow), streaks: f(self.streaks, o.streaks) }
    }
    // close enough to stop easing: under a thousandth of a colour, a centimetre of fog
    fn near(&self, o: &T) -> bool {
        let c = [(self.zenith, o.zenith), (self.horizon, o.horizon), (self.sun, o.sun), (self.sky, o.sky), (self.ground, o.ground), (self.cloud, o.cloud), (self.glow, o.glow)].iter().all(|(a, b)| a.distance(*b) < 1e-3);
        c && [(self.reach, o.reach)].iter().all(|(a, b)| (a - b).abs() < 1e-2) && [(self.power, o.power), (self.fill, o.fill), (self.clouds, o.clouds), (self.shade, o.shade), (self.snow, o.snow), (self.streaks, o.streaks)].iter().all(|(a, b)| (a - b).abs() < 1e-3)
    }
}

#[derive(Resource)]
pub(super) struct Meteo { now: T, zone: usize, done: bool, eye: Vec3, loin: f32, w0: Option<f32> }

impl Meteo { pub(super) fn horizon(&self) -> Vec3 { self.now.horizon } }

pub struct MeteoPlugin;
impl Plugin for MeteoPlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "neige.wesl");
        let c = T::of(&WEATHER[CENTRE], &T { zenith: Vec3::ZERO, horizon: Vec3::ZERO, reach: 0., sun: Vec3::ZERO, power: 0., sky: Vec3::ZERO, ground: Vec3::ZERO, fill: 0., clouds: 0., shade: 0., cloud: Vec3::ZERO, glow: Vec3::ZERO, snow: 0., streaks: 0. });
        app.add_plugins(MaterialPlugin::<Neige>::default())
            .insert_resource(Meteo { now: c, zone: CENTRE, done: false, eye: Vec3::NAN, loin: 0.0, w0: None })
            .add_systems(Startup, neige)
            .add_systems(PostUpdate, (meteo, vent).before(TransformSystems::Propagate));
    }
}

// TOHU_ZONE=froid: the weather of that region wherever the eye is (to look at a region's sky from the views 1–5); =bascule: the next region every 4 s, to measure the easing
fn force(t: f32) -> Option<usize> {
    let z = std::env::var("TOHU_ZONE").ok()?;
    if z == "bascule" { return Some((t / 4.0) as usize % 5); }
    NOMS.iter().position(|n| *n == z)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn meteo(time: Res<Time>, mut m: ResMut<Meteo>, buf: Res<MeteoBuf>, mut buffers: ResMut<Assets<ShaderBuffer>>, cam: Query<&GlobalTransform, With<crate::camera::Oeil>>, mut mondes: ResMut<Assets<MondeMat>>, mut ciels: ResMut<Assets<Ciel>>, mut eaux: ResMut<Assets<Eau>>,
    mut sun: Query<&mut DirectionalLight, Without<super::ombre::Mobile>>, mut nuees: Query<(&Nuee, &MeshMaterial3d<MondeMat>, &mut Visibility), Without<NeigeTag>>, mut neiges: Query<(&MeshMaterial3d<Neige>, &mut Visibility), With<NeigeTag>>,
    mut neige_mats: ResMut<Assets<Neige>>, mut portees: Query<(&Portee, &mut VisibilityRange)>) {
    let Ok(eye) = cam.single().map(|t| t.translation()) else { return };
    let jump = !(eye.distance(m.eye) < 5.0); // the first frame, a key's view: at once (vignette.js snap)
    m.eye = eye;
    let z = force(time.elapsed_secs()).or_else(|| zone(eye.x, eye.z)).unwrap_or(m.zone);
    if z != m.zone || jump { m.zone = z; m.done = false; }
    if m.done { return; }
    let goal = T::of(&WEATHER[m.zone], &m.now);
    let k = if jump { 1.0 } else { 1.0 - (-time.delta_secs() * 1.5).exp() };
    m.now = m.now.lerp(&goal, k);
    if m.now.near(&goal) { m.now = goal; m.done = true; }
    let n = m.now;
    // the far end of what is drawn: the fog's, never short of where it goes (5 m steps: the thousands of ranges rewritten a few times a crossing)
    let loin = (n.reach.max(goal.reach) / 5.0).ceil() * 5.0;
    if loin != m.loin {
        m.loin = loin;
        for (p, mut v) in &mut portees { v.end_margin = loin + p.r..loin + p.r; }
    }
    let w0 = *m.w0.get_or_insert_with(|| nuees.iter().filter(|(c, ..)| !c.trainee).map(|(c, ..)| c.x0).fold(f32::MAX, f32::min) + 640.0);
    let (fog, pi) = (n.horizon.extend(0.0), std::f32::consts::PI);
    // the world's materials share one buffer: written in place, nothing re-specialised (monde.rs MeteoBuf)
    if let Some(mut b) = buffers.get_mut(&buf.0) && let Some(v) = b.cast_slice_mut::<[f32; 4]>() {
        v[0] = n.sky.extend(n.fill / pi).to_array();
        v[1] = n.ground.extend(0.0).to_array();
        v[2] = n.horizon.extend(n.reach).to_array();
        v[3][2] = n.shade;
        v[3][3] = w0;
    }
    // the clouds' and the streaks' own two materials (6 entities)
    let ids: Vec<(bool, AssetId<MondeMat>)> = nuees.iter().map(|(c, h, _)| (c.trainee, h.id())).collect();
    for (trainee, id) in ids {
        let Some(mut mat) = mondes.get_mut(id) else { continue };
        if trainee { mat.base.base_color = mat.base.base_color.with_alpha(n.streaks * 0.45); }
        else { mat.base.base_color = Color::linear_rgba(n.cloud.x, n.cloud.y, n.cloud.z, n.clouds * 0.92); mat.base.emissive = LinearRgba::rgb(n.glow.x, n.glow.y, n.glow.z); }
    }
    for (_, c) in ciels.iter_mut() { c.zenith = n.zenith.extend(1.0); c.horizon = n.horizon.extend(1.0); }
    for (_, e) in eaux.iter_mut() { e.u.top = n.zenith.extend(1.0); e.u.hor = n.horizon.extend(1.0); e.u.sun = n.sun.extend(1.0); e.u.fog = fog; e.u.fog_range.y = n.reach; }
    for mut s in &mut sun { s.color = Color::linear_rgb(n.sun.x, n.sun.y, n.sun.z); s.illuminance = n.power; }
    for (c, _, mut v) in &mut nuees { v.set_if_neq(if (if c.trainee { n.streaks } else { n.clouds }) > 0.02 { Visibility::Inherited } else { Visibility::Hidden }); }
    for (h, mut v) in &mut neiges {
        v.set_if_neq(if n.snow > 0.02 { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(mut s) = neige_mats.get_mut(&h.0) { s.amount.x = n.snow; }
    }
}

// the wind: 2.5 m/s eastward, wrapping every 640 m; the same sum as monde.wesl's for the shadows, on the same clock (globals.time is Time's wrapped seconds)
fn vent(time: Res<Time>, m: Res<Meteo>, mut nuees: Query<(&Nuee, &mut Transform)>) {
    let Some(w0) = m.w0 else { return };
    let shift = (w0 + 2.5 * time.elapsed_secs_wrapped()).rem_euclid(640.0) - w0;
    for (c, mut t) in &mut nuees { t.translation.x = c.x0 + shift; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zones() {
        assert_eq!(zone(0.0, 16.5), Some(CENTRE));
        assert_eq!(zone(0.0, -120.0), Some(FROID));
        assert_eq!(zone(0.0, 120.0), Some(CAMPAGNE));
        assert_eq!(zone(-120.0, 0.0), Some(MONTAGNE));
        assert_eq!(zone(120.0, 0.0), Some(DESERT));
        assert_eq!(zone(200.0, 0.0), None);
    }
}
