// The world spawned from the file: one entity per object or instance, its mesh and material shared, the far ones culled past the fog, the stones' LODs.
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    camera::visibility::{RenderLayers, VisibilityRange},
    light::{NotShadowCaster, NotShadowReceiver},
    math::Affine2,
    mesh::MeshTag,
    pbr::ExtendedMaterial,
    prelude::*,
    render::storage::ShaderBuffer,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::collections::HashMap;
use super::{fichier::*, materiaux::*, textures::{nuages, ombres}};

/// a cloud field (or the cold's streaks, trainee), where the export left it: the weather (meteo.rs) blows it east and fades it
#[derive(Component)]
pub struct Nuee { pub x0: f32, pub trainee: bool }
/// how far past the fog's reach a thing still shows (its radius), and from where (the far stones): meteo.rs moves its VisibilityRange with the region's fog
#[derive(Component)]
pub struct Portee { pub r: f32, pub debut: f32 }

/// kit.js's SHADOW_ONLY layer and LOD_D
pub const SHADOW_ONLY: usize = 3;
pub const LOD_D: f32 = 30.0;

// an instance's colour (three's instanceColor, linear) as its MeshTag: sRGB bytes, bit 24 = it has one; a fallen leaf's seed (0–1) in bits 25–31
pub fn tag(c: Option<[f32; 3]>, seed: Option<f32>) -> u32 {
    let s = c.map_or(0, |c| { let s = Srgba::from(LinearRgba::rgb(c[0], c[1], c[2])).to_u8_array(); s[0] as u32 | (s[1] as u32) << 8 | (s[2] as u32) << 16 | 1 << 24 });
    s | seed.map_or(0, |x| ((x.clamp(0.0, 1.0) * 127.0).round() as u32) << 25)
}

pub fn material(m: &Mat, tex: &[Option<(Handle<Image>, Affine2)>]) -> StandardMaterial {
    let c = m.color;
    let map = m.map.and_then(|i| tex[i].clone());
    StandardMaterial {
        base_color: Color::linear_rgba(c[0], c[1], c[2], m.opacity),
        perceptual_roughness: m.rough,
        metallic: m.metal,
        emissive: LinearRgba::rgb(m.emissive[0], m.emissive[1], m.emissive[2]),
        alpha_mode: if m.transparent { AlphaMode::Blend } else if m.alpha_test > 0.0 { AlphaMode::Mask(m.alpha_test) } else { AlphaMode::Opaque },
        double_sided: m.side == 2,
        cull_mode: match m.side { 2 => None, 1 => Some(bevy::render::render_resource::Face::Front), _ => Some(bevy::render::render_resource::Face::Back) },
        unlit: m.kind == "MeshBasicMaterial",
        fog_enabled: m.fog,
        uv_transform: map.as_ref().map_or(Affine2::IDENTITY, |(_, a)| *a),
        emissive_texture: map.as_ref().filter(|_| m.emissive.iter().any(|&e| e > 0.0)).map(|(h, _)| h.clone()), // shortcut: a mapped glowing material glows its map (three's emissiveMap, not exported: only desert.js's lava has one, its map), export it if another differs
        base_color_texture: map.map(|(h, _)| h),
        ..default()
    }
}

/// the town's bridge that falls (vignette.js T.weak), each piece where it rests: dangers/ moves them
#[derive(Component)]
pub struct PontFaible(pub Mat4);
#[derive(Resource, Clone)]
pub struct Lieu { fog: (Vec4, Vec4), meteo: Handle<ShaderBuffer>, vide: Handle<Image>, ombre: Handle<Image>, ao: (Handle<Image>, Vec4, Vec4, Vec4) } // what every world material shares: the hemisphere, the fog, the empty kinds texture
impl Lieu { pub fn fog(&self) -> (Vec4, Vec4) { self.fog } } // (colour, near/far), dangers/'s waves fog as the water

pub fn lieu_vide(images: &mut Assets<Image>) -> Handle<Image> { images.add(Image::new(Extent3d { width: 1, height: 1, depth_or_array_layers: 1 }, TextureDimension::D2, vec![0; 4], TextureFormat::Rg16Float, RenderAssetUsages::RENDER_WORLD)) }

pub fn monde_mat(f: &Fichier, m: &Mat, tex: &[Option<(Handle<Image>, Affine2)>], l: &Lieu, images: &mut Assets<Image>) -> MondeMat {
    let mut u = MondeU { fog: Vec4::W * if m.fog { 1.0 } else { 0.0 }, fog_range: l.fog.1.with_z(if m.kind == "MeshStandardMaterial" { 1.0 } else { 0.0 }), box_: Vec4::ZERO, ao_box: l.ao.1, ao_tint: if m.kind == "MeshStandardMaterial" && !m.no_ao { l.ao.2 } else { Vec4::ZERO }, ao_cold: l.ao.3, rosettes: [Vec4::ZERO; 3], n_rosettes: 0, vif: (m.map.is_some() && m.emissive.iter().all(|&e| e > 0.5)) as u32 }; // the lava (desert.js glow, the only white-glowing mapped one) stays in colour, as in vignette.js
    let mut kinds = l.vide.clone();
    if let Some(s) = m.sol.map(|i| &f.monde.sols[i]) {
        let ville = s.x0 < 0.0 && s.x0 > -60.0 && s.z0 < 0.0 && s.z0 > -60.0; // the town's own ground (±56 m round the god): kept here too, the feast repaints it (salle/film.rs)
        let mut im = Image::new(Extent3d { width: s.w, height: s.h, depth_or_array_layers: 1 }, TextureDimension::D2, f.u8s(s.data).to_vec(), TextureFormat::Rgba8Unorm, if ville { RenderAssetUsages::default() } else { RenderAssetUsages::RENDER_WORLD });
        im.sampler = ImageSampler::linear(); // clamped, as three's DataTexture
        for (r, p) in u.rosettes.iter_mut().zip(&s.rosettes) { *r = Vec4::new(p[0], p[1], 0.0, 0.0); }
        u.box_ = Vec4::new(s.x0, s.z0, s.ppm, s.ppm);
        u.n_rosettes = s.rosettes.len().min(3) as u32;
        kinds = images.add(im);
    }
    ExtendedMaterial { base: material(m, tex), extension: MondeExt { u, kinds, ombre: l.ombre.clone(), ao: l.ao.0.clone(), meteo: l.meteo.clone(), sol: m.sol.is_some(), vent: m.vent, profond: m.transparent && m.depth_write } }
}

// a thing lit as the world (hemisphere, fog, weather) but neither a ground nor in the wind, and with no baked occlusion: it moves (monstres/)
pub fn mat_nu(m: &Mat, l: &Lieu) -> MondeMat {
    let u = MondeU { fog: Vec4::W * if m.fog { 1.0 } else { 0.0 }, fog_range: l.fog.1.with_z(if m.kind == "MeshStandardMaterial" { 1.0 } else { 0.0 }), box_: Vec4::ZERO, ao_box: l.ao.1, ao_tint: Vec4::ZERO, ao_cold: l.ao.3, rosettes: [Vec4::ZERO; 3], n_rosettes: 0, vif: 1 };
    ExtendedMaterial { base: material(m, &[]), extension: MondeExt { u, kinds: l.vide.clone(), ombre: l.ombre.clone(), ao: l.ao.0.clone(), meteo: l.meteo.clone(), sol: false, vent: 0, profond: m.transparent && m.depth_write } }
}

pub struct Mats<'a> { pub buffers: &'a mut Assets<ShaderBuffer>, pub monde: &'a mut Assets<MondeMat>, pub ciel: &'a mut Assets<Ciel>, pub eau: &'a mut Assets<Eau> }


pub fn construire(f: &Fichier, commands: &mut Commands, meshes: &mut Assets<Mesh>, mats: Mats, images: &mut Assets<Image>) {
    let Mats { buffers, monde, ciel, eau } = mats;
    let clouds = images.add(nuages());
    let fog = f.monde.scene.fog.as_ref().map_or((Vec4::ZERO, Vec4::new(1e9, 1e9, 0.0, 0.0)), |f| (Vec4::new(f.color[0], f.color[1], f.color[2], 0.0), Vec4::new(f.near, f.far, 0.0, 0.0)));
    let w = &f.monde;
    let tex: Vec<_> = w.textures.iter().map(|t| Some((images.add(image(t)), Affine2::from_scale_angle_translation(Vec2::from(t.repeat), 0.0, Vec2::from(t.offset))))).collect();
    let mut mesh_of: HashMap<(usize, usize, bool, bool), Handle<Mesh>> = HashMap::new();
    let mut mat_of: HashMap<usize, Handle<MondeMat>> = HashMap::new();
    let pi = std::f32::consts::PI;
    let hemi = w.scene.hemi.as_ref().map_or((Vec4::ZERO, Vec4::ZERO), |h| (Vec3::from(h.sky).extend(h.intensity / pi), Vec3::from(h.ground).extend(0.0)));
    let vide = images.add(Image::new(Extent3d { width: 1, height: 1, depth_or_array_layers: 1 }, TextureDimension::D2, vec![0; 4], TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD));
    // the centre's weather until meteo.rs sets each region's (and the wind's start, nuage.w)
    let nuage = w.scene.sun.as_ref().map_or(Vec4::ZERO, |s| Vec4::new(s.dir[0] / s.dir[1], s.dir[2] / s.dir[1], 0.5, 0.0));
    let loin = fog.1.y;
    // ao_tint.w = its strength, 0 = none (no bake, or a noAO material); ao_cold.a = 1 when the cold's wedge has its own tint
    let ao = w.ao.as_ref().map_or((lieu_vide(images), Vec4::ZERO, Vec4::ZERO, Vec4::ZERO), |a| {
        let mut im = Image::new(Extent3d { width: a.w, height: a.h, depth_or_array_layers: 1 }, TextureDimension::D2, f.u8s(a.data.map(|(o, n)| (o, 2 * n))).to_vec(), TextureFormat::Rg16Float, RenderAssetUsages::RENDER_WORLD);
        im.sampler = ImageSampler::linear();
        (images.add(im), Vec4::from(a.r#box), Vec3::from(a.tint).extend(a.k), Vec4::from(a.cold))
    });
    let meteo = buffers.add(ShaderBuffer::from(vec![hemi.0, hemi.1, fog.0.with_w(fog.1.y), nuage, Vec4::ZERO, Vec4::ZERO].iter().map(|v| v.to_array()).collect::<Vec<_>>()));
    commands.insert_resource(MeteoBuf(meteo.clone()));
    let lieu = Lieu { fog, meteo: meteo.clone(), vide, ombre: images.add(ombres(f)), ao };
    commands.insert_resource(lieu.clone()); // for what moves in the world and is lit as it (monstres/)
    let (mut spawned, mut skipped) = (0, 0);
    // TOHU_SANS=veg,decor,pierres,sol: leaves these out, to see what each costs (a measure, as the JS game's F1–F12)
    let sans = std::env::var("TOHU_SANS").unwrap_or_default();
    let sans = |k: &str| sans.split(',').any(|x| x == k);
    for o in &w.objects {
        if sans(&o.cat) || (sans("pierres") && (o.lod > 0 || o.shadow_only)) { continue; }
        let g = &w.geometries[o.geo];
        // a multi-material mesh draws each group with its own material; else the whole geometry with the one
        let parts: Vec<(Option<(usize, usize)>, usize)> =
            if o.mats.len() > 1 && !g.groups.is_empty() { g.groups.iter().map(|&(s, c, mi)| (Some((s, c)), o.mats[mi.min(o.mats.len() - 1)])).collect() } else { vec![(None, o.mats[0])] };
        let base = Mat4::from_cols_array(&o.matrix);
        let insts: Vec<Mat4> = if o.inst.is_some() { f.f32s(o.inst).chunks_exact(16).map(|c| base * Mat4::from_cols_slice(c)).collect() } else { vec![base] };
        let cols: Vec<Option<[f32; 3]>> = if o.inst_col.is_some() { v3(&f.f32s(o.inst_col)).into_iter().map(Some).collect() } else { vec![None; insts.len()] };
        let seeds: Vec<Option<f32>> = if o.inst_seed.is_some() { f.f32s(o.inst_seed).into_iter().map(Some).collect() } else { vec![None; insts.len()] };
        for (gi, (range, mi)) in parts.iter().enumerate() {
            let m = &w.materials[*mi];
            if sans("sol") && m.sol.is_some() { continue; }
            let uni = |k: &str| m.uniforms.as_ref().and_then(|u| u.get(k)).cloned();
            let u = |k: &str| uni(k).and_then(|v| serde_json::from_value::<[f32; 3]>(v).ok()).map(|c| Vec4::new(c[0], c[1], c[2], 1.0));
            let num = |k: &str| uni(k).and_then(|v| v.as_f64()).map(|x| x as f32);
            if let (Some(zenith), Some(horizon)) = (u("zenith"), u("horizon")) {
                let mh = meshes.add(mesh(f, g, *range, false, false));
                commands.spawn((Mesh3d(mh), MeshMaterial3d(ciel.add(Ciel { zenith, horizon, meteo: meteo.clone() })), Transform::from_matrix(base).with_translation(Vec3::ZERO), NotShadowCaster, NotShadowReceiver)); // centred on the world: its 380 m hold it all, and the shader looks from the eye
                spawned += 1;
                continue;
            }
            let water = if let (Some(deep), Some(mt), Some(top), Some(hor), Some(sun), Some(sd), Some(map)) = (num("deep"), uni("mapT").and_then(|v| serde_json::from_value::<[f32; 9]>(v).ok()), u("vxTop"), u("vxHor"), u("vxSun"), u("vxSunDir"), m.uniforms.as_ref().and_then(|u| u.get("map")).and_then(|t| t.get("tex")).and_then(|t| t.as_u64()).and_then(|t| tex[t as usize].clone())) {
                let u = EauU { top, hor, sun, sun_dir: sd.truncate().extend(deep), map_t: Vec4::new(mt[0], mt[1], mt[3], mt[4]), map_o: Vec4::new(mt[6], mt[7], if m.fog { 1.0 } else { 0.0 }, 0.0), fog: fog.0, fog_range: fog.1 };
                Some(MeshMaterial3d(eau.add(Eau { u, map: map.0, clouds: clouds.clone(), meteo: meteo.clone() })))
            } else { None };
            if let Some(wm) = water {
                let mh = mesh_of.entry((o.geo, gi, false, false)).or_insert_with(|| meshes.add(mesh(f, g, *range, false, false))).clone();
                for t in &insts {
                    let mut e = commands.spawn((Mesh3d(mh.clone()), Transform::from_matrix(*t), NotShadowCaster, wm.clone()));
                    if !o.recv { e.insert(NotShadowReceiver); }
                    spawned += 1;
                }
                continue;
            }
            if m.kind == "ShaderMaterial" {
                skipped += 1; // the sky and the water: their own shaders, next step
                continue;
            }
            let mh = mesh_of.entry((o.geo, gi, m.vcol, m.flat)).or_insert_with(|| meshes.add(mesh(f, g, *range, m.vcol, m.flat))).clone();
            let mat = mat_of.entry(*mi).or_insert_with(|| monde.add(monde_mat(f, m, &tex, &lieu, images))).clone();
            let r = meshes.get(&mh).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3().map(|p| { let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| (lo.min(Vec3::from(*v)), hi.max(Vec3::from(*v)))); (hi - lo).length() * 0.5 })).unwrap_or(0.0);
            for ((t, c), sd) in insts.iter().zip(&cols).zip(&seeds) {
                let mut e = commands.spawn((Mesh3d(mh.clone()), MeshMaterial3d(mat.clone()), Transform::from_matrix(*t)));
                // past the fog nothing shows (vignette.js frame): not drawn at all; the stones rounded near, boxes far (kit.instances far); merging them by 16 m block,
                // as kit.instances cuts them, measured +2.4 ms GPU on the laptop (07/12): one entity each
                // the radius half a metre up: Bevy keeps every distinct range for good, 65536 at most (past that the heroes vanished)
                let p = match o.lod { 1 => None, 2 => Some(Portee { r: 0.0, debut: LOD_D }), _ => Some(Portee { r: (r * t.to_scale_rotation_translation().0.max_element() * 2.0).ceil() / 2.0, debut: 0.0 }) };
                e.insert(match &p { Some(p) => VisibilityRange { start_margin: p.debut..p.debut, end_margin: loin + p.r..loin + p.r, use_aabb: p.debut == 0.0 }, None => VisibilityRange::abrupt(0.0, LOD_D) });
                if let Some(p) = p { e.insert(p); }
                if o.cat == "ciel" && m.kind == "MeshLambertMaterial" { e.insert(Nuee { x0: t.w_axis.x, trainee: !m.depth_write }); }
                if o.hidden { e.insert(Visibility::Hidden); }
                if c.is_some() || sd.is_some() { e.insert(MeshTag::new(tag(*c, *sd))); }
                if o.shadow_only { e.insert(RenderLayers::layer(SHADOW_ONLY)); } // a stone's plain box (kit.instances proxy): only the sun sees it
                if !o.cast { e.insert(NotShadowCaster); }
                if !o.recv { e.insert(NotShadowReceiver); }
                if o.name == "pont-faible" { e.insert(PontFaible(*t)); }
                if let Some(i) = o.pont { e.insert(crate::dangers::ponts::Pont(i, t.w_axis.y)); } // a rope bridge's part: it falls when cut
                spawned += 1;
            }
        }
    }
    info!("monde : {spawned} entités, {} maillages, {} matériaux, {skipped} parties en ShaderMaterial laissées", mesh_of.len(), mat_of.len());
}
