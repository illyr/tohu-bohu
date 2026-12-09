// A species' sheet (jeu/fiche.js): its numbers among the 8, its weapon and its action each played in a little scene seen from above, its R power,
// its strengths and weaknesses (build, matter, weapon), its territory. The texts from hud.json (the cards, the lands), the numbers from tirs.json.
// shortcut: its round face stands where the JS turned the 3D body on a plinth; a render-to-texture camera on a bot's body when it matters.
use bevy::{prelude::*, text::LetterSpacing};
use crate::hud::{hex, mix, Cartes, Look, GOLD};
use crate::regles::ZONES;
use crate::tirs::{vol::Arme, Armes, Build};

const INK: &str = "#f6f2ff";
const DIM: &str = "#c9bfdc";
const KIND: [(&str, &str, &str); 5] = [("pierce", "perçant", "#e8e0d0"), ("cut", "tranchant", "#ffd890"), ("melt", "brûlant", "#ffa040"), ("freeze", "glaçant", "#9adcf0"), ("blunt", "contondant", "#c8b8a0")];
const MATTER: [(&str, &str); 5] = [("freeze", "le froid"), ("melt", "le feu et l'acide"), ("pierce", "les piquants et les éclats"), ("cut", "les lames"), ("blunt", "les coups (pierres, charges)")];
const AWAY: [(&str, &str); 4] = [("froid", "desert"), ("desert", "froid"), ("montagne", "campagne"), ("campagne", "montagne")];

fn kind(k: &str) -> (&'static str, &'static str) { KIND.iter().find(|x| x.0 == k).map_or(("", "#ffffff"), |x| (x.1, x.2)) }
fn fr(x: f32, d: i32) -> String { let m = 10f32.powi(d); let s = format!("{}", (x * m).round() / m); s.replace('.', ",") } // toLocaleString("fr-FR", { maximumFractionDigits: d })
fn away(z: &str) -> &'static str { AWAY.iter().find(|a| a.0 == z).map_or("centre", |a| a.1) }
fn au(the: &str) -> String { if let Some(r) = the.strip_prefix("la ") { format!("à la {r}") } else if let Some(r) = the.strip_prefix("le ") { format!("au {r}") } else { format!("à {the}") } }
fn cap(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }
fn split(s: &str) -> (&str, &str) { s.split_once(" : ").unwrap_or((s, "")) }

/// fiche.js #fiche: the night, warmed by the species' colour at the top left
pub fn fond(hue: Color) -> BackgroundGradient {
    BackgroundGradient::from(RadialGradient::new(UiPosition::TOP_LEFT.at_percent(25.0, 10.0), RadialGradientShape::FarthestCorner,
        vec![ColorStop::auto(mix(hue, hex("#3a2f58"), 0.45)), ColorStop::percent(hex("#3a2f58"), 50.0), ColorStop::percent(hex("#1d1730"), 100.0)]))
}

fn dps(a: &Arme, b: &Build) -> f32 { a.damage * b.power * a.count.unwrap_or(1) as f32 * (b.rate / a.every) }

// a glass box with its title (and a small caps tag after it)
fn boite(c: &mut Commands, look: &Look, parent: Entity, titre: &str, tag: &str) -> (Entity, Entity) {
    let b = c.spawn((BackgroundColor(hex("#1c1626a8")), BorderColor::all(hex("#ffffff2e")), BoxShadow::new(hex("#00000044"), Val::ZERO, Val::Px(8.0), Val::ZERO, Val::Px(28.0)),
        Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(10.0), padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(14.0), Val::Px(16.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() }, ChildOf(parent))).id();
    let h = c.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), flex_wrap: FlexWrap::Wrap, ..default() }, ChildOf(b))).id();
    c.spawn((Text::new(titre), look.shantell(28.0), TextColor::WHITE, ChildOf(h)));
    if !tag.is_empty() {
        c.spawn((BorderColor::all(hex("#ffffff33")), Node { padding: UiRect::axes(Val::Px(9.0), Val::Px(2.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, ChildOf(h),
            children![(Text::new(tag.to_uppercase()), look.fredoka(11.0, 600), TextColor(hex(DIM)), LetterSpacing::Px(1.2))]));
    }
    (b, h)
}
fn texte(c: &mut Commands, look: &Look, parent: Entity, s: &str) { c.spawn((Text::new(s), look.fredoka(15.0, 500), TextColor(hex(DIM)), ChildOf(parent))); }

/// the little scenes, played by `jouer` from the time the page opened
#[derive(Component)]
pub struct Scene2d { sp: usize, foe: usize, action: bool, t0: f32 }

pub fn dessiner(c: &mut Commands, look: &Look, cartes: &Cartes, armes: &Armes, root: Entity, sp: usize, t0: f32) {
    let e = &cartes.especes[sp];
    let (hue, z) = (cartes.hue(sp), ZONES[sp]);
    let mate = (0..8).find(|&k| k != sp && ZONES[k] == z).unwrap_or(sp);
    let foe = (0..8).find(|&k| ZONES[k] == away(z)).unwrap_or(0);
    let me = &armes.especes[sp];
    let (a, b) = (&me.shot, &me.build);
    let the = |z: &str| cartes.regions.get(z).map_or(String::new(), |r| r.1.clone());

    let main = c.spawn((Node { width: Val::Percent(100.0), max_width: Val::Px(1180.0), display: Display::Grid, grid_template_columns: vec![GridTrack::px(420.0), GridTrack::flex(1.0)],
        column_gap: Val::Px(18.0), row_gap: Val::Px(18.0), align_items: AlignItems::Start, flex_shrink: 0.0, padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(22.0), Val::Px(40.0)), ..default() }, ChildOf(root))).id();
    // the name, the species, the team, the build
    let head = c.spawn((Node { grid_column: GridPlacement::span(2), flex_direction: FlexDirection::Column, row_gap: Val::Px(14.0), ..default() }, ChildOf(main))).id();
    c.spawn((Text::new(&e.nick), look.shantell(66.0), TextColor::WHITE, TextShadow { offset: Vec2::new(0.0, 2.0), color: hex("#00000088") }, ChildOf(head)));
    c.spawn((Text::new(format!("{} · Équipe {} avec {} · gabarit {}", e.name, cartes.equipe(sp).0, cartes.especes[mate].nick, b.name.to_lowercase())), look.fredoka(17.0, 600), TextColor(hex(DIM)), LetterSpacing::Px(0.5), ChildOf(head)));

    // the left: its face on its colour, and what its body is made of
    let gauche = c.spawn((BackgroundColor(hex("#1c1626a8")), BorderColor::all(hex("#ffffff2e")), BoxShadow::new(hex("#00000044"), Val::ZERO, Val::Px(8.0), Val::ZERO, Val::Px(28.0)),
        Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(18.0), padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(48.0), Val::Px(16.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(18.0)), overflow: Overflow::clip(), ..default() }, ChildOf(main))).id();
    c.spawn((BackgroundGradient::from(RadialGradient::new(UiPosition::CENTER, RadialGradientShape::ClosestSide, vec![ColorStop::auto(hue.with_alpha(0.55)), ColorStop::percent(hue.with_alpha(0.0), 100.0)])),
        Node { width: Val::Px(320.0), height: Val::Px(320.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, ChildOf(gauche),
        children![(ImageNode::new(look.tete(cartes, sp)), BorderColor::all(Color::WHITE), BoxShadow::new(hex("#00000066"), Val::ZERO, Val::Px(10.0), Val::ZERO, Val::Px(26.0)),
            Node { width: Val::Px(230.0), height: Val::Px(230.0), border: UiRect::all(Val::Px(4.0)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() })]));
    let (mn, mt) = split(&e.body);
    let corps = c.spawn((Text::new(mn), look.fredoka(15.0, 600), TextColor::WHITE, Node { align_self: AlignSelf::Start, ..default() }, ChildOf(gauche))).id();
    c.spawn((TextSpan::new(format!(" : {mt}.")), look.fredoka(15.0, 500), TextColor(hex(DIM)), ChildOf(corps)));

    let col = c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(16.0), ..default() }, ChildOf(main))).id();
    // the numbers, each bar against the best of the 8
    let (bx, _) = boite(c, look, col, "En chiffres", "sur les 8 animaux");
    let nums: Vec<[f32; 4]> = armes.especes.iter().map(|o| [o.build.life, dps(&o.shot, &o.build), o.build.rate / o.shot.every, o.shot.speed]).collect();
    let rate = b.rate / a.every;
    let st = c.spawn((Node { display: Display::Grid, grid_template_columns: vec![GridTrack::px(170.0), GridTrack::flex(1.0), GridTrack::px(90.0)], column_gap: Val::Px(14.0), row_gap: Val::Px(8.0), align_items: AlignItems::Center, ..default() }, ChildOf(bx))).id();
    for (k, (l, v)) in [("Vie", format!("{}", b.life)), ("Dégâts par seconde", fr(dps(a, b), 0)), ("Cadence", format!("{} tir{}/s", fr(rate, 1), if rate >= 2.0 { "s" } else { "" })), ("Vitesse du tir", format!("{} m/s", a.speed))].into_iter().enumerate() {
        let top = nums.iter().map(|n| n[k]).fold(0.0, f32::max);
        c.spawn((Text::new(l), look.fredoka(14.0, 600), TextColor(hex(DIM)), ChildOf(st)));
        c.spawn((BackgroundColor(hex("#ffffff14")), Node { height: Val::Px(10.0), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() }, ChildOf(st),
            children![(BackgroundGradient::from(LinearGradient::to_right(vec![ColorStop::auto(mix(hue, Color::WHITE, 0.7)), ColorStop::auto(hue)])), Node { width: Val::Percent((nums[sp][k] / top * 100.0).max(6.0)), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() })]));
        c.spawn((Text::new(v), look.fredoka(14.0, 600), TextColor::WHITE, Node { justify_self: JustifySelf::End, ..default() }, ChildOf(st)));
    }

    // the weapon: its words, its scene, what it does
    let (wn, wt) = split(&e.weapon);
    let wn = wn.split(" (").next().unwrap_or(wn);
    let (bx, h) = boite(c, look, col, wn, "arme principale · clic gauche");
    let (kn, kc) = kind(&a.kind);
    c.spawn((BackgroundColor(hex(kc)), Node { padding: UiRect::axes(Val::Px(9.0), Val::Px(2.0)), border_radius: BorderRadius::MAX, ..default() }, ChildOf(h), children![(Text::new(kn), look.fredoka(13.0, 600), TextColor(hex("#241a2c")))]));
    texte(c, look, bx, &format!("{wt}."));
    scene(c, bx, Scene2d { sp, foe, action: false, t0 });
    let n = a.count.unwrap_or(1);
    let traits: Vec<String> = [
        (a.sever, "un membre touché se brise net".to_string()), (a.back, "revient dans la main".into()), (a.area.is_some(), format!("éclate sur {} m : pas besoin de viser juste", fr(a.area.unwrap_or(0.0), 1))),
        (a.lob.is_some(), "en cloche : passe par-dessus les murets".into()), (a.kind == "pierce", "troue le corps : on voit au travers".into()), (a.kind == "pierce", "double dégâts à la tête".into()),
        (a.kind == "cut", "coupe membres et tête".into()), (a.kind == "melt", "brûle encore 3 s, fait fondre une jambe".into()), (a.kind == "freeze", "gèle le membre : le coup suivant le brise".into()),
        (a.kind == "blunt", "écrase".into()), (n > 1, format!("{n} à la fois, en éventail")), (a.mouth, "craché : même sans bras".into()), (a.cuts, "coupe les ponts de corde".into()),
    ].into_iter().filter(|t| t.0).map(|t| t.1).collect();
    let row = c.spawn((Node { flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(6.0), row_gap: Val::Px(6.0), ..default() }, ChildOf(bx))).id();
    for t in traits {
        c.spawn((BackgroundColor(hex("#ffffff14")), BorderColor::all(hex("#ffffff30")), Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, ChildOf(row),
            children![(Text::new(t), look.fredoka(13.0, 600), TextColor(hex(INK)))]));
    }

    let (an, at) = split(&e.act);
    let (bx, _) = boite(c, look, col, an, "action · E ou clic droit");
    texte(c, look, bx, &format!("{at}."));
    scene(c, bx, Scene2d { sp, foe, action: true, t0 });

    let (pn, pt) = split(&e.pouvoir);
    let (bx, _) = boite(c, look, col, pn, &format!("pouvoir · R, toutes les {} s", fr(crate::armes2::ARME2[sp].every, 1)));
    texte(c, look, bx, &format!("{pt}."));
    texte(c, look, bx, "Il ne rate jamais l'ennemi visé, mais blesse moins les petits gabarits.");

    // strengths and weaknesses: the matter (resist), the build, the weapon, the lands
    let (mut plus, mut minus) = (vec![], vec![]);
    for (k, m) in MATTER { if let Some(&v) = me.resist.get(k) { (if v < 1.0 { &mut plus } else { &mut minus }).push(format!("{} {m} : dégâts ×{}", if v < 1.0 { "Encaisse" } else { "Craint" }, fr(v, 2))); } }
    match b.name.as_str() {
        "Grand" => { plus.push(format!("Beaucoup de vie ({}) et frappe fort (×{})", b.life, fr(b.power, 1))); minus.push("Grosse cible, recharge lente".into()); }
        "Petit" => { plus.push("Petite cible, tire vite, passe sous ce qui arrête les grands".into()); minus.push(format!("Peu de vie ({}), frappe moins fort (×{})", b.life, fr(b.power, 1))); }
        _ => plus.push("Équilibré : ni gros ni frêle".into()),
    }
    if a.every / b.rate > 1.0 { minus.push(format!("Un tir toutes les {} s : ne pas rater", fr(a.every / b.rate, 1))); }
    if a.lob.is_some() { minus.push("Tir en cloche : lent à arriver, se voit venir".into()); }
    if a.speed >= 40.0 { plus.push(format!("Tir rapide ({} m/s) : touche de loin", a.speed)); }
    use crate::regles::{DEALT, TAKEN};
    plus.push(format!("Chez lui ({}) : dégâts ×{}, reçus ×{}, insensible aux dangers du territoire", the(z), fr(DEALT[1], 2), fr(TAKEN[1], 2)));
    minus.push(format!("{}, le territoire d'en face : dégâts ×{}, reçus ×{}", cap(&au(&the(away(z)))), fr(DEALT[2], 2), fr(TAKEN[2], 2)));
    let (bx, _) = boite(c, look, col, "Forces et faiblesses", "");
    let fw = c.spawn((Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::flex(2, 1.0), column_gap: Val::Px(12.0), align_items: AlignItems::Start, ..default() }, ChildOf(bx))).id();
    for (titre, l, tint) in [("FORCES", plus, "#7ee07a"), ("FAIBLESSES", minus, "#ff8a7a")] {
        let ul = c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(7.0), ..default() }, ChildOf(fw))).id();
        c.spawn((Text::new(titre), look.fredoka(13.0, 600), TextColor(hex(tint)), LetterSpacing::Px(1.0), ChildOf(ul)));
        for t in l {
            c.spawn((BackgroundColor(hex(tint).with_alpha(0.12)), BorderColor::all(hex(tint).with_alpha(0.4)), Node { padding: UiRect::axes(Val::Px(9.0), Val::Px(6.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(9.0)), ..default() }, ChildOf(ul),
                children![(Text::new(t), look.fredoka(14.0, 500), TextColor(hex(INK)))]));
        }
    }

    // its territory: the map with the two of the team at home, and what the land holds
    let (bx, _) = boite(c, look, col, &format!("Son territoire : {}", the(z)), "");
    let tr = c.spawn((Node { display: Display::Grid, grid_template_columns: vec![GridTrack::px(220.0), GridTrack::flex(1.0)], column_gap: Val::Px(14.0), align_items: AlignItems::Start, ..default() }, ChildOf(bx))).id();
    let m = c.spawn((ImageNode::new(look.img("carte-sol")), BorderColor::all(hex("#ffffff2e")), Node { width: Val::Px(220.0), height: Val::Px(220.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(12.0)), overflow: Overflow::clip(), ..default() }, ChildOf(tr))).id();
    let pc = |x: f32| Val::Percent((x.clamp(-125.0, 125.0) + 165.0) / 330.0 * 100.0); // hud/cartes.rs HALF; the names and faces kept inside
    for (zz, s) in &cartes.spots {
        c.spawn((Node { position_type: PositionType::Absolute, left: pc(s[0].clamp(-95.0, 95.0) - 40.0), top: pc(s[1].clamp(-120.0, 112.0) + 4.0), width: Val::Percent(80.0 / 3.3), justify_content: JustifyContent::Center, ..default() }, ChildOf(m),
            children![(Text::new(cartes.regions.get(zz).map_or("", |r| r.0.as_str())), look.fredoka(10.0, 600), TextColor::WHITE, TextShadow { offset: Vec2::new(0.0, 1.0), color: hex("#000000cc") })]));
    }
    if let Some(s) = cartes.spots.get(z) {
        for (i, k) in [mate, sp].into_iter().enumerate() {
            let (x, y) = (s[0].clamp(-110.0, 110.0) + [-9.0, 9.0][i], s[1].clamp(-120.0, 120.0) - 12.0);
            c.spawn((ImageNode::new(look.tete(cartes, k)), BackgroundColor(cartes.hue(k)), BorderColor::all(if k == sp { hex(GOLD) } else { Color::WHITE }),
                Node { position_type: PositionType::Absolute, left: pc(x - 8.0), top: pc(y - 8.0), width: Val::Px(26.0), height: Val::Px(26.0), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() }, ChildOf(m)));
        }
    }
    let l = cartes.terres.get(&e.home);
    let dl = c.spawn((Node { display: Display::Grid, grid_template_columns: vec![GridTrack::auto(), GridTrack::flex(1.0)], column_gap: Val::Px(12.0), row_gap: Val::Px(8.0), ..default() }, ChildOf(tr))).id();
    for (dt, dd) in [("Monument", l.map(|l| format!("{} : le tenir rapporte des points et fait renaître l'équipe tout près", l.monument))), ("Le sol", l.map(|l| l.sol.clone())),
        ("Dangers", l.map(|l| format!("{} (sans effet sur ceux du territoire)", l.dangers))), ("Équipe", Some(format!("{} et {} : jamais de dégâts entre eux", e.nick, cartes.especes[mate].nick))), ("Départ", Some("Le rond de sa couleur sur la carte".into()))] {
        c.spawn((Text::new(dt), look.fredoka(14.0, 600), TextColor(hex(DIM)), ChildOf(dl)));
        c.spawn((Text::new(dd.unwrap_or_default()), look.fredoka(14.0, 500), TextColor(hex(INK)), ChildOf(dl)));
    }
}

// a scene's stage: the faint grid, then the layer `jouer` paints each frame
const W: f32 = 560.0;
const H: f32 = 220.0;
const Y: f32 = 110.0;
const R: f32 = 26.0;
fn scene(c: &mut Commands, parent: Entity, s: Scene2d) {
    let st = c.spawn((BackgroundColor(hex("#00000033")), BorderColor::all(hex("#ffffff1a")), Node { width: Val::Percent(100.0), aspect_ratio: Some(W / H), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(14.0)), overflow: Overflow::clip(), ..default() }, ChildOf(parent))).id();
    for x in (20..W as i32).step_by(40) { c.spawn((BackgroundColor(hex("#ffffff0a")), Node { position_type: PositionType::Absolute, left: Val::Percent(x as f32 / W * 100.0), width: Val::Px(1.0), height: Val::Percent(100.0), ..default() }, ChildOf(st))); }
    for y in (30..H as i32).step_by(40) { c.spawn((BackgroundColor(hex("#ffffff0a")), Node { position_type: PositionType::Absolute, top: Val::Percent(y as f32 / H * 100.0), height: Val::Px(1.0), width: Val::Percent(100.0), ..default() }, ChildOf(st))); }
    c.spawn((s, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, ChildOf(st)));
}

// what a frame paints, in the canvas's 560 × 220 units
struct P<'a, 'w, 's> { c: &'a mut Commands<'w, 's>, l: Entity, look: &'a Look, cartes: &'a Cartes }
impl P<'_, '_, '_> {
    fn at(x: f32, y: f32, w: f32, h: f32) -> Node { Node { position_type: PositionType::Absolute, left: Val::Percent((x - w / 2.0) / W * 100.0), top: Val::Percent((y - h / 2.0) / H * 100.0), width: Val::Percent(w / W * 100.0), height: Val::Percent(h / H * 100.0), ..default() } }
    fn rot(a: f32) -> UiTransform { UiTransform { rotation: Rot2::radians(a), ..default() } }
    fn face(&mut self, sp: usize, x: f32, y: f32, k: f32, spin: f32, tint: Option<Color>, ring: Color) {
        let d = 2.0 * R * k.max(0.01);
        let f = self.c.spawn((BackgroundColor(self.cartes.hue(sp)), BorderColor::all(ring), Self::rot(spin), Node { border: UiRect::all(Val::Px(2.5)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..Self::at(x, y, d, d) }, ChildOf(self.l),
            children![(ImageNode::new(self.look.tete(self.cartes, sp)), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() })])).id();
        if let Some(t) = tint { self.c.spawn((BackgroundColor(t), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() }, ChildOf(f))); }
    }
    fn ell(&mut self, x: f32, y: f32, rx: f32, ry: f32, a: f32, col: Color) { self.c.spawn((BackgroundColor(col), Self::rot(a), Node { border_radius: BorderRadius::MAX, ..Self::at(x, y, 2.0 * rx, 2.0 * ry) }, ChildOf(self.l))); }
    fn ring(&mut self, x: f32, y: f32, r: f32, col: Color, w: f32) { self.c.spawn((BorderColor::all(col), Node { border: UiRect::all(Val::Px(w)), border_radius: BorderRadius::MAX, ..Self::at(x, y, 2.0 * r, 2.0 * r) }, ChildOf(self.l))); }
    fn arc(&mut self, x: f32, y: f32, r: f32, col: Color, w: f32) { self.c.spawn((BorderColor::all(col), Node { border: UiRect::right(Val::Px(w)), border_radius: BorderRadius::MAX, ..Self::at(x, y, 2.0 * r, 2.0 * r) }, ChildOf(self.l))); } // the right side of a circle
    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, col: Color) {
        let (dx, dy) = (x1 - x0, y1 - y0);
        self.c.spawn((BackgroundColor(col), Self::rot(dy.atan2(dx)), Node { border_radius: BorderRadius::MAX, ..Self::at((x0 + x1) / 2.0, (y0 + y1) / 2.0, dx.hypot(dy).max(0.1), w) }, ChildOf(self.l)));
    }
    fn say(&mut self, s: &str, x: f32, y: f32, col: Color, px: f32) {
        self.c.spawn((Node { justify_content: JustifyContent::Center, ..Self::at(x, y - px * 0.4, 240.0, px * 1.4) }, ChildOf(self.l),
            children![(Text::new(s), self.look.fredoka(px, 600), TextColor(col), TextShadow { offset: Vec2::new(0.0, 1.5), color: hex("#1d1730c0").with_alpha(0.75 * col.alpha()) })]));
    }
    fn stars(&mut self, x: f32, y: f32, t: f32) { // three little twinkles turning over the head
        for k in 0..3 {
            let a = t * 5.0 + k as f32 * std::f32::consts::TAU / 3.0;
            let (sx, sy) = (x + a.cos() * 22.0, y - R - 6.0 + a.sin() * 7.0);
            self.ell(sx, sy, 6.0, 2.2, 0.3, hex("#ffe04a")); self.ell(sx, sy, 2.2, 6.0, 0.3, hex("#ffe04a"));
        }
    }
}

fn ease(a: f32, b: f32, p: f32) -> f32 { ((p - a) / (b - a)).clamp(0.0, 1.0) }
fn lerp(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn rnd(i: u32) -> f32 { ((i as f32 * 12.9898).sin() * 43758.547).rem_euclid(1.0) }
fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color { Color::srgba_u8(r, g, b, 0).with_alpha(a.clamp(0.0, 1.0)) }
fn css(n: Option<u32>) -> Color { let n = n.unwrap_or(0xffffff); Color::srgb_u8((n >> 16) as u8, (n >> 8) as u8, n as u8) }

/// every frame: each scene's layer emptied and painted again at its time (the sheets only open one at a time, a few dozen nodes)
pub fn jouer(mut c: Commands, time: Res<Time>, look: Option<Res<Look>>, cartes: Option<Res<Cartes>>, armes: Option<Res<Armes>>, q: Query<(Entity, &Scene2d)>) {
    let (Some(look), Some(cartes), Some(armes)) = (look, cartes, armes) else { return };
    for (l, s) in &q {
        c.entity(l).despawn_related::<Children>();
        let t = time.elapsed_secs() - s.t0;
        let mut p = P { c: &mut c, l, look: &look, cartes: &cartes };
        if s.action { action(&mut p, s.sp, s.foe, t) } else { let e = &armes.especes[s.sp]; arme(&mut p, s.sp, s.foe, &e.shot, &e.build, t) }
    }
}

// the weapon: shots as its own (shape, speed, fan, lob, boomerang), what they do on the foe (holes, cuts, burns, ice then a limb off, a shove), the damage popping up
fn arme(p: &mut P, sp: usize, foe: usize, a: &Arme, b: &Build, t: f32) {
    const HX: f32 = 80.0;
    const TX: f32 = 470.0;
    let t = t % 6.0; // the holes and cuts heal now and then, for the loop
    let every = (a.every / b.rate).max(0.14);
    let v = (a.speed * 9.0).clamp(170.0, 700.0);
    let dur = (TX - HX) / v;
    let (fly, hit) = if a.back { (dur * 2.2, dur * 1.1) } else { (dur, dur) };
    let n = a.count.unwrap_or(1);
    let dmg = (a.damage * b.power).round();
    let (kc, hot, tone) = (hex(kind(&a.kind).1), css(a.splash.or(a.burst).or(a.trail)), css(a.trail.or(a.burst)));
    let mut hits = vec![]; // when, which shot
    let mut flying = vec![];
    for k in 0.. {
        let f = 0.4 + k as f32 * every;
        if f > t { break; }
        for j in 0..n {
            let d = if n > 1 { (j as f32 - (n - 1) as f32 / 2.0) * 0.48 } else { 0.0 };
            if t - f >= hit { hits.push((f + hit, k * n + j, d)); } else { flying.push((t - f, d)); }
        }
    }
    let last = hits.last().map_or(99.0, |h| t - h.0);
    let push = (1.0 - last * 2.5).max(0.0);
    let ice = if a.kind == "freeze" { (1.0 - last * 0.8).max(0.0) } else { 0.0 };
    let burn = if a.kind == "melt" { (1.2 - last).max(0.0).min(1.0) } else { 0.0 };
    for &(th, i, d) in &hits {
        let age = t - th;
        if let Some(r) = a.area.filter(|_| age < 0.7) { p.ring(TX, Y + d * (TX - HX), r * 14.0 * (age * 4.0).min(1.0), hot.with_alpha((1.0 - age * 1.5).max(0.0)), 3.0); let _ = i; }
    }
    let fx = TX + (push * std::f32::consts::PI).sin() * 14.0;
    let tint = if ice > 0.0 { Some(rgba(160, 230, 255, 0.55 * ice)) } else if burn > 0.0 { Some(if a.trail == Some(0x9af060) { rgba(120, 230, 60, 0.4 * burn) } else { rgba(255, 120, 30, 0.4 * burn) }) } else { None };
    p.face(foe, fx, Y, 1.0, 0.0, tint, hex("#ff9a8a"));
    if burn > 0.0 { for k in 0..4 { let q = t * 3.0 + k as f32 * 1.6; p.ell(fx + q.cos() * 14.0, Y + 12.0 + (t * 30.0 + k as f32 * 7.0) % 18.0, 2.5, 2.5, 0.0, hot.with_alpha(burn * 0.8)); } }
    let keep = if a.kind == "pierce" { 9 } else { 6 };
    for &(_, i, _) in hits.iter().rev().take(keep) {
        let (mx, my) = ((rnd(i) - 0.5) * R, (rnd(i + 99) - 0.5) * R);
        if a.kind == "pierce" { p.ell(fx + mx, Y + my, 2.6, 2.6, 0.0, hex("#1d1730")); p.ell(fx + mx + 0.6, Y + my + 0.6, 1.0, 1.0, 0.0, hex("#ffffff50")); }
        if a.kind == "cut" { let r = rnd(i + 7) * 3.0; p.line(fx + mx - 6.0 * r.cos(), Y + my - 6.0 * r.sin(), fx + mx + 6.0 * r.cos(), Y + my + 6.0 * r.sin(), 2.5, hex("#a01830")); }
    }
    p.face(sp, HX, Y, 1.0, 0.0, None, hex(GOLD));
    for &(age, d) in &flying {
        let q = (age / fly).min(1.0);
        let (x, y, lift, ang);
        if a.back { x = HX + (TX - HX) * (std::f32::consts::PI * q).sin(); y = Y - 46.0 * (std::f32::consts::TAU * q).sin(); lift = 0.0; ang = age * 22.0; }
        else { x = HX + R + (TX - HX - R) * q; y = Y + d * (x - HX); lift = if a.lob.is_some() { (std::f32::consts::PI * q).sin() * 50.0 } else { 0.0 }; ang = if a.spin.is_some() { age * 12.0 } else { d }; }
        if a.lob.is_some() { p.ell(x, y + 4.0, 7.0, 3.0, 0.0, hex("#00000044")); }
        if a.trail.is_some() { p.line(x - 26.0, y - lift + if a.lob.is_some() { 6.0 } else { 0.0 }, x, y - lift, 3.0, tone.with_alpha(0.35)); }
        tir(p, sp, x, y - lift, ang);
    }
    for &(th, i, _) in &hits {
        let age = t - th;
        if age >= 1.2 { continue; }
        let (big, col) = match a.kind.as_str() { "freeze" => (true, hex("#bfefff")), "cut" if rnd(i + 3) < 0.25 => (false, p.cartes.hue(foe)), _ => continue };
        let (vx, vy) = if big { (120.0, -140.0) } else { (90.0 + rnd(i + 4) * 60.0, -80.0 - rnd(i + 5) * 60.0) };
        p.ell(TX + if big { 10.0 } else { 0.0 } + vx * age, Y + vy * age + 150.0 * age * age, if big { 12.0 } else { 8.0 }, if big { 5.0 } else { 3.5 }, age * 9.0, col);
    }
    for &(th, i, _) in &hits {
        let age = t - th;
        if age >= 1.0 { continue; }
        p.say(&format!("-{dmg}"), TX + (rnd(i + 11) - 0.5) * 20.0, Y - R - 8.0 - age * 30.0, kc.with_alpha(1.0 - age), 18.0);
        if a.kind == "freeze" { p.say("Membre brisé !", TX, Y + R + 22.0 - age * 30.0, hex("#bfefff").with_alpha(1.0 - age), 15.0); }
    }
}

// each species' shot, drawn at x, y turned by a (fiche.js SHAPE)
fn tir(p: &mut P, sp: usize, x: f32, y: f32, a: f32) {
    let (c, s) = (a.cos(), a.sin());
    let at = |u: f32| (x + u * c, y + u * s);
    match crate::regles::ESPECES[sp] {
        "Morse" => { let (x0, y0) = at(-34.0); p.line(x0, y0, x, y, 3.0, hex("#a07850")); let (tx, ty) = at(5.0); p.ell(tx, ty, 7.0, 4.0, a, hex("#9adcf0")); }
        "Manchot" => p.ell(x, y, 9.0, 3.5, a, hex("#d8f6ff")),
        "Fennec" => { p.ell(x - 5.0 * (a + 0.9).cos(), y - 5.0 * (a + 0.9).sin(), 7.0, 2.6, a + 0.9, hex("#c89050")); p.ell(x - 5.0 * (a - 0.9).cos(), y - 5.0 * (a - 0.9).sin(), 7.0, 2.6, a - 0.9, hex("#c89050")); }
        "Varan" => { p.ell(x, y, 11.0, 11.0, 0.0, hex("#ff4a1055")); p.ell(x, y, 7.0, 7.0, 0.0, hex("#ff8a30")); p.ell(x, y, 3.5, 3.5, 0.0, hex("#fff2a0")); }
        "Bouquetin" => { p.c.spawn((BackgroundColor(hex("#9a9080")), BorderColor::all(hex("#5a5048")), P::rot(a), Node { border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::new(Val::Percent(48.0), Val::Percent(56.0), Val::Percent(44.0), Val::Percent(52.0)), ..P::at(x, y, 17.0, 15.0) }, ChildOf(p.l))); }
        "Chouette" => p.ell(x, y, 11.0, 2.6, a, hex("#eef2f8")),
        "Grenouille" => { p.ell(x, y, 6.0, 6.0, 0.0, hex("#9af060")); p.ell(x - 2.0, y - 2.0, 2.0, 2.0, 0.0, hex("#e0ffc0")); }
        _ => { let (x0, y0) = at(-8.0); let (x1, y1) = at(5.0); p.line(x0, y0, x1, y1, 2.0, hex("#8a6a4a")); let (tx, ty) = at(6.5); p.ell(tx, ty, 3.0, 2.0, a, Color::WHITE); }
    }
}

// the action, one little play per species, 3.4 s round (fiche.js PLAY)
fn action(p: &mut P, sp: usize, foe: usize, t: f32) {
    use std::f32::consts::PI;
    const PER: f32 = 3.4;
    let q = (t % PER) / PER;
    let gold = hex(GOLD);
    match crate::regles::ESPECES[sp] {
        "Morse" => {
            let (hx, tx) = (230.0, 300.0);
            for k in 0..3 { let e = ease(0.15 + k as f32 * 0.08, 0.55 + k as f32 * 0.08, q); if e > 0.0 && e < 1.0 { p.ring(hx, Y, 20.0 + e * 110.0, rgba(191, 232, 255, 1.0 - e), 4.0); } }
            let s = ease(0.25, 0.3, q) > 0.0 && q < 0.9;
            p.face(foe, tx + if s { 10.0 } else { 0.0 }, Y, 1.0, 0.0, None, Color::WHITE);
            p.face(sp, hx, Y, 1.0 + 0.12 * (ease(0.12, 0.3, q) * PI).sin(), 0.0, None, gold);
            if s { p.stars(tx + 10.0, Y, t); p.say("Étourdi 2 s", tx + 10.0, Y + R + 22.0, Color::WHITE, 16.0); }
        }
        "Manchot" => {
            let e = ease(0.12, 0.5, q);
            let hx = lerp(70.0, 470.0, e);
            if e > 0.0 && e < 1.0 { for k in 1..6 { let y = Y - 12.0 + k as f32 * 4.0; p.line(hx - k as f32 * 16.0 - 20.0, y, hx - k as f32 * 16.0, y, 3.0, rgba(216, 246, 255, 0.5 - k as f32 * 0.08)); } }
            let h = ease(0.32, 0.6, q);
            let (fx, fy) = (290.0 + h * 180.0, Y - (h * PI).sin() * 50.0);
            p.face(foe, fx, fy, 1.0, h * 6.0, None, Color::WHITE);
            if q > 0.6 && q < 0.95 { p.stars(fx, fy, t); }
            p.face(sp, hx, Y, 1.0, PI / 2.0 * (e * 8.0).min(1.0), None, gold);
            if q > 0.6 && q < 0.95 { p.say("Renversé !", fx, fy + R + 22.0, Color::WHITE, 16.0); }
        }
        "Fennec" => {
            let tx = 400.0 + t.sin() * 6.0;
            let open = ease(0.3, 0.4, q) * (1.0 - ease(0.88, 0.95, q));
            if q > 0.15 && q < 0.32 { let red = hex("#ff5a4a"); p.ring(tx, Y, R + 8.0, red, 2.0); p.line(tx - R - 14.0, Y, tx + R + 14.0, Y, 2.0, red); p.line(tx, Y - R - 14.0, tx, Y + R + 14.0, 2.0, red); }
            if open > 0.0 { p.c.spawn((BackgroundColor(hex("#2a1d12")), BorderColor::all(hex("#9a7a4a")), Node { border: UiRect::all(Val::Px(3.0)), border_radius: BorderRadius::MAX, ..P::at(tx, Y + 6.0, 80.0 * open, 44.0 * open) }, ChildOf(p.l))); }
            p.face(foe, tx, Y + 8.0 * open, 1.0 - 0.3 * open, 0.0, None, Color::WHITE);
            p.face(sp, 110.0, Y, 1.0, 0.0, None, gold);
            if open > 0.9 { p.say("Coincé 2,5 s", tx, Y + R + 30.0, Color::WHITE, 16.0); }
        }
        "Varan" => { // a trail of flames where it ran, each alive 2.4 s from when it was laid
            let e = ease(0.05, 0.45, q);
            let hx = lerp(60.0, 330.0, e);
            let tc = t % PER;
            let mut lit = false;
            let mut x = 42.0;
            while x <= hx - 18.0 && e > 0.0 {
                let laid = (0.05 + 0.4 * ((x + 18.0 - 60.0) / 270.0)) * PER;
                let life = 1.0 - (tc - laid) / 2.4;
                if life > 0.0 {
                    if (x - 200.0).abs() < 14.0 { lit = true; }
                    for k in 0..3 { let fl = 8.0 + (t * 14.0 + x + k as f32).sin() * 3.0; let h = fl * (2.0 - k as f32 * 0.5); p.ell(x, Y + 8.0 - h / 2.0, 7.0 - k as f32 * 2.0, h / 2.0, 0.0, hex(["#ff4a10", "#ff8a30", "#ffe07a"][k]).with_alpha(life)); }
                }
                x += 10.0;
            }
            let fy = lerp(10.0, 210.0, ease(0.35, 0.95, q));
            let on = (fy - Y).abs() < 26.0 && lit;
            p.face(foe, 200.0, fy, 1.0, 0.0, on.then(|| rgba(255, 90, 30, 0.5)), Color::WHITE);
            if on { p.say("Brûlé !", 260.0, fy, Color::WHITE, 16.0); }
            p.face(sp, hx, Y, 1.0, 0.0, None, gold);
        }
        "Bouquetin" => {
            let e = ease(0.15, 0.32, q);
            let hx = lerp(60.0, 270.0, e);
            if e > 0.0 && e < 1.0 { for k in 0..5 { let y = Y - 18.0 + k as f32 * 9.0; p.line(hx - 40.0 - k as f32 * 6.0, y, hx - 30.0, y, 2.0, hex("#ffffff60")); } }
            let f = ease(0.3, 0.6, q);
            let (fx, fy) = (lerp(300.0, 520.0, f), Y - (f * PI).sin() * 70.0);
            p.face(foe, fx, fy, 1.0, f * 9.0, None, Color::WHITE);
            if q > 0.6 && q < 0.95 { p.stars(fx, fy, t); p.say("Projeté !", fx - 30.0, fy + R + 22.0, Color::WHITE, 16.0); }
            p.face(sp, hx, Y, 1.0, 0.0, None, gold);
        }
        "Chouette" => {
            let hx = 120.0;
            let e = ease(0.15, 0.6, q);
            if e > 0.0 && e < 1.0 { for k in 0..7 { let x = hx + 30.0 + e * 300.0 - k as f32 * 14.0; let s = (k as f32 - 3.0) * (8.0 + e * 22.0); p.arc(x - 30.0, Y + s * 0.2, 30.0 + s.abs() * 0.3, Color::WHITE.with_alpha(0.7 * (1.0 - e)), 2.5); } }
            let fx = lerp(300.0, 460.0, ease(0.3, 0.65, q));
            p.face(foe, fx, Y, 1.0, 0.0, None, Color::WHITE);
            p.face(sp, hx, Y, 1.0 + 0.1 * (ease(0.1, 0.3, q) * PI).sin(), 0.0, None, gold);
            if q > 0.45 && q < 0.9 { p.say("Repoussé !", fx, Y + R + 22.0, Color::WHITE, 16.0); }
        }
        "Grenouille" => {
            let hx = 100.0;
            let (out, pull) = (ease(0.15, 0.3, q), ease(0.32, 0.6, q));
            let fx = lerp(440.0, 150.0, pull);
            let tip = if pull > 0.0 { fx } else { lerp(hx, 440.0, out) };
            if out > 0.0 && q < 0.62 { let pink = hex("#ff7aa8"); p.line(hx + 16.0, Y, tip - 10.0, Y, 7.0, pink); p.ell(tip - 10.0, Y, 7.0, 7.0, 0.0, pink); }
            p.face(foe, fx, Y, 1.0, pull * 0.6, None, Color::WHITE);
            p.face(sp, hx, Y, 1.0, 0.0, None, gold);
            if q > 0.6 && q < 0.95 { p.say("Attrapé !", fx + 10.0, Y + R + 22.0, Color::WHITE, 16.0); }
        }
        _ => { // the rabbit digs under, and pops up beneath the foe
            let (down, go, up) = (ease(0.1, 0.2, q), ease(0.2, 0.6, q), ease(0.6, 0.66, q));
            let hx = lerp(80.0, 340.0, go);
            if down > 0.0 && up < 1.0 { for k in 0..6 { p.ell(lerp(80.0, hx, k as f32 / 5.0), Y + 6.0 + (t * 20.0 + k as f32).sin() * 1.5, 13.0, 8.0, 0.0, hex("#8a6a40").with_alpha(0.25 + 0.12 * k as f32)); } }
            let f = ease(0.6, 0.85, q);
            let (fx, fy) = (lerp(360.0, 470.0, f), Y - (f * PI).sin() * 45.0);
            p.face(foe, fx, fy, 1.0, f * 5.0, None, Color::WHITE);
            if q > 0.85 && q < 0.97 { p.stars(fx, fy, t); p.say("Renversé !", fx, fy + R + 22.0, Color::WHITE, 16.0); }
            if up > 0.0 && up < 1.0 { for k in 0..10 { let a = k as f32 / 10.0 * PI * 2.0; p.ell(hx + a.cos() * up * 40.0, Y + a.sin() * up * 30.0, 4.0, 4.0, 0.0, hex("#a08050")); } }
            if down < 1.0 || up > 0.0 { p.face(sp, hx, Y, if up > 0.0 { up } else { 1.0 - down }, 0.0, None, gold); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mots() {
        assert_eq!((fr(0.8, 1), fr(47.25, 0), fr(1.2857, 1), fr(1.25, 2)), ("0,8".into(), "47".into(), "1,3".into(), "1,25".into()));
        assert_eq!((au("la Grelotte"), au("le Sablazar"), au("Tohubourg")), ("à la Grelotte".into(), "au Sablazar".into(), "à Tohubourg".into()));
        assert_eq!(cap(&au("le Sablazar")), "Au Sablazar");
        assert_eq!(split("Harpon (glaçant) : le tireur"), ("Harpon (glaçant)", "le tireur"));
    }
}
