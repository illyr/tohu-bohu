// The recap over the world (accueil.js showRecap and its CSS): the team that won and how, the podium of the players' own points, every player's line by team
// (the team's points and where they came from), the trophies (the best of each kind), the teams' curve minute by minute; « Retour à la room », « Revanche ».
// The wheel scrolls it. From the rules as the game ended (regles/: they stay till the next).
// shortcut: the curve's lines plain (no dashes: each is named at its end) and no hover bubble
use bevy::{text::LetterSpacing, input::mouse::{AccumulatedMouseScroll, MouseScrollUnit}, prelude::*, ui::UiTransform};
use super::{equipe, Choix, Phase, Survol};
use crate::{hud::{hex, mix, Cartes, Look, GOLD}, regles::{Regles, EQUIPES, ORIGINES, ZONES}};

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum R { Retour, Revanche }
#[derive(Component)]
pub(super) struct Defile;

const DIM: &str = "#cfc4e0";
const VERRE: &str = "#1c1626a8";
const COLS: [(&str, f32); 8] = [("#", 40.0), ("Joueur", 0.0), ("Points", 80.0), ("Kills", 70.0), ("Morts", 70.0), ("Membres", 90.0), ("Exploits", 90.0), ("Série", 70.0)]; // 0: the rest

pub(super) fn poser(mut commands: Commands, look: Res<Look>, c: Res<Cartes>, r: Res<Regles>, choix: Res<Choix>) {
    let (look, c, r) = (&*look, &*c, &*r);
    let moi = choix.moi;
    let rows: Vec<usize> = (0..8).filter(|&k| r.joue[k]).collect();
    let sum = |z: &str| r.team(z);
    let mine = moi.map(|m| ZONES[m]);
    let mut ordre = rows.clone();
    ordre.sort_by(|&p, &q| sum(ZONES[q]).cmp(&sum(ZONES[p])).then((Some(ZONES[q]) == mine).cmp(&(Some(ZONES[p]) == mine))).then(ZONES[p].cmp(ZONES[q])).then(r.points[q].cmp(&r.points[p])).then(r.stats[q].kills.cmp(&r.stats[p].kills)));
    let rank = |k: usize| 1 + rows.iter().filter(|&&o| r.points[o] > r.points[k]).count();
    let champ = r.gagne.unwrap_or_else(|| ordre.first().map_or("froid", |&k| ZONES[k]));
    let win = r.final_.or(ordre.first().copied()).unwrap_or(0);
    let who = |k: usize| if moi == Some(k) { "Toi".to_string() } else { format!("{} (bot)", c.especes[k].nick) };
    let texte = |s: &str, f: TextFont, col: Color| (Text::new(s), f, TextColor(col));

    let root = commands.spawn((Defile, DespawnOnExit(Phase::Recap), ScrollPosition(Vec2::new(0.0, crate::reglages::lire("TOHU_DEFILE").unwrap_or(0.0))), // TOHU_DEFILE=px: scrolled (captures)
        GlobalZIndex(70), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
        overflow: Overflow::scroll_y(), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(28.0), Val::Px(40.0)), ..default() },
        BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::auto(hex("#7a5aa0e8")), ColorStop::auto(hex("#3a2f58ee")), ColorStop::auto(hex("#1d1730f6"))])))).id();
    let main = commands.spawn((Node { width: Val::Percent(100.0), max_width: Val::Px(980.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(22.0), flex_shrink: 0.0, ..default() }, ChildOf(root))).id();
    // the title
    let (nom, _) = equipe(c, champ);
    let titre = if mine == Some(champ) { "Ton équipe gagne !".to_string() } else { format!("L'équipe {nom} gagne !") };
    let fin = if moi == Some(win) { "dont le coup final par toi".to_string() } else { format!("coup final : {}", c.especes[win].nick) };
    commands.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(16.0), ..default() }, ChildOf(main))).with_children(|h| {
        h.spawn((texte(&titre, look.shantell(60.0), hex(GOLD)), TextShadow { offset: Vec2::new(0.0, 2.0), color: hex("#00000099") }));
        h.spawn(texte(&format!("{} points pour l'équipe, {fin} · {} min de partie", sum(champ), (r.t / 60.0).round().max(1.0)), look.fredoka(18.0, 600), hex(DIM)));
    });
    // the podium: 2nd, 1st, 3rd
    let mut podium = rows.clone();
    podium.sort_by(|&p, &q| r.points[q].cmp(&r.points[p]).then(r.stats[q].kills.cmp(&r.stats[p].kills)));
    let pod = commands.spawn((Node { width: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::End, column_gap: Val::Px(14.0), ..default() }, ChildOf(main))).id();
    for &k in [podium.get(1), podium.first(), podium.get(2)].into_iter().flatten() {
        let (rk, hue) = (rank(k), c.hue(k));
        let w = if rk == 1 { 230.0 } else { 190.0 };
        let m = commands.spawn((Node { width: Val::Px(230.0), flex_shrink: 1.0, flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }, ChildOf(pod))).id();
        commands.spawn((ImageNode::new(look.pied(c, k)), Node { width: Val::Px(w), height: Val::Px(w * 560.0 / 440.0), ..default() }, ChildOf(m)));
        commands.spawn((Node { width: Val::Percent(100.0), min_height: Val::Px([150.0, 110.0, 80.0][(rk - 1).min(2)]), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(2.0),
            padding: UiRect::new(Val::Px(8.0), Val::Px(8.0), Val::Px(12.0), Val::Px(14.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::new(Val::Px(16.0), Val::Px(16.0), Val::Px(6.0), Val::Px(6.0)), ..default() },
            BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::auto(mix(hue, hex("#1c1626"), 0.55)), ColorStop::auto(hex("#1c1626d0"))])), BorderColor::all(hue.with_alpha(0.6)), ChildOf(m))).with_children(|s| {
            s.spawn((texte(&rk.to_string(), look.lilita(44.0), if rk == 1 { hex(GOLD) } else { Color::WHITE }), TextShadow { offset: Vec2::new(0.0, 3.0), color: hex("#00000077") }));
            s.spawn(texte(&who(k), look.shantell(26.0), Color::WHITE));
            s.spawn(texte(&format!("{} points", r.points[k]), look.fredoka(14.0, 500), hex(DIM)));
        });
    }
    // the table: a team's line (its rank, points, where they came from), then its players'
    let table = commands.spawn((Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Column, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(18.0)), overflow: Overflow::clip(), ..default() },
        BackgroundColor(hex(VERRE)), BorderColor::all(hex("#ffffff2e")), ChildOf(main))).id();
    let ligne = |commands: &mut Commands, fond: Color, haut: Color| commands.spawn((Node { padding: UiRect::axes(Val::ZERO, Val::Px(9.0)), border: UiRect::top(Val::Px(1.0)), align_items: AlignItems::Center, ..default() }, BackgroundColor(fond), BorderColor::all(haut), ChildOf(table))).id();
    let cell = |commands: &mut Commands, row: Entity, i: usize, t: (Text, TextFont, TextColor)| {
        let (_, w) = COLS[i];
        let mut n = Node { padding: UiRect::axes(Val::Px(12.0), Val::ZERO), justify_content: if i < 2 { JustifyContent::Start } else { JustifyContent::End }, column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() };
        if w > 0.0 { n.width = Val::Px(w + 24.0); n.flex_shrink = 0.0; } else { n.flex_grow = 1.0; }
        commands.spawn((n, ChildOf(row))).with_child((LetterSpacing::Px(if t.0.0.chars().any(char::is_lowercase) { 0.0 } else { 1.2 }), t, TextLayout::no_wrap())).id() // capitals spaced (the JS's th): Fredoka's A-V kerning eats « LA VERDOUILLE »'s space
    };
    let h = ligne(&mut commands, Color::NONE, Color::NONE);
    for (i, (t, _)) in COLS.iter().enumerate() { cell(&mut commands, h, i, texte(&t.to_uppercase(), look.fredoka(12.0, 600), hex(DIM))); }
    let mut zones: Vec<&str> = ordre.iter().map(|&k| ZONES[k]).collect();
    zones.dedup();
    for z in zones {
        let (nom, hue) = equipe(c, z);
        let trank = 1 + EQUIPES.iter().filter(|&&o| o != z && rows.iter().any(|&k| ZONES[k] == o) && sum(o) > sum(z)).count();
        let eq = ligne(&mut commands, Color::NONE, hue.with_alpha(0.6));
        let ink = mix(hue, Color::WHITE, 0.6);
        cell(&mut commands, eq, 0, texte(&trank.to_string(), look.fredoka(13.0, 600), ink));
        cell(&mut commands, eq, 1, texte(&format!("ÉQUIPE {}", nom.to_uppercase()), look.fredoka(13.0, 600), ink));
        cell(&mut commands, eq, 2, texte(&sum(z).to_string(), look.lilita(24.0), hue));
        let pills = commands.spawn((Node { flex_grow: 1.0, flex_wrap: FlexWrap::Wrap, padding: UiRect::axes(Val::Px(12.0), Val::ZERO), row_gap: Val::Px(4.0), column_gap: Val::Px(6.0), ..default() }, ChildOf(eq))).id();
        let mut orig: Vec<(usize, i32)> = (0..6).map(|o| (o, rows.iter().filter(|&&k| ZONES[k] == z).map(|&k| r.par[k][o]).sum())).filter(|x| x.1 > 0).collect();
        orig.sort_by_key(|x| -x.1);
        for (o, n) in orig {
            commands.spawn((Node { padding: UiRect::axes(Val::Px(9.0), Val::Px(1.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(hex("#ffffff14")), BorderColor::all(hue.with_alpha(0.45)), ChildOf(pills)))
                .with_child((Text::new(format!("{} ", ORIGINES[o])), look.fredoka(13.0, 500), TextColor(hex(DIM)), children![(TextSpan::new(n.to_string()), look.fredoka(13.0, 600), TextColor::WHITE)]));
        }
        for &k in ordre.iter().filter(|&&k| ZONES[k] == z) {
            let row = ligne(&mut commands, if moi == Some(k) { hex("#ffd84a1f") } else { Color::NONE }, hex("#ffffff14"));
            let s = r.stats[k];
            cell(&mut commands, row, 0, texte(&rank(k).to_string(), look.fredoka(15.0, 500), Color::WHITE));
            commands.spawn((Node { padding: UiRect::axes(Val::Px(12.0), Val::ZERO), flex_grow: 1.0, column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() }, ChildOf(row))).with_children(|q| {
                q.spawn((Node { width: Val::Px(14.0), height: Val::Px(14.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(c.hue(k)), BoxShadow::new(hex("#00000055"), Val::ZERO, Val::ZERO, Val::Px(2.0), Val::ZERO)));
                q.spawn(texte(&who(k), look.fredoka(15.0, 500), Color::WHITE));
                if !r.titres[k].is_empty() { q.spawn(texte(r.titres[k], look.fredoka(13.0, 600), mix(c.hue(k), Color::WHITE, 0.45))); } // its last title (accueil.js .titre-vif)
            });
            cell(&mut commands, row, 2, texte(&r.points[k].to_string(), look.lilita(22.0), Color::WHITE));
            for (i, v) in [s.kills, s.deaths, s.limbs, s.feats, s.best as i32].into_iter().enumerate() { cell(&mut commands, row, 3 + i, texte(&v.to_string(), look.fredoka(15.0, 500), Color::WHITE)); }
        }
    }
    commands.spawn((texte("Monuments : prise et tenue · Essences : les points d'un kill, gagnés par qui ramasse l'essence · Poussées : dans la lave, l'eau ou le vide, gagnés tout de suite", look.fredoka(14.0, 500), hex(DIM)), TextLayout::justify(Justify::Center), ChildOf(main)));
    trophees(&mut commands, main, look, c, r, &rows, &who);
    courbe(&mut commands, main, look, c, r);
    // the buttons
    let bs = commands.spawn((Node { column_gap: Val::Px(12.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }, ChildOf(main))).id();
    for (b, mot, or) in [(R::Retour, "Retour à la room", false), (R::Revanche, "REVANCHE", true)] {
        let (fond, sur) = if or { (hex(GOLD), hex("#ffe066")) } else { (hex("#ffffff14"), hex("#ffffff24")) };
        commands.spawn((b, Interaction::None, bevy::ui::FocusPolicy::Block, Survol { fond, sur, monte: false }, Node { padding: UiRect::axes(Val::Px(26.0), Val::Px(14.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() },
            BackgroundColor(fond), BorderColor::all(if or { hex("#ffe7a0") } else { hex("#ffffff3a") }), BoxShadow::new(if or { hex("#ffd84a24") } else { Color::NONE }, Val::ZERO, Val::ZERO, Val::Px(6.0), Val::ZERO), ChildOf(bs)))
            .with_child((Text::new(mot), look.fredoka(17.0, 600), TextColor(if or { hex("#2a1a30") } else { Color::WHITE }), LetterSpacing::Px(if or { 3.0 } else { 0.0 })));
    }
}

// accueil.js TROPHEES: the best of each kind (its points break a tie), when it did any
fn trophees(commands: &mut Commands, main: Entity, look: &Look, c: &Cartes, r: &Regles, rows: &[usize], who: &dyn Fn(usize) -> String) {
    let kinds: [(&str, &str, fn(&Regles, usize) -> i32); 7] = [
        ("Grand chasseur", "kills", |r, k| r.stats[k].kills), ("Collectionneur de pattes", "membres arrachés", |r, k| r.stats[k].limbs), ("Artiste", "exploits", |r, k| r.stats[k].feats),
        ("Inarrêtable", "kills d'affilée", |r, k| r.stats[k].best as i32), ("Bâtisseur", "points de monuments", |r, k| r.par[k][0]), ("Ramasse-âmes", "points d'essences", |r, k| r.par[k][3]),
        ("Abonné au cimetière", "morts", |r, k| r.stats[k].deaths)];
    let best: Vec<_> = kinds.iter().filter_map(|(t, u, v)| rows.iter().copied().max_by_key(|&k| (v(r, k), r.points[k])).filter(|&k| v(r, k) > 0).map(|k| (*t, *u, k, v(r, k)))).collect();
    if best.is_empty() { return; }
    let s = commands.spawn((Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }, ChildOf(main))).id();
    commands.spawn((Text::new("Trophées"), look.shantell(22.0), TextColor::WHITE, Node { margin: UiRect::bottom(Val::Px(10.0)), ..default() }, ChildOf(s)));
    let w = commands.spawn((Node { flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, column_gap: Val::Px(10.0), row_gap: Val::Px(10.0), ..default() }, ChildOf(s))).id();
    for (t, u, k, v) in best {
        commands.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), padding: UiRect::new(Val::Px(8.0), Val::Px(14.0), Val::Px(8.0), Val::Px(8.0)), border: UiRect::new(Val::Px(3.0), Val::Px(1.0), Val::Px(1.0), Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(16.0)), ..default() }, BackgroundColor(hex(VERRE)), BorderColor { left: c.hue(k), ..BorderColor::all(hex("#ffffff2e")) }, ChildOf(w))).with_children(|t2| {
            t2.spawn((ImageNode::new(look.pied(c, k)), Node { width: Val::Px(36.0), height: Val::Px(46.0), ..default() }));
            t2.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|col| {
                col.spawn((Text::new(t), look.shantell(15.0), TextColor(hex(GOLD))));
                col.spawn((Text::new(who(k)), look.fredoka(15.0, 500), TextColor::WHITE));
                col.spawn((Text::new(format!("{v} {u}")), look.fredoka(13.0, 500), TextColor(hex(DIM))));
            });
        });
    }
}

// accueil.js courbe: the teams' points every 10 s, a line each in its colour, its name and points at its end
fn courbe(commands: &mut Commands, main: Entity, look: &Look, c: &Cartes, r: &Regles) {
    let cs = &r.courbe;
    if cs.len() < 2 { return; }
    let (w, h, l, b, t, rm) = (900.0, 230.0, 34.0, 26.0, 12.0, 150.0);
    let tm = cs.last().map_or(1.0, |x| x.0).max(1.0);
    let equipes: Vec<usize> = (0..4).filter(|&i| (0..8).any(|k| r.joue[k] && ZONES[k] == EQUIPES[i])).collect();
    let top = cs.iter().flat_map(|(_, p)| equipes.iter().map(|&i| p[i])).max().unwrap_or(0).max(10) as f32;
    let x = |m: f32| l + m / tm * (w - l - rm);
    let y = |v: f32| h - b - v / top * (h - b - t);
    let boite = commands.spawn((Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(14.0), Val::Px(8.0)),
        border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() }, BackgroundColor(hex(VERRE)), BorderColor::all(hex("#ffffff2e")), ChildOf(main))).id();
    commands.spawn((Text::new("La partie, minute par minute"), look.shantell(22.0), TextColor::WHITE, Node { margin: UiRect::bottom(Val::Px(10.0)), ..default() }, ChildOf(boite)));
    let plot = commands.spawn((Node { width: Val::Px(w), height: Val::Px(h), ..default() }, ChildOf(boite))).id();
    let at = |commands: &mut Commands, left: f32, top: f32, bundle: (Text, TextFont, TextColor)| { commands.spawn((bundle, Node { position_type: PositionType::Absolute, left: Val::Px(left), top: Val::Px(top), ..default() }, ChildOf(plot))); };
    let trait_ = |commands: &mut Commands, (x0, y0): (f32, f32), (x1, y1): (f32, f32), ep: f32, col: Color| {
        let len = (x1 - x0).hypot(y1 - y0);
        commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px((x0 + x1) / 2.0 - len / 2.0), top: Val::Px((y0 + y1) / 2.0 - ep / 2.0), width: Val::Px(len + ep * 0.5), height: Val::Px(ep), border_radius: BorderRadius::all(Val::Px(ep / 2.0)), ..default() },
            BackgroundColor(col), UiTransform { rotation: Rot2::radians((y1 - y0).atan2(x1 - x0)), ..default() }, ChildOf(plot)));
    };
    for f in [0.0, 0.5, 1.0] {
        let v = (top * f).round();
        trait_(commands, (l, y(v)), (w - rm, y(v)), 1.0, hex("#ffffff1c"));
        at(commands, 0.0, y(v) - 8.0, (Text::new(format!("{v}")), look.fredoka(12.0, 500), TextColor(hex(DIM))));
    }
    let pas = if tm > 30.0 { 10.0 } else if tm > 10.0 { 5.0 } else if tm > 4.0 { 2.0 } else { 1.0 };
    let mut m = 0.0;
    while m <= tm { at(commands, x(m) - 16.0, h - 18.0, (Text::new(format!("{m} min")), look.fredoka(12.0, 500), TextColor(hex(DIM)))); m += pas; }
    let last = cs.last().map_or([0; 4], |x| x.1);
    let mut fins: Vec<usize> = equipes.clone();
    fins.sort_by_key(|&i| -last[i]);
    let mut haut = f32::NEG_INFINITY;
    for i in fins {
        let (nom, hue) = equipe(c, EQUIPES[i]);
        for p in cs.windows(2) { trait_(commands, (x(p[0].0), y(p[0].1[i] as f32)), (x(p[1].0), y(p[1].1[i] as f32)), 2.5, hue); }
        let ly = (y(last[i] as f32) - 4.0).max(haut + 16.0);
        haut = ly;
        let court = ["de la ", "du ", "de l'", "des ", "de "].iter().find_map(|p| nom.strip_prefix(p)).unwrap_or(&nom).to_string();
        at(commands, w - rm + 8.0, ly - 6.0, (Text::new(format!("{court} · {}", last[i])), look.fredoka(13.0, 600), TextColor(mix(hue, Color::WHITE, 0.5))));
    }
}

// « Revanche »: the host plays again at once (its go starts every machine, salle::partir); a guest waits for it in the room
pub(super) fn tenir(clics: Query<(&Interaction, &R), Changed<Interaction>>, mut next: ResMut<NextState<Phase>>, mut choix: ResMut<super::Choix>, net: Res<crate::reseau::Reseau>) {
    for (i, b) in &clics {
        if *i != Interaction::Pressed { continue; }
        crate::sons::joue("clic", None);
        if *b == R::Revanche && !net.invite {
            choix.en_cours = false;
            let toi = choix.toi;
            choix.regle(toi, super::Regle::Go);
            if choix.en_cours { continue; }
        }
        next.set(Phase::Salle);
    }
}

// the wheel scrolls the recap
pub(super) fn defiler(roue: Res<AccumulatedMouseScroll>, mut q: Query<&mut ScrollPosition, With<Defile>>) {
    if roue.delta.y == 0.0 { return; }
    let k = if roue.unit == MouseScrollUnit::Line { 40.0 } else { 1.0 };
    for mut s in &mut q { s.0.y = (s.0.y - roue.delta.y * k).max(0.0); }
}
