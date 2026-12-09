// The pictures the world's shaders read, made here as the JS game makes them: the clouds' shadows, the clouds the water mirrors.
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use super::fichier::*;

// the clouds' shadows (vignette.js cloudMap): the cloud layer seen from above, white where a cloud is, 256² over 640 m (2.5 m a texel), tiling as the sky wraps every 640 m
pub fn ombres(f: &Fichier) -> Image {
    const P: i32 = 256;
    let mut data = vec![0u8; (P * P) as usize];
    let w = &f.monde;
    let cloud = |o: &&Obj| { let m = &w.materials[o.mats[0]]; m.kind == "MeshLambertMaterial" && m.transparent && m.depth_write };
    if let Some(o) = w.objects.iter().filter(cloud).find(|o| o.matrix[12].abs() < 320.0) { // the middle one of the three alike fields side by side
        let g = &w.geometries[o.geo];
        let m = Mat4::from_cols_array(&o.matrix);
        let p: Vec<Vec2> = v3(&f.f32s(g.pos)).iter().map(|v| { let q = m.transform_point3(Vec3::from(*v)); Vec2::new((q.x + 320.0) / 2.5, (320.0 - q.z) / 2.5) }).collect();
        let idx: Vec<u32> = if g.idx.is_some() { f.u32s(g.idx) } else { (0..p.len() as u32).collect() };
        for t in idx.chunks_exact(3) {
            let (a, b, c) = (p[t[0] as usize], p[t[1] as usize], p[t[2] as usize]);
            let area = (b - a).perp_dot(c - a);
            if area.abs() < 1e-9 { continue; }
            let (lo, hi) = (a.min(b).min(c).floor(), a.max(b).max(c).ceil());
            for y in lo.y as i32..hi.y as i32 {
                for x in lo.x as i32..hi.x as i32 {
                    let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    if (b - q).perp_dot(c - q) / area >= 0.0 && (c - q).perp_dot(a - q) / area >= 0.0 && (a - q).perp_dot(b - q) / area >= 0.0 {
                        data[(y.rem_euclid(P) * P + x.rem_euclid(P)) as usize] = 255;
                    }
                }
            }
        }
    }
    let mut im = Image::new(Extent3d { width: P as u32, height: P as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::R8Unorm, RenderAssetUsages::RENDER_WORLD);
    im.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, ..ImageSamplerDescriptor::linear() });
    im
}

// the clouds the water mirrors (voxelfx.js): 256² of a tiling fbm, built here as there
pub fn nuages() -> Image {
    const P: i32 = 256;
    let hash = |i: i32, j: i32, s: i32| {
        let mut h = (i as u32).wrapping_mul(374761393).wrapping_add((j as u32).wrapping_mul(668265263)).wrapping_add((s as u32).wrapping_mul(982451653));
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        (h ^ (h >> 16)) as f64 / 4294967296.0
    };
    let sm = |t: f64| t * t * (3.0 - 2.0 * t);
    let noise = |x: f64, y: f64, p: i32, s: i32| {
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        let (u, v) = (sm(x - i as f64), sm(y - j as f64));
        let (a, b, c, d) = (hash(i.rem_euclid(p), j.rem_euclid(p), s), hash((i + 1).rem_euclid(p), j.rem_euclid(p), s), hash(i.rem_euclid(p), (j + 1).rem_euclid(p), s), hash((i + 1).rem_euclid(p), (j + 1).rem_euclid(p), s));
        a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
    };
    let fbm = |x: f64, y: f64| {
        let (mut t, mut a, mut n) = (0.0, 0.5, 0.0);
        for k in 0..5 { let c = 32.0 / 2f64.powi(k); t += a * noise(x / c, y / c, (P as f64 / c).round() as i32, 91 + k); n += a; a *= 0.5; }
        t / n
    };
    let data: Vec<u8> = (0..P * P).map(|n| (fbm((n % P) as f64, (n / P) as f64).clamp(0.0, 1.0) * 255.0).round() as u8).collect();
    let mut im = Image::new(Extent3d { width: P as u32, height: P as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::R8Unorm, RenderAssetUsages::RENDER_WORLD);
    im.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, ..ImageSamplerDescriptor::linear() });
    im
}
