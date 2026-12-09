// The rules book (jeu/regles.js), drawn here: the numbers from the game's own constants, the texts as the JS told them. In a text, **…** is bold (ink),
// {…} a gold points pill. The badges are regles.js's hand-drawn icons, rasterised once (assets/pages/ico-*.png).
use bevy::{prelude::*, text::LetterSpacing};
use crate::hud::{hex, Look, GOLD};
use crate::regles::{titres, BAREME, CAP, DEALT, GOAL, HOLD, PTS0, TAKEN};

const INK: &str = "#f6f2ff";
const DIM: &str = "#d6cde6";

/// raccourcis.js KEYS: the keys and what they do (the help H and the rules' last card)
pub const KEYS: [(&str, &str); 16] = [
    ("ZQSD ou WASD", "marcher"), ("Espace", "sauter"), ("Souris", "regarder"), ("Clic gauche ou F, maintenu", "tir continu"), ("Clic droit ou E", "l'action de ton animal"),
    ("Morse : clic droit", "la lunette (zoom) ; son action est sur E"), ("R", "le pouvoir de ton animal, toutes les 20 s : il ne rate jamais l'ennemi visé"),
    ("V", "vue de dos ou à la première personne"), ("M", "toute la carte : intouchable mais immobile, 20 s au plus, puis 1 min de recharge"), ("Échap", "pause"),
    ("K", "suicide : une mort au hasard"), ("L", "abandonner la partie (avec confirmation)"), ("N", "volumes du son, section par section (aussi dans la room)"),
    ("P", "images par seconde et coût d'une image, sans quitter la partie"), ("I", "les règles du jeu, en jeu (dans la room : le bouton « Règles du jeu »)"), ("H", "cette aide"),
];
/// bonus.js BOONS: name, what it does, colour
const BOONS: [(&str, &str, &str); 8] = [
    ("Crocs", "dégâts ×1,35", "#ff5a4a"), ("Carapace", "dégâts reçus ×0,65", "#4ab0ff"), ("Plume", "plus vite, sauts plus hauts", "#7ee07a"), ("Rafale", "tirs ×1,8", "#ffd84a"),
    ("Greffe", "membres repoussés, +20 de vie", "#ff8fc8"), ("Camouflage", "les autres ne te voient qu'à 8 m", "#b07cff"), ("Points ×2", "chaque point compte double", "#ff9a2a"),
    ("Piège", "tu sèmes des pièges à mâchoires", "#a8b4c4"),
];

fn fr(x: f32) -> String { format!("{x}").replace('.', ",") }
fn spread(l: impl Iterator<Item = f32>) -> String { // « 8 à 12 », or « 20 » when all agree
    let l: Vec<f32> = l.collect();
    let (a, b) = (l.iter().copied().fold(f32::MAX, f32::min), l.iter().copied().fold(f32::MIN, f32::max));
    if a == b { fr(a) } else { format!("{} à {}", fr(a), fr(b)) }
}
fn pct(k: f32) -> String { let p = ((k - 1.0) * 100.0).round(); format!("{}{} %", if p > 0.0 { "+" } else { "−" }, p.abs()) }
fn bareme() -> String { // « ×3 jusqu'à 2, ×2,5 à 3, ×2 de 4 à 8 »
    let mut g: Vec<(f32, usize, usize)> = vec![];
    for n in 1..=8 { match g.last_mut() { Some(l) if l.0 == BAREME[n] => l.2 = n, _ => g.push((BAREME[n], n, n)) } }
    g.iter().enumerate().map(|(i, &(m, a, b))| format!("×{} {}", fr(m), if a == b { format!("à {a}") } else if i == 0 { format!("jusqu'à {b}") } else { format!("de {a} à {b}") })).collect::<Vec<_>>().join(", ")
}

// a paragraph: plain in dim, **bold** in ink, {pts} a small gold pill (as text: bevy_ui has no inline boxes)
fn riche(c: &mut Commands, look: &Look, parent: Entity, s: &str, px: f32, dim: &str) -> Entity {
    let t = c.spawn((Text::default(), look.fredoka(px, 500), TextColor(hex(dim)), ChildOf(parent))).id();
    let mut rest = s;
    while !rest.is_empty() {
        let next = [rest.find("**"), rest.find('{')].into_iter().flatten().min().unwrap_or(rest.len());
        if next > 0 { c.spawn((TextSpan::new(&rest[..next]), look.fredoka(px, 500), TextColor(hex(dim)), ChildOf(t))); }
        rest = &rest[next..];
        if let Some(r) = rest.strip_prefix("**") { let e = r.find("**").unwrap_or(r.len()); c.spawn((TextSpan::new(&r[..e]), look.fredoka(px, 600), TextColor(hex(INK)), ChildOf(t))); rest = r.get(e + 2..).unwrap_or(""); }
        else if let Some(r) = rest.strip_prefix('{') { let e = r.find('}').unwrap_or(r.len()); c.spawn((TextSpan::new(format!(" {} ", &r[..e])), look.lilita(px), TextColor(hex(GOLD)), ChildOf(t))); rest = r.get(e + 1..).unwrap_or(""); }
    }
    t
}

fn col(gap: f32) -> Node { Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(gap), ..default() } }

// a list with a hue's blob before each line
fn liste(c: &mut Commands, look: &Look, parent: Entity, hue: &str, l: &[String]) {
    let ul = c.spawn((col(7.0), ChildOf(parent))).id();
    for (i, s) in l.iter().enumerate() {
        let li = c.spawn((Node { column_gap: Val::Px(9.0), ..default() }, ChildOf(ul))).id();
        let r = [(50.0, 45.0, 55.0, 50.0), (46.0, 54.0, 50.0, 52.0), (55.0, 48.0, 46.0, 52.0)][i % 3]; // no two blobs the same
        c.spawn((BackgroundColor(hex(hue).with_alpha(0.85)), Node { width: Val::Px(8.0), height: Val::Px(7.0), margin: UiRect::new(Val::Px(3.0), Val::ZERO, Val::Px(8.0), Val::ZERO), flex_shrink: 0.0,
            border_radius: BorderRadius::new(Val::Percent(r.0), Val::Percent(r.1), Val::Percent(r.2), Val::Percent(r.3)), ..default() }, ChildOf(li)));
        riche(c, look, li, s, 15.0, DIM);
    }
}

// pills in a row (the feats, the R powers)
fn pilules(c: &mut Commands, look: &Look, parent: Entity, l: &[(&str, &str)]) {
    let row = c.spawn((Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(6.0), row_gap: Val::Px(6.0), margin: UiRect::top(Val::Px(4.0)), ..default() }, ChildOf(parent))).id();
    for (b, em) in l {
        let t = c.spawn((BackgroundColor(hex("#ffd84a1c")), BorderColor::all(hex("#ffd84a55")), Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() },
            ChildOf(row), Text::new(*b), look.fredoka(14.0, 600), TextColor(hex("#fff1cc")))).id();
        if !em.is_empty() { c.spawn((TextSpan::new(format!("  {em}")), look.fredoka(12.0, 500), TextColor(hex(DIM)), ChildOf(t))); }
    }
}

// a card: its badge on the top left edge, a title, then what f puts in it
fn carte(c: &mut Commands, look: &Look, assets: &AssetServer, grille: Entity, k: usize, ico: &str, hue: &str, titre: &str, large: bool) -> Entity {
    let h = hex(hue);
    let m = |a: f32, b: Color| -> Color { let (x, y) = (h.to_srgba(), b.to_srgba()); Color::srgba(x.red * a + y.red * (1.0 - a), x.green * a + y.green * (1.0 - a), x.blue * a + y.blue * (1.0 - a), y.alpha.max(x.alpha * a)) };
    let card = c.spawn((BackgroundGradient::from(LinearGradient::degrees(170.0, vec![ColorStop::auto(m(0.13, hex("#1c1626b8"))), ColorStop::percent(hex("#1c1626b8"), 55.0)])),
        BorderColor::all(m(0.3, hex("#ffffff1a"))), BoxShadow::new(hex("#00000044"), Val::ZERO, Val::Px(8.0), Val::ZERO, Val::Px(28.0)),
        Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), padding: UiRect::new(Val::Px(20.0), Val::Px(20.0), Val::Px(16.0), Val::Px(18.0)), border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(20.0)), grid_column: if large { GridPlacement::span(2) } else { GridPlacement::DEFAULT }, ..default() }, ChildOf(grille))).id();
    let tilt = if k % 2 == 0 { -6.0 } else { 5.0 }; // regles.js .badge, and the even cards' other way
    c.spawn((BackgroundColor(m(0.26, hex("#241a2c"))), BorderColor::all(m(0.7, Color::WHITE)), BoxShadow::new(hex("#00000066"), Val::ZERO, Val::Px(6.0), Val::ZERO, Val::Px(14.0)),
        UiTransform { rotation: Rot2::degrees(tilt), ..default() },
        Node { position_type: PositionType::Absolute, top: Val::Px(-12.0), left: Val::Px(16.0), width: Val::Px(44.0), height: Val::Px(44.0), border: UiRect::all(Val::Px(1.5)),
            justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::new(Val::Percent(46.0), Val::Percent(54.0), Val::Percent(50.0), Val::Percent(50.0)), ..default() },
        ChildOf(card), children![(ImageNode::new(assets.load(format!("pages/ico-{ico}.png"))), Node { width: Val::Px(32.0), height: Val::Px(32.0), ..default() })]));
    c.spawn((Text::new(titre), look.shantell(27.0), TextColor::WHITE, Node { margin: UiRect::left(Val::Px(56.0)), ..default() }, ChildOf(card)));
    card
}

pub fn dessiner(c: &mut Commands, look: &Look, assets: &AssetServer, root: Entity) {
    let p = PTS0;
    let s = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let main = c.spawn((Node { width: Val::Percent(100.0), max_width: Val::Px(1120.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(22.0), flex_shrink: 0.0,
        padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(22.0), Val::Px(48.0)), ..default() }, ChildOf(root))).id();
    // the title
    let head = c.spawn((col(16.0), ChildOf(main))).id();
    c.spawn((Text::new("Les règles du jeu"), look.shantell(66.0), TextColor::WHITE, TextShadow { offset: Vec2::new(0.0, 2.0), color: hex("#00000088") }, ChildOf(head)));
    c.spawn((Text::new("Tout ce qu'il faut savoir avant de lâcher les fauves"), look.fredoka(17.0, 600), TextColor(hex(DIM)), LetterSpacing::Px(0.5), ChildOf(head)));
    // the 4 steps, a little askew each
    let etapes = c.spawn((Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::flex(3, 1.0), column_gap: Val::Px(16.0), row_gap: Val::Px(16.0), ..default() }, ChildOf(main))).id();
    let steps = [
        ("Choisis ton animal", "Huit animaux, deux par territoire : les deux d'un même territoire font équipe. Quatre équipes, et des bots pour les places vides.".to_string()),
        ("Marque des points", "Abats, démembre, ramasse les essences de tes victimes, prends les monuments et tiens-les.".to_string()),
        ("Fais rire le dieu", "Au milieu de Tohubourg est couché **Tohu-Bohu**, le dieu qui s'ennuie : il a fait les régions et les animaux pour se distraire. L'équipe qui le fait le plus rire aura son vœu.".to_string()),
        ("Gagne", format!("La première équipe à {GOAL} points gagne. Ou, en partie au temps, la meilleure au bout du chrono ; à égalité, le point suivant gagne.")),
    ];
    for (i, (t, d)) in steps.iter().enumerate() {
        let li = c.spawn((BackgroundGradient::from(LinearGradient::degrees(160.0, vec![ColorStop::auto(hex("#ffd84a26")), ColorStop::percent(hex("#1c1626b0"), 60.0)])), BorderColor::all(hex("#ffd84a55")),
            BoxShadow::new(hex("#00000055"), Val::ZERO, Val::Px(10.0), Val::ZERO, Val::Px(30.0)), UiTransform { rotation: Rot2::degrees([-0.8, 0.5, -0.3, 0.6][i]), ..default() },
            Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), padding: UiRect::new(Val::Px(74.0), Val::Px(18.0), Val::Px(16.0), Val::Px(16.0)), border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::new(Val::Px(22.0), Val::Px(26.0), Val::Px(20.0), Val::Px(24.0)), ..default() }, ChildOf(etapes))).id();
        c.spawn((Text::new((i + 1).to_string()), look.shantell(64.0), TextColor(hex(GOLD)), TextShadow { offset: Vec2::new(0.0, 3.0), color: hex("#00000077") },
            Node { position_type: PositionType::Absolute, left: Val::Px(16.0), top: Val::Px(4.0), ..default() }, ChildOf(li)));
        c.spawn((Text::new(*t), look.shantell(22.0), TextColor::WHITE, ChildOf(li)));
        riche(c, look, li, d, 14.0, DIM);
    }
    let grille = c.spawn((Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::flex(2, 1.0), column_gap: Val::Px(16.0), row_gap: Val::Px(26.0), align_items: AlignItems::Start, margin: UiRect::top(Val::Px(8.0)), ..default() }, ChildOf(main))).id();
    let mut k = 0;
    let mut card = |c: &mut Commands, ico: &str, hue: &str, titre: &str, large: bool| { k += 1; (carte(c, look, assets, grille, k, ico, hue, titre, large), hue.to_string()) };

    // the points: two columns of pills and words, the feats, the barème
    let (pc, _) = card(c, "points", "#ffd84a", "Les points", true);
    let bar = c.spawn((Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::flex(2, 1.0), column_gap: Val::Px(24.0), row_gap: Val::Px(8.0), margin: UiRect::bottom(Val::Px(4.0)), ..default() }, ChildOf(pc))).id();
    for (n, t) in [(p.kill, "**Abattre** un ennemi : ces points restent sur son essence, à ramasser".to_string()), (p.push, "**Le pousser** dans la lave, le vide ou l'eau glacée : comptés tout de suite".into()),
        (p.limb, "**Arracher un membre** (tête, bras, jambe)".into()), (p.total, "**Tout démembrer** : en plus, quand il ne lui reste plus rien".into()), (p.take, "**Prendre un monument**".into()),
        (p.hold, format!("**Le tenir** : toutes les {} s tant que ton équipe le garde", fr(HOLD))), (p.feat, "**Chaque exploit**, pour le tueur, tout de suite".into())] {
        let li = c.spawn((Node { column_gap: Val::Px(12.0), align_items: AlignItems::Center, ..default() }, ChildOf(bar))).id();
        c.spawn((BackgroundColor(hex(GOLD)), BoxShadow::new(hex("#b88a10"), Val::ZERO, Val::Px(3.0), Val::ZERO, Val::ZERO), Node { min_width: Val::Px(46.0), justify_content: JustifyContent::Center,
            padding: UiRect::new(Val::ZERO, Val::ZERO, Val::Px(3.0), Val::Px(2.0)), border_radius: BorderRadius::new(Val::Px(12.0), Val::Px(14.0), Val::Px(11.0), Val::Px(13.0)), flex_shrink: 0.0, ..default() },
            ChildOf(li), children![(Text::new(format!("+{n}")), look.lilita(22.0), TextColor(hex("#3a2410")))]));
        riche(c, look, li, &t, 15.0, DIM);
    }
    pilules(c, look, pc, &[("Premier sang", ""), ("Doublé", "deux en 5 s"), ("En série", "3, 5, 7…"), ("Vengeance", "sur ton dernier tueur"), ("Détrôné", "le premier du classement"), ("À cloche-pied", "sur une jambe")]);
    riche(c, look, pc, &format!("Les points ci-dessus sont multipliés selon le nombre de joueurs ({}), pour qu'une partie dure une dizaine de minutes.", bareme()), 13.0, DIM);

    // the titles: each meaning and its titles
    let (tc, _) = card(c, "titres", "#f2bcc6", "Les titres", true);
    riche(c, look, tc, "Toutes les 10 s, chacun reçoit un **titre** sous son nom, au classement : ce qui le distingue le plus des autres dans cette partie. Jamais deux joueurs n'ont le même. Survole un titre pour voir ce qu'il veut dire.", 15.0, DIM);
    let dl = c.spawn((Node { display: Display::Grid, grid_template_columns: vec![GridTrack::flex(2.0), GridTrack::flex(3.0)], column_gap: Val::Px(14.0), row_gap: Val::Px(5.0), ..default() }, ChildOf(tc))).id();
    for (d, t) in titres::TRAITS.iter().map(|t| (t.3, t.2.join(", "))).chain([(titres::CALME_SENS, titres::CALME.join(", "))]) {
        let mut d = d.to_string(); d.replace_range(..1, &d[..1].to_uppercase());
        c.spawn((Text::new(d), look.fredoka(14.0, 600), TextColor(hex("#ffe0e6")), ChildOf(dl)));
        c.spawn((Text::new(t), look.fredoka(14.0, 500), TextColor(hex(DIM)), ChildOf(dl)));
    }

    let a2 = &crate::armes2::ARME2;
    let (ac, hue) = card(c, "animal", "#f0a070", "Ton animal", false);
    liste(c, look, ac, &hue, &[
        "**Son arme** (clic gauche ou F, maintenu) : à chacun la sienne, perçante, tranchante, brûlante, glaçante ou contondante.".into(),
        format!("**Son action** (E ou clic droit) : un tour farfelu qui dérange l'ennemi, puis {} s de recharge. Touché par un tour ? Une carte en bas de l'écran te dit comment t'en sortir.", spread(crate::pouvoirs::ACTS.into_iter())),
        format!("**Son pouvoir** (R) : toutes les {} s, sur l'ennemi visé, jusqu'à {} m selon l'animal. Il ne rate jamais, mais blesse moins les petits gabarits.", spread(a2.iter().map(|a| a.every)), spread(a2.iter().map(|a| a.r))),
        "Trois gabarits : les petits sont vifs et fragiles, les grands lents et solides. Tout est dans sa **fiche** : clique son portrait dans la room.".into()]);
    pilules(c, look, ac, &a2.iter().map(|a| (a.nom, "")).collect::<Vec<_>>());

    let (ec, hue) = card(c, "essence", "#ffb84a", "Les essences", false);
    riche(c, look, ec, "Un animal abattu brûle et laisse une **essence** à l'endroit où il est tombé. Elle porte les points du coup.", 15.0, DIM);
    liste(c, look, ec, &hue, &["Un **ennemi** du mort qui passe dessus marque ces points.".into(), "Un **coéquipier** du mort qui passe dessus la sauve : personne ne l'aura.".into(),
        format!("Une mort sans tueur (chute, suicide) laisse une essence de {{+{}}}, à voler.", p.stray), "Une seule essence par animal : sa mort suivante remplace l'ancienne.".into()]);

    let (mc, hue) = card(c, "monument", "#e8e0f0", "Territoires et monuments", false);
    riche(c, look, mc, "Chaque territoire a son monument, au milieu d'un **anneau de runes**.", 15.0, DIM);
    liste(c, look, mc, &hue, &[format!("Reste **seul {} s** dans l'anneau pour le prendre. À plusieurs, c'est disputé : la prise attend. Vide, elle retombe.", fr(CAP)),
        "Le monument reste à ton équipe jusqu'à ce qu'un autre le prenne.".into(),
        format!("**Chez toi** (ton territoire, ou une région dont ton équipe tient le monument), tu frappes {} et tu encaisses {}.", pct(DEALT[1]), pct(TAKEN[1])),
        format!("Dans le territoire **d'en face** (la Grelotte face au Sablazar, le Rocabrupt face à la Verdouille), c'est l'inverse, en plus doux : {} et {}. Tohubourg est neutre.", pct(DEALT[2]), pct(TAKEN[2]))]);

    let (rc, hue) = card(c, "retour", "#8fd0ff", "Mourir et revenir", false);
    liste(c, look, rc, &hue, &[format!("Ta mort dure **{} s**, la même pour toutes : tu la regardes de loin, d'abord ta tête, puis ton tueur dans le cadre (la souris tourne autour), et un compteur te dit quand tu reviens. Puis ton corps brûle en essence et tu reviens **près de ton monument**.", fr(crate::tirs::coups::MORT)),
        "Si une autre équipe tient le monument de ton territoire, c'est l'**exil** : tu reviens loin, à 45–70 m du monument.".into(), "Reprends ton monument pour revenir chez toi !".into()]);

    use crate::monstres as mo;
    let (oc, hue) = card(c, "orbe", "#c49aff", "L'orbe et les monstres", false);
    liste(c, look, oc, &hue, &[format!("L'orbe, c'est la bille de **Tohu-Bohu** : elle roule près de lui, à Tohubourg, {} s après le début, puis {} min après chaque usage.", fr(mo::FIRST), fr(mo::AGAIN / 60.0)),
        "Prends-la : tu la portes au-dessus de la tête, et tu la lâches si tu tombes.".into(),
        "Porte-la dans un **anneau de ton équipe** : le monstre de cette région, un des animaux du dieu, se réveille (le Géant de glace, la Tortue de terre, le Dragon, le Grand Aigle).".into(),
        format!("Il prévient {} s, puis frappe {} s la région où il y a le plus d'ennemis du porteur. Ses victimes comptent pour le porteur. Un seul monstre à la fois, et rien ne l'arrête.", fr(mo::WARN), fr(mo::STRIKE))]);

    let (cc, hue) = card(c, "coeur", "#ff6a7a", "La vie et les cœurs", false);
    liste(c, look, cc, &hue, &["La vie ne remonte pas toute seule : seuls les **cœurs** soignent.".into(),
        format!("Trois par territoire, deux à Tohubourg. Passe dessus : **+{}** de vie, et les brûlures et le gel s'arrêtent.", fr(crate::bonus::HEAL)),
        format!("Un cœur pris revient {} s plus tard. Un membre perdu, lui, reste perdu jusqu'à ta mort.", fr(crate::bonus::AGAIN_HEART))]);

    let (bc, hue) = card(c, "blessure", "#f6f2ff", "Les blessures", false);
    liste(c, look, bc, &hue, &s(&["Chaque coup touche une partie du corps, et les membres tombent.", "Une jambe en moins : à cloche-pied. Les deux : tu rampes. Un bras en moins : tu lances d'une main.",
        "Chaque arme blesse à sa façon (perçant, tranchant, brûlant, glaçant, contondant), et chaque animal y résiste plus ou moins : tout est dans sa fiche."]));

    let (nc, _) = card(c, "bonus", "#7ee07a", "Les bonus", true);
    riche(c, look, nc, &format!("Huit sortes de bonus flottent sur la carte, à dix endroits. Un bonus dure {} min ; pris, il revient {} s plus tard.", fr(crate::bonus::LAST / 60.0), fr(crate::bonus::AGAIN)), 15.0, DIM);
    let bg = c.spawn((Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::flex(4, 1.0), column_gap: Val::Px(10.0), row_gap: Val::Px(10.0), ..default() }, ChildOf(nc))).id();
    for (i, (n, d, css)) in BOONS.iter().enumerate() {
        let b = hex(css);
        let r = [(16.0, 18.0, 15.0, 17.0), (18.0, 15.0, 17.0, 16.0)][i % 2];
        let sp = c.spawn((BackgroundColor(b.with_alpha(0.12)), BorderColor::all(b.with_alpha(0.45)), Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), padding: UiRect::new(Val::Px(12.0), Val::Px(12.0), Val::Px(10.0), Val::Px(11.0)),
            border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::new(Val::Px(r.0), Val::Px(r.1), Val::Px(r.2), Val::Px(r.3)), ..default() }, ChildOf(bg))).id();
        c.spawn((BackgroundGradient::from(RadialGradient::new(UiPosition::TOP_LEFT.at_percent(35.0, 30.0), RadialGradientShape::FarthestCorner, vec![ColorStop::auto(hex("#ffffff99")), ColorStop::percent(b, 45.0)])),
            BoxShadow::new(b, Val::ZERO, Val::ZERO, Val::ZERO, Val::Px(10.0)), Node { width: Val::Px(16.0), height: Val::Px(16.0), margin: UiRect::bottom(Val::Px(4.0)), border_radius: BorderRadius::MAX, ..default() }, ChildOf(sp)));
        c.spawn((Text::new(*n), look.fredoka(15.0, 600), TextColor(hex(INK)), ChildOf(sp)));
        c.spawn((Text::new(*d), look.fredoka(13.0, 500), TextColor(hex(DIM)), ChildOf(sp)));
    }

    use crate::bouclier as g;
    let (wc, hue) = card(c, "monde", "#a8c8e0", "Le monde", false);
    liste(c, look, wc, &hue, &["La **lave**, le **vide** et l'**eau glacée** tuent sur le coup : pousses-y tes ennemis.".into(), "Les **tremplins** lancent sur les toits, les mesas, la corniche du dessus.".into(),
        "Les **passages** (tunnels, défilé, corniche) relient deux territoires voisins sans passer par Tohubourg.".into(),
        format!("**M** ouvre toute la carte : tu es intouchable mais immobile, {} s au plus, puis {} min de recharge.", fr(g::MOST), fr(g::REST / 60.0))]);

    use crate::dangers::zones as z;
    let (zc, hue) = card(c, "risques", "#ff9a5a", "Les zones à risque", false);
    riche(c, look, zc, &format!("Toutes les {} min (la première après {} min), Tohu-Bohu a une humeur, et une région en pâtit : elle s'annonce {} s avant, avec un panneau en haut de l'écran. Ceux qui sont chez eux ne craignent rien : ils connaissent leur terre. Ses morts ne rapportent rien à personne.",
        fr(z::EVERY / 60.0), fr(z::FIRST / 60.0), fr(z::WARN)), 15.0, DIM);
    liste(c, look, zc, &hue, &[format!("**Éboulement**, au Rocabrupt, quand il se roule par terre : des rochers tombent {} s au pied des falaises. Leur ombre au sol prévient ; dessous, {} de dégâts et un choc.", fr(z::ROCKS), fr(z::DAMAGE)),
        format!("**Avalanche**, à la Grelotte, quand il se gratte le bonnet : un mur de neige dévale le massif vers le sud. Pris dedans : {} de dégâts, projeté et étourdi.", fr(z::DAMAGE)),
        format!("**Crue de lave**, au Sablazar, quand il rote : la lave déborde sur les berges, case après case, {} s. Qui s'y trouve meurt.", fr(z::HOLD)),
        format!("**Crue du fleuve**, à la Verdouille, quand il éternue : le fleuve déborde {} s et entraîne vers la cascade. Remonte le courant ou sors de l'eau.", fr(z::HOLD)),
        format!("**Pont qui s'effondre**, à Tohubourg, quand il tape du poing : le pont du canal tremble, puis tombe à l'eau. Il revient {} s plus tard. Personne n'est épargné.", fr(z::GONE))]);

    let (qc, hue) = card(c, "equipes", "#f0b050", "Équipes et bots", false);
    liste(c, look, qc, &hue, &s(&["Deux animaux du même territoire font équipe : pas de tir ami entre eux.", "L'hôte de la room remplit les places vides de bots, de Facile à Difficile.", "Pour lancer, il faut au moins deux équipes."]));

    // the keys, two columns of key + words (P left out: a debug reading)
    let (kc, _) = card(c, "touches", "#d8b4ff", "Les commandes", true);
    let dl = c.spawn((Node { display: Display::Grid, grid_template_columns: vec![GridTrack::auto(), GridTrack::flex(1.0), GridTrack::auto(), GridTrack::flex(1.0)], column_gap: Val::Px(14.0), row_gap: Val::Px(9.0), align_items: AlignItems::Center, ..default() }, ChildOf(kc))).id();
    for (k, v) in KEYS.iter().filter(|(k, _)| *k != "P") {
        let (who, keys) = k.split_once(" : ").unwrap_or(("", k));
        let (main, tail) = keys.split_once(", ").unwrap_or((keys, ""));
        let dt = c.spawn((Node { justify_content: JustifyContent::End, align_items: AlignItems::Center, column_gap: Val::Px(5.0), ..default() }, ChildOf(dl))).id();
        if !who.is_empty() { c.spawn((Text::new(format!("{who} :")), look.fredoka(13.0, 500), TextColor(hex(DIM)), ChildOf(dt))); }
        for (i, t) in main.split(" ou ").enumerate() {
            if i > 0 { c.spawn((Text::new("ou"), look.fredoka(13.0, 500), TextColor(hex(DIM)), ChildOf(dt))); }
            c.spawn((BackgroundColor(hex("#ffffff14")), BorderColor::all(hex("#ffffff40")), Node { padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)), border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(1.0), Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(7.0)), ..default() }, ChildOf(dt), children![(Text::new(t), look.fredoka(13.0, 600), TextColor::WHITE)]));
        }
        let v = if *v == "cette aide" { "l'aide des touches, en jeu" } else { v };
        c.spawn((Text::new(if tail.is_empty() { v.to_string() } else { format!("{v} ({tail})") }), look.fredoka(15.0, 500), TextColor(hex(DIM)), ChildOf(dl)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mots() {
        assert_eq!(bareme(), "×3 jusqu'à 2, ×2,5 à 3, ×2 de 4 à 8"); // as the JS page said
        assert_eq!((pct(1.25), pct(0.8), pct(0.85), pct(1.15)), ("+25 %".into(), "−20 %".into(), "−15 %".into(), "+15 %".into()));
        assert_eq!(spread([20.0, 20.0].into_iter()), "20");
        assert_eq!(spread([8.0, 12.0, 10.0].into_iter()), "8 à 12");
    }
}
