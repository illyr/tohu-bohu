// The balance bench (the JS's debug bench 6 Équilibre, vignette.js duels; user 03/12: « on met des bots de même niveau combattre l'un contre l'autre pour s'assurer que
// statistiquement ils ont chacun autant de chance de gagner »). TOHU_EQUILIBRE=n: the 24 pairs of rivals (teammates never fight) n times, 7 rounds of 4 by the circle
// method, the sides swapped from one time to the next; 4 duels at once, each in its flat disc off the map, laid out as the JS's ARENES (29–45 m apart: a duellist's foe and shots are its duel's
// only, a bot out of a duel stands still, and a loser's essence left floating draws the next rounds' duellists, to its arena's rim if it lies in the next one, as in the JS). Off the map: neutral ground
// (regles/ turf 0), no ring, heart, boon nor orb in reach (a loser is reborn in the world: what it took there is taken back); each bot's whole kit, its weapon, E spell and R power. A duel ends on a death, a draw after 60 s.
// Headless (main.rs): no window nor GPU, an update is 1/60 s of the game, as fast as the CPU goes. At the end each species' win rate with its 95 % interval (Wilson),
// « trop fort » or « trop faible » only when the interval says so, the last run at this level beside it (~/.config/tohu-bohu/duels-<niveau>.json), then it quits.
// shortcut: the table in the terminal, no panel nor arena to watch as the JS's bench; a window to watch them the day the balance needs eyes
use bevy::prelude::*;
use crate::bots::{Bot, Hasard, Niveau, NIVEAUX};
use crate::marche::sol::Sol;
use crate::regles::{ESPECES, ZONES};
use crate::tirs::coups::Vie;

const MAX: f32 = 60.0;
const PAUSE: f32 = 1.5;
const X0: f32 = 2000.0; // the arenas' middle, off the map (±165)
const ARENES: [(f32, f32, f32); 4] = [(-17.0, -14.0, 0.4), (16.0, -15.0, 2.1), (-15.0, 15.0, 4.3), (17.0, 16.0, 5.6)]; // vignette.js ARENES: each one's offset and turn (where its duellists stand)

pub fn actif() -> bool { std::env::var("TOHU_EQUILIBRE").is_ok() }

fn rivaux(i: usize, j: usize) -> bool { ZONES[i] != ZONES[j] }

struct Duel { i: usize, j: usize, a: Entity, b: Entity, t: f32, fin: bool }

#[derive(Resource)]
struct Tournoi { file: Vec<(Vec<(usize, usize)>, usize)>, k: usize, now: Vec<Duel>, pause: f32, w: [[u32; 8]; 8], nul: [[u32; 8]; 8], dur: f32, nb: u32, n: usize, t0: std::time::Instant }

pub struct EquilibrePlugin;
impl Plugin for EquilibrePlugin {
    fn build(&self, app: &mut App) {
        if !actif() { return; }
        let n = crate::reglages::lire::<usize>("TOHU_EQUILIBRE").unwrap_or(10).max(1);
        app.insert_resource(Tournoi { file: file(n), k: 0, now: vec![], pause: 0.5, w: [[0; 8]; 8], nul: [[0; 8]; 8], dur: 0.0, nb: 0, n, t0: std::time::Instant::now() })
            .add_systems(Startup, arenes.after(crate::marche::partir))
            .add_systems(Update, mener.after(crate::bots::avancer));
    }
}

// 7 rounds where each species fights once (the circle method: 7 fixed, the others turning), its teammate's pair left out; n times
fn file(n: usize) -> Vec<(Vec<(usize, usize)>, usize)> {
    (0..n).flat_map(|rep| (0..7).map(move |r| ((std::iter::once((7, r)).chain((1..4).map(|k| ((r + k) % 7, (r + 7 - k) % 7)))).filter(|&(i, j)| rivaux(i, j)).collect(), rep))).collect()
}

fn arenes(mut sol: ResMut<Sol>) { sol.arenes = ARENES.iter().map(|&(x, z, _)| (X0 + x, z, 10.0)).collect(); } // vignette.js enArene: within its rim (10.5 ± 0.9) less 0.5
// shortcut: a round rim, not the JS's wavering one (±0.9 m), wavering the day an arena's edge matters

#[allow(clippy::too_many_arguments)]
fn mener(mut commands: Commands, time: Res<Time>, sol: Res<Sol>, nv: Res<Niveau>, gabs: Res<crate::tirs::Gabs>, armes: Res<crate::tirs::Armes>, mut rnd: ResMut<Hasard>, mut tn: ResMut<Tournoi>,
         mut bots: Query<(Entity, &mut Bot, &mut Vie, Option<&mut crate::pouvoirs::Pouvoir>, Option<&mut crate::bonus::Don>)>, vols: Query<Entity, With<crate::tirs::Vole>>, faux: Query<Entity, With<crate::pouvoirs::Leurre>>, mut exit: MessageWriter<AppExit>) {
    if bots.iter().count() < 8 { return; } // their lives not given yet
    let dt = time.delta_secs();
    if tn.pause > 0.0 {
        tn.pause -= dt;
        if tn.pause > 0.0 { return; }
        // a round: the last one's throws and fakes gone, each duellist whole 6.5 m from its arena's middle facing it, the others whole at home
        for e in vols.iter().chain(faux.iter()) { commands.entity(e).despawn(); }
        let (paires, rep) = tn.file[tn.k].clone();
        let mut place: [Option<(Vec2, f32)>; 8] = [None; 8];
        for (q, &(i, j)) in paires.iter().enumerate() {
            let a = ARENES[(q + rep) % 4];
            let (c, t, s) = (Vec2::new(X0 + a.0, a.1), a.2 + rep as f32 * 0.9, if rep % 2 == 1 { 1.0 } else { -1.0 });
            for (sp, s) in [(i, s), (j, -s)] { let p = c + Vec2::new(t.sin(), t.cos()) * 6.5 * s; place[sp] = Some((p, (c.x - p.x).atan2(c.y - p.y))); }
        }
        for (_, mut b, mut v, p, d) in &mut bots {
            let sp = b.sp;
            b.renaitre(&sol, place[sp].map(|(p, _)| (p.x, p.y)));
            (b.duel, b.look) = (None, 0.0); // vignette.js duelPose: look 0, the foe looked at once
            if let Some((_, h)) = place[sp] { b.h = h; b.reload = 1.0; }
            let (n, pt) = (v.n + 1, v.pantin);
            *v = Vie::new(&gabs.0[sp], armes.especes[sp].build.life);
            (v.n, v.pantin) = (n, pt);
            if let Some(mut p) = p { p.calmer(2.0 + rnd.f() * 4.0); }
            if let Some(mut d) = d { *d = crate::bonus::Don::default(); } // a boon a loser took in the world, reborn there, gone
        }
        let qui = |sp: usize| bots.iter().find(|q| q.1.sp == sp).map(|q| q.0).unwrap();
        tn.now = paires.iter().map(|&(i, j)| Duel { i, j, a: qui(i), b: qui(j), t: 0.0, fin: false }).collect();
        for d in &tn.now { for (x, y) in [(d.a, d.b), (d.b, d.a)] { if let Ok(mut q) = bots.get_mut(x) { q.1.duel = Some(y); } } }
        return;
    }
    let mort = |e: Entity| bots.get(e).is_ok_and(|q| q.2.dead.is_some());
    let mut fini = vec![];
    for (k, d) in tn.now.iter_mut().enumerate().filter(|(_, d)| !d.fin) {
        d.t += dt;
        let (ma, mb) = (mort(d.a), mort(d.b));
        if ma || mb || d.t >= MAX { d.fin = true; fini.push((k, ma, mb)); }
    }
    for (k, ma, mb) in fini {
        for e in [tn.now[k].a, tn.now[k].b] { if let Ok(mut q) = bots.get_mut(e) { q.1.duel = None; } } // vignette.js: the winner stands, the loser plays its death
        let (i, j, t) = (tn.now[k].i, tn.now[k].j, tn.now[k].t);
        if ma == mb { tn.nul[i][j] += 1; tn.nul[j][i] += 1; } else if ma { tn.w[j][i] += 1; } else { tn.w[i][j] += 1; }
        tn.dur += t;
        tn.nb += 1;
    }
    if tn.now.iter().any(|d| !d.fin) { return; }
    tn.k += 1;
    if tn.k % 7 == 0 { println!("équilibre : {} manches sur {} · {:.0} s", tn.k, tn.file.len(), tn.t0.elapsed().as_secs_f32()); }
    if tn.k < tn.file.len() { tn.pause = PAUSE; return; }
    let niveau = NIVEAUX.iter().find(|(_, v)| *v == *nv).map_or("normal", |(k, _)| k);
    print!("{}", tableau(&tn, niveau));
    exit.write(AppExit::Success);
}

// a species' wins and losses against its rivals, its draws
fn bilan(w: &[[u32; 8]; 8], nul: &[[u32; 8]; 8], i: usize) -> (u32, u32, u32) {
    let s = |f: &dyn Fn(usize) -> u32| (0..8).filter(|&j| rivaux(i, j)).map(f).sum::<u32>();
    (s(&|j| w[i][j]), s(&|j| w[j][i]), s(&|j| nul[i][j]))
}

// the 95 % interval of w wins out of n (Wilson)
fn wilson(w: u32, n: u32) -> (f32, f32) {
    if n == 0 { return (0.0, 1.0); }
    let (z, n) = (1.96f32, n as f32);
    let p = w as f32 / n;
    let d = 1.0 + z * z / n;
    let c = (p + z * z / (2.0 * n)) / d;
    let h = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / d;
    (c - h, c + h)
}

// the run's table, the last one at this level beside it; this one kept for the next
fn tableau(tn: &Tournoi, niveau: &str) -> String {
    let path = crate::sons::volumes::fichier(&format!("duels-{niveau}.json"));
    let avant: Option<[[u32; 8]; 8]> = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()).and_then(|v| serde_json::from_value(v["w"].clone()).ok());
    let pct = |w: u32, l: u32| if w + l > 0 { format!("{:.0}", 100.0 * w as f32 / (w + l) as f32) } else { "–".into() };
    let mut rows: Vec<usize> = (0..8).collect();
    let rate = |i: usize| { let (w, l, _) = bilan(&tn.w, &tn.nul, i); w as f32 / (w + l).max(1) as f32 };
    rows.sort_by(|&p, &q| rate(q).total_cmp(&rate(p)));
    let mut s = format!("\néquilibre, niveau {niveau} : {} duels sur {}, {:.0} s par duel, en {:.0} s\n{:<11} {:>9} {:>4} {:>9} {:>6}\n", tn.nb, tn.n * 24, tn.dur / tn.nb.max(1) as f32, tn.t0.elapsed().as_secs_f32(), "espèce", "V–D–N", "%", "95 %", "avant");
    for i in rows {
        let (w, l, nul) = bilan(&tn.w, &tn.nul, i);
        let (lo, hi) = wilson(w, w + l);
        let verdict = if lo > 0.5 { "trop fort" } else if hi < 0.5 { "trop faible" } else if w + l >= 20 { "juste" } else { "à confirmer" };
        let av = avant.as_ref().map_or(String::new(), |a| { let (w, l, _) = bilan(a, &[[0; 8]; 8], i); pct(w, l) });
        s += &format!("{:<11} {:>9} {:>4} {:>9} {:>6}  {verdict}\n", ESPECES[i], format!("{w}–{l}–{nul}"), pct(w, l), format!("{:.0}–{:.0}", lo * 100.0, hi * 100.0), av);
    }
    s += "qui bat qui (ligne contre colonne) :\n";
    for i in 0..8 { s += &format!("{:<11}{}\n", ESPECES[i], (0..8).map(|j| if i == j { "      ".into() } else if !rivaux(i, j) { "     =".into() } else { format!("{:>6}", format!("{}–{}", tn.w[i][j], tn.w[j][i])) }).collect::<String>()); }
    s += "« trop fort » ou « trop faible » : l'intervalle à 95 % ne contient pas 50 % (les nuls, 60 s sans mort, n'y comptent pas)\n";
    if let Some(p) = path {
        let _ = std::fs::create_dir_all(p.parent().unwrap());
        let _ = std::fs::write(&p, serde_json::json!({ "niveau": niveau, "n": tn.n, "w": tn.w, "nul": tn.nul, "dur": tn.dur, "nb": tn.nb }).to_string());
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tournoi() {
        // each round: every species at most once, no teammates; a time round: the 24 rival pairs, each once
        let f = file(1);
        assert_eq!(f.len(), 7);
        for (p, _) in &f { let mut seen = [false; 8]; for &(i, j) in p { assert!(rivaux(i, j) && !seen[i] && !seen[j]); (seen[i], seen[j]) = (true, true); } }
        let mut all: Vec<(usize, usize)> = f.iter().flat_map(|(p, _)| p.iter().map(|&(i, j)| (i.min(j), i.max(j)))).collect();
        all.sort();
        all.dedup();
        assert_eq!((all.len(), f.iter().map(|p| p.0.len()).sum::<usize>()), (24, 24));
        let (lo, hi) = wilson(50, 100);
        assert!((lo - 0.404).abs() < 0.01 && (hi - 0.596).abs() < 0.01);
    }
}
