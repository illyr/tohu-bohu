// The tohubien spoken (sons.js charabia, cine.js parler; user 06/12: « utiliser les cris des perso … altérer leur voix pour simuler des phrases »): d seconds of
// syllables cut where a CC0 cartoon voice is loud (charabia-v), now and then one from the species' cry, each at the species' pitch under a sentence's tune,
// words parted by short silences; fort: angry, higher and jerkier. Built here as one buffer (the Web Audio's one source per syllable, mixed ahead).
use kira::{sound::static_sound::StaticSoundData, Frame};
use std::sync::Arc;

// cine.js VOIX: each species' cartoon voice (charabia-N) and its pitch, in ESPECES' order
pub const VOIX: [(usize, f32); 8] = [(0, 0.75), (4, 1.15), (5, 1.0), (2, 0.9), (3, 0.8), (4, 0.75), (18, 1.0), (6, 1.15)];
pub fn utile(f: &str) -> bool { f.strip_prefix("charabia-").is_none_or(|n| VOIX.iter().any(|v| n == v.0.to_string())) }

// where a buffer is loud (its syllables, not its breaths): the 20 ms windows over 0.3 × the loudest, in seconds
pub fn forts(b: &StaticSoundData) -> Vec<f32> {
    let n = (b.sample_rate as f32 * 0.02) as usize;
    let rms: Vec<f32> = b.frames.chunks_exact(n).map(|c| (c.iter().map(|f| f.left * f.left).sum::<f32>() / n as f32).sqrt()).collect();
    let m = rms.iter().copied().fold(0.0, f32::max);
    let o: Vec<f32> = rms.iter().enumerate().filter(|&(i, &r)| r > m * 0.3 && (i + 4) * n < b.frames.len()).map(|(i, _)| (i * n) as f32 / b.sample_rate as f32).collect();
    if o.is_empty() { vec![0.0] } else { o }
}

// the babble: voix the cartoon voice, cris the species' cries, h its pitch, d seconds, r a random in [0, 1)
pub fn babil(voix: &StaticSoundData, cris: &[&StaticSoundData], h: f32, d: f32, fort: bool, r: &mut dyn FnMut() -> f32) -> StaticSoundData {
    let sr = voix.sample_rate as f32;
    let mut out = vec![Frame::ZERO; (sr * (d + 0.05)) as usize];
    let (mut t, mut mot) = (0.0f32, 2 + (r() * 4.0) as i32);
    while t < d - 0.06 {
        let src = if !cris.is_empty() && r() < if fort { 0.35 } else { 0.15 } { cris[((r() * cris.len() as f32) as usize).min(cris.len() - 1)] } else { voix };
        let u = t / d;
        let ton = if fort { 1.08 + r() * 0.2 } else { 1.0 + 0.1 * (std::f32::consts::PI * (u * 1.3).min(1.0)).sin() - if u > 0.8 { 0.08 } else { 0.0 } }; // up through the sentence, down at its end
        let g = (d - t).min(if fort { 0.06 } else { 0.075 } + r() * 0.07);
        let rate = h * ton * (0.92 + r() * 0.16) * src.sample_rate as f32 / sr;
        let o = forts(src);
        let debut = o[((r() * o.len() as f32) as usize).min(o.len() - 1)] * src.sample_rate as f32;
        let i0 = (t * sr) as usize;
        for j in 0..(g * sr) as usize {
            let s = j as f32 / sr;
            let env = 0.85 * if s < 0.012 { s / 0.012 } else if s < g * 0.6 { 1.0 } else { (g - s) / (g * 0.4) }; // up in 12 ms, held, down to nothing
            let p = debut + j as f32 * rate;
            let (k, f) = (p as usize, p.fract());
            let (Some(a), Some(b)) = (src.frames.get(k), src.frames.get(k + 1)) else { break };
            if let Some(w) = out.get_mut(i0 + j) { *w += (*a + (*b - *a) * f) * env; }
        }
        mot -= 1;
        t += g + if mot > 0 { 0.008 } else { mot = 2 + (r() * 4.0) as i32; 0.07 + r() * 0.07 };
    }
    StaticSoundData { sample_rate: voix.sample_rate, frames: Arc::from(out), settings: Default::default(), slice: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    // a 440 Hz voice loud in its second half: the syllables start there; the babble lasts d and is not silent
    #[test]
    fn babil_des_syllabes() {
        let sr = 44100;
        let frames: Vec<Frame> = (0..sr).map(|i| Frame::from_mono(if i > sr / 2 { (i as f32 * 440.0 * std::f32::consts::TAU / sr as f32).sin() * 0.8 } else { 0.001 })).collect();
        let v = StaticSoundData { sample_rate: sr as u32, frames: Arc::from(frames), settings: Default::default(), slice: None };
        assert!(forts(&v).iter().all(|&s| s >= 0.48));
        let mut x = 0.37f32;
        let b = babil(&v, &[], 1.0, 0.8, false, &mut || { x = (x * 9.73 + 0.13).fract(); x });
        assert_eq!(b.frames.len(), (sr as f32 * 0.85) as usize);
        let e: f32 = b.frames.iter().map(|f| f.left.abs()).sum::<f32>() / b.frames.len() as f32;
        assert!(e > 0.2 && b.frames.iter().all(|f| f.left.abs() <= 0.86), "{e}");
        assert!(utile("charabia-18") && !utile("charabia-1") && utile("cri_morse-0"));
    }
}
