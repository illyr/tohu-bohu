// The news told by watching the game (vignette.js announce()'s callers): a team wins, an essence walked on by the walker, the walker
// takes the orb, a monster about to strike a region (the seconds counted, « Tu es dedans » to who stands there) then striking;
// and the kills' list's other lines (note()): a monument taken (the flag, +1), a monster woken (the orb); their cards too (carteMonde()), and the orb's coming out.
// The ones answering a key (the map recharging, no one in sight) and the boons are told where they happen (hud::annonce, hud::don).
use bevy::prelude::*;
use super::{annonce, carte, ligne, Carte, Cartes, Ligne, Mot, Rieur, Sorte, GOLD};
use crate::{marche::{sol::Sol, Moi}, monstres::{Monstres, Orbe}, regles::{Pour, Ramassee, Regles, ZONES}};

#[derive(Default)]
pub(super) struct Avant { fin: bool, compte: i32, frappe: bool, orbe: bool, owners: Vec<Option<usize>>, fureur: bool, attend: bool }

fn majuscule(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }

#[allow(clippy::too_many_arguments)]
pub(super) fn tenir(me: Res<Moi>, c: Res<Cartes>, sol: Res<Sol>, regles: Option<Res<Regles>>, mo: Option<Res<Monstres>>, mut prises: MessageReader<Ramassee>, mut a: Local<Avant>) {
    let moi = me.corps.map(|m| m.sp);
    if let Some(r) = &regles {
        let fin = r.fin.is_some();
        if fin && !a.fin && let Some(sp) = r.final_ {
            let big = if moi.is_some_and(|m| ZONES[m] == ZONES[sp]) { "Ton équipe gagne la partie !".to_string() } else { format!("L'équipe {} gagne la partie !", c.equipe(sp).0) };
            annonce(big, format!("{} points", r.team(ZONES[sp])), &c.especes[sp].hue);
        }
        a.fin = fin;
        for (i, m) in r.anneaux.iter().enumerate() {
            let Some(&was) = a.owners.get(i) else { continue };
            let Some(o) = m.owner.filter(|&o| was != Some(o)) else { continue };
            ligne(Ligne { qui: Some(o), how: "drapeau".into(), victime: None, mort: 0, lieu: m.name.clone(), em: format!("+{}", Pour::Take.pts()) });
            let (toi, nom) = (moi == Some(o), m.name.strip_prefix('L').map_or(m.name.clone(), |r| format!("l{r}")));
            let ou = c.regions.get(&m.zone).map_or("", |r| r.1.as_str());
            let a_qui = if toi { "à ton équipe : chez toi ×1,25".to_string() } else if moi.is_some_and(|s| c.especes[s].home == c.especes[o].home) { "à ton équipe".into() } else { format!("à l'équipe {}", c.equipe(o).0) };
            let repris = was.map_or(String::new(), |w| format!(" (repris à {})", if moi == Some(w) { "Toi" } else { c.especes[w].nick.as_str() }));
            carte(Carte { sorte: Sorte::Monde, rieur: Rieur::Rire(o), hue: None, titre: format!("{} {} {nom} !", if toi { "Tu" } else { c.especes[o].nick.as_str() }, if toi { "prends" } else { "prend" }),
                plus: vec![], dit: vec![Mot::Lieu(m.zone.clone()), Mot::T(format!(" {} {a_qui}{repris}", if ou.starts_with("les ") { "sont" } else { "est" }))], em: String::new(), victime: None, pres: true });
        }
        a.owners = r.anneaux.iter().map(|m| m.owner).collect();
        for p in prises.read().filter(|p| Some(p.par) == moi) {
            let (foe, nick) = (ZONES[p.par] != ZONES[p.de], &c.especes[p.de].nick);
            if foe { annonce(format!("Essence ramassée · +{}", r.valeur[p.de]), format!("celle de {nick}"), GOLD); } else { annonce("Essence sauvée", format!("celle de {nick} : l'ennemi ne l'aura pas"), GOLD); }
        }
    }
    let Some(mo) = mo else { return };
    let porte = matches!(mo.orbe, Orbe::Portee(sp) if Some(sp) == moi);
    if porte && !a.orbe && let (Some(m), Some(r)) = (moi, &regles) {
        let mien = r.anneaux.iter().any(|x| x.owner.is_some_and(|o| ZONES[o] == ZONES[m]));
        annonce("Tu portes l'orbe !", if mien { "Va dans un anneau à toi" } else { "Prends d'abord un monument" }, "#d8b4ff");
    }
    a.orbe = porte;
    let attend = matches!(mo.orbe, Orbe::Attend(_));
    if a.attend && mo.orbe == Orbe::Libre {
        carte(Carte { sorte: Sorte::Monde, rieur: Rieur::Img("how-orbe"), hue: Some("#b98aff"), titre: "Tohu-Bohu a perdu sa bille !".into(), plus: vec![], dit: vec![Mot::T("L'orbe roule près de lui : porte-la dans un anneau à toi pour réveiller un de ses monstres".into())], em: String::new(), victime: None, pres: true });
    }
    a.attend = attend;
    let Some(f) = &mo.fureur else { (a.compte, a.frappe, a.fureur) = (0, false, false); return };
    let nom = c.monstres.get(&mo.betes[f.bete].zone).map_or("le monstre", |s| s.as_str());
    if !a.fureur {
        ligne(Ligne { qui: Some(f.par), how: "orbe".into(), victime: None, mort: 0, lieu: nom.into(), em: String::new() });
        let toi = moi == Some(f.par);
        carte(Carte { sorte: Sorte::Monde, rieur: Rieur::Rire(f.par), hue: None, titre: format!("{} {} {nom} !", if toi { "Tu" } else { c.especes[f.par].nick.as_str() }, if toi { "réveilles" } else { "réveille" }),
            plus: vec![], dit: vec![Mot::T(format!("Il frappe {} dans {} s : fuis !", c.regions.get(&f.zone).map_or(f.zone.as_str(), |r| r.1.as_str()), (-f.t).ceil() as i32))], em: String::new(), victime: None, pres: true });
    }
    a.fureur = true;
    let qui = majuscule(nom);
    let ou = c.regions.get(&f.zone).map_or(f.zone.as_str(), |r| r.1.as_str());
    if f.t < 0.0 {
        let n = (-f.t).ceil() as i32;
        if n != a.compte { annonce(format!("{qui} frappe {ou} dans {n} s"), if sol.zone(me.x, me.z) == Some(f.zone.as_str()) && Some(f.par) != moi { "Tu es dedans : fuis ou creuse !" } else { "" }, "#ff7a5a"); }
        a.compte = n;
    } else if !a.frappe { annonce(format!("{qui} frappe {ou} !"), "", "#ff7a5a"); }
    a.frappe = f.t >= 0.0;
}
