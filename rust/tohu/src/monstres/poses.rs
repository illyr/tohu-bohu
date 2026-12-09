// jeu/monstres.js's poses, on the exported nodes (their rest, then the joints moved): u the beast's clock, k 0 asleep … 1 awake.
// three's rotation.set(x, y, z) is Euler XYZ, as glam's EulerRot::XYZ; every posed joint rests unturned (monstres.js pivot).
use bevy::prelude::*;
use std::collections::HashMap;

pub type Joints = HashMap<String, Vec<usize>>;
fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn rot(x: f32, y: f32, z: f32) -> Quat { Quat::from_euler(EulerRot::XYZ, x, y, z) }

// the nodes as they are posed this frame: n their transforms (from the rest), vis their visibility; roll: the whole beast's bank (the flyers)
pub fn poser(zone: &str, u: f32, k: f32, j: &Joints, n: &mut [Transform], vis: &mut [bool]) -> f32 {
    let at = |s: &str| j.get(s).map_or(&[][..], |v| v.as_slice());
    let one = |s: &str| at(s)[0];
    match zone {
        "froid" => { // the giant: hunched over its knees asleep, standing and roaring arms up awake
            let breath = (u * 0.8).sin() * 0.03 * (1.0 - k);
            n[one("hips")].translation.y = mix(1.4, 4.4, k);
            for &h in at("hip") { n[h].rotation = rot(mix(-2.0, 0.0, k), 0.0, 0.0); }
            for &h in at("knee") { n[h].rotation = rot(mix(2.0, 0.0, k), 0.0, 0.0); }
            n[one("torso")].rotation = rot(mix(0.55, -0.15, k) + breath, 0.0, 0.0);
            n[one("head")].rotation = rot(mix(0.5, -0.35, k), 0.0, 0.0);
            n[one("jaw")].rotation = rot(mix(0.0, 0.5 + 0.1 * (u * 6.0).sin(), k), 0.0, 0.0);
            for (i, (&s, &e)) in at("shoulder").iter().zip(at("elbow")).enumerate() {
                let side = if i == 1 { 1.0 } else { -1.0 };
                n[s].rotation = rot(mix(-0.5, -2.6 + 0.25 * (u * 6.0 + i as f32 * std::f32::consts::PI).sin(), k) + breath, 0.0, side * mix(-0.35, 0.5, k));
                n[e].rotation = rot(mix(-1.3, -0.5, k), 0.0, 0.0);
            }
            0.0
        }
        "campagne" => { // the turtle: rises on its legs and stamps
            let b = one("body");
            n[b].translation.y = mix(0.7 + (u * 0.6).sin() * 0.06, 2.4 + (u * 4.5).sin().abs() * 0.25, k);
            n[b].rotation = rot(mix(0.0, -0.12 + (u * 9.0).sin() * 0.03, k), 0.0, 0.0);
            for (i, &l) in at("legs").iter().enumerate() {
                n[l].scale.y = mix(0.35, 1.0, k);
                n[l].rotation = rot(if i < 2 { (u * 4.5 + i as f32 * std::f32::consts::PI).sin() * 0.3 * k } else { 0.0 }, 0.0, 0.0);
            }
            let ne = one("neck");
            n[ne].translation.z = mix(3.8, 6.0, k);
            n[ne].rotation = rot(mix(0.1, -0.45, k), 0.0, 0.0);
            n[one("head")].rotation = rot(mix(0.2, 0.15, k), 0.0, 0.0);
            n[one("jaw")].rotation = rot(mix(0.0, 0.45 + (u * 6.0).sin() * 0.1, k), 0.0, 0.0);
            for &l in at("lids") { vis[l] = k < 0.4; }
            for (i, &t) in at("trees").iter().enumerate() { n[t].rotation = rot(0.0, 0.0, (u * 1.3 + i as f32).sin() * 0.03 + (u * 9.0).sin() * 0.06 * k); }
            0.0
        }
        "desert" => { // the dragon: fire in its jaws awake
            flap(j, n, u, k, 0.1, 0.3, 0.55, 1.6, 6.5);
            for (i, &x) in at("neck").iter().enumerate() { let i = i as f32; n[x].rotation = rot(mix(-0.12, -0.05, k) + (u * 1.2 - i * 0.5).sin() * 0.06, (u * 0.9 - i * 0.4).sin() * 0.08, 0.0); }
            n[one("head")].rotation = rot(mix(0.25, 0.35, k), 0.0, 0.0);
            n[one("jaw")].rotation = rot(mix(0.05, 0.5 + (u * 8.0).sin() * 0.1, k), 0.0, 0.0);
            let f = one("fire");
            vis[f] = k > 0.5;
            n[f].scale = Vec3::splat(0.8 + ((u * 37.0).sin() * 0.5 + 0.5) * 0.4); // shortcut: a fast wobble for three's Math.random() flicker
            for (i, &t) in at("tail").iter().enumerate() { n[t].rotation = rot(0.0, (u * 2.0 - i as f32 * 0.6).sin() * 0.12, 0.0); }
            0.35 * (1.0 - k) // banking round its circle while asleep
        }
        _ => { // the eagle: soars, a few flaps now and then; talons forward awake
            let beat = (u * 0.5).sin().max(0.0).powi(6);
            flap(j, n, u, k, 0.12, 0.05 + 0.35 * beat, 0.6, 3.0, 6.0);
            n[one("head")].rotation = rot(mix(0.1, 0.25, k), (u * 0.7).sin() * 0.3 * (1.0 - k), 0.0);
            n[one("jaw")].rotation = rot(mix(0.0, 0.2 + 0.2 * (u * 5.0).sin(), k), 0.0, 0.0);
            n[one("tail")].rotation = rot((u * 0.8).sin() * 0.05, 0.0, 0.0);
            for &l in at("legs") { n[l].rotation = rot(mix(0.0, -1.2, k), 0.0, 0.0); }
            0.35 * (1.0 - k)
        }
    }
}

// monstres.js flap: the tip lags the arm, a whip
#[allow(clippy::too_many_arguments)]
fn flap(j: &Joints, n: &mut [Transform], u: f32, k: f32, rest: f32, amp0: f32, amp1: f32, f0: f32, f1: f32) {
    let (ph, a) = (u * mix(f0, f1, k), mix(amp0, amp1, k));
    for (i, (&inner, &outer)) in j["inner"].iter().zip(&j["outer"]).enumerate() {
        let s = if i == 1 { 1.0 } else { -1.0 };
        n[inner].rotation = rot(0.0, 0.0, s * (rest + a * ph.sin()));
        n[outer].rotation = rot(0.0, 0.0, s * a * 0.7 * (ph - 0.8).sin());
    }
}
