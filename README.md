# Tohu-Bohu

Jeu de combat d'animaux, en Rust (Bevy). Huit espèces (morse, manchot, fennec, varan, bouquetin, chouette,
grenouille, lapin) se battent sur une carte à quatre territoires autour d'un centre neutre. On prend les monuments, on démembre, on évite les zones à risque (éboulement, avalanche, crues, pont qui s'effondre),
et la partie se gagne aux points (la première équipe à 100, 20 min au plus par défaut) ou au temps (5 à 60 min, réglé dans la room ; égalité → mort subite). Le barème suit le nombre de joueurs.

## Jouer

Le jeu est en Rust (moteur Bevy), dans `rust/` : voir `rust/README.md` pour le lancer (`cd rust && cargo run --release -p tohu`).

La version JavaScript d'origine (Three.js, dans le navigateur) a été supprimée le 09/12. Son dernier état est le tag `js-final`, et https://illyr.github.io/tohu-bohu/ continue de la servir : le workflow `.github/workflows/pages.yml` construit ce tag, quoi qu'on envoie sur `main`. Une version web du Rust sera un lot à part.

## Documents

- `journal-todo.md` : les choses à faire et les idées ; `reste-a-faire.md` : la liste courte.
- `perf-game.md` : tout ce qu'on a appris sur la perf, à reprendre pour un prochain jeu.
- `charte.md` : la charte visuelle, de jeu et d'écriture.
- Historique du jeu JS (les fichiers qu'ils citent sont dans `js-final`) : `mode-debug.md`, `plan-de-test.md`, `bugs.md`, `voix.md`.

## Licence

Le code et les créations du jeu sont sous [PolyForm Noncommercial 1.0.0](LICENSE.md) : libre de les lire, les modifier, les partager et y jouer, mais pas d'en faire un usage commercial.
Ce qui vient d'ailleurs garde sa propre licence :
- les bruitages de freesound (CC0, auteurs dans `rust/tohu/assets/sons/bruits/credits.json`) et les sons et instruments de VSCO 2 CE (CC0) ;
- les polices Fredoka, Lilita One et Shantell Sans (SIL Open Font License) ;
- les bibliothèques Rust, chacune sous sa licence (voir `rust/Cargo.lock`).
