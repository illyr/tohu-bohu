# Tohu-Bohu

Jeu de combat d'animaux dans le navigateur, en Three.js. Huit espèces (morse, manchot, fennec, varan, bouquetin, chouette,
grenouille, lapin) se battent sur une carte à quatre territoires autour d'un centre neutre. On prend les monuments, on démembre, on évite les zones à risque (éboulement, avalanche, crues, pont qui s'effondre),
et la partie se gagne aux points (la première équipe à 100, 20 min au plus par défaut) ou au temps (5 à 60 min, réglé dans la room ; égalité → mort subite). Le barème suit le nombre de joueurs.

## Jouer en ligne

https://illyr.github.io/tohu-bohu/ : rien à installer, il suffit d'un navigateur récent (Chrome conseillé) et d'Internet. « Copier le lien » dans la room donne l'adresse à envoyer aux autres joueurs.

Chaque envoi sur `main` publie une nouvelle version (le workflow `.github/workflows/pages.yml` lance `scripts/pages.py`). Chaque module est tagué `?v=<commit>`, donc un navigateur ne mélange jamais deux versions. `src/version.js` porte ce numéro, et l'hôte refuse un invité qui n'a pas le même : l'invité voit « L'hôte a une autre version du jeu… rechargez la page tous les deux ». En local, la version est `dev`.

## Lancer en local

```sh
npm start
```

puis ouvrir http://localhost:8000/ (la même adresse qu'en ligne, sans `maquettes/`) : un seul chargement, puis la room (le point d'entrée).
`npm start` lance `scripts/serveur.py` (sans cache, file d'attente profonde) : un autre serveur sert des modules périmés.
Three.js vient d'un CDN : il faut Internet, rien à installer.

## Pages

- `index.html` (à la racine : `http://localhost:8000/`, `?room=CODE`, `?debug`) : tout le jeu dans une page. Le chargement, puis la room par-dessus le monde (`accueil.js` : PeerJS, choix des espèces, bots, fiches, grande carte et sa légende, page « Règles du jeu » de `regles.js`, aussi en partie par I ou le livre), Jouer, l'intro « Le vœu de la fontaine » (`cine.js` : longue à la 1re partie, le titre seul ensuite, Espace la passe ; `?intro=0` la coupe), 3 2 1, la partie, la cérémonie de fin (ralenti, le vœu des gagnants exaucé), le résumé (trophées, courbe des équipes), puis « Retour à la room » ou « Revanche » (l'hôte). `?room=CODE` rejoint une room ; `?debug` : le jeu seul, dans le studio hors carte avec les mannequins, le menu de dégâts, le panneau de perf et la table des rapports reçus. En partie, P ouvre les mesures et « Envoyer à l'hôte » (machine, perf, console en JSON, `rapports.js`). Case « Diagnostic auto » dans la room : chaque machine envoie ses mesures à l'hôte toutes les 10 s, gardées par partie dans IndexedDB, table « Parties » et JSON dans `?debug`. Prénom demandé dans la room (« alias … » sous l'animal) ; chaque machine garde ses parties par prénom, « Mes stats » dans la room. La base est versionnée : monter `VERSION` dans `maquettes/rapports.js` quand les règles ou les points changent, les stats repartent de zéro. `maquettes/monde.html` et `maquettes/room.html`, les anciennes adresses, y redirigent.
- `maquettes/fiche.html`, `maquettes/grande-carte.html` : la fiche d'une espèce et la carte du monde, seules (les mêmes que dans la room).
- `poc/` : les essais (héros en courbes `joueurs.html`, bestioles, voxel, ambiance).

## Code

- `maquettes/vignette.js` : le monde, les joueurs, les bots, le HUD ; `kit.js` : les modèles du décor ; `heros.js` + `poc/corps.js` : les héros lisses. `musique.js` : la musique jouée sur place, un thème par région en deux couches, calme et combat (les 5 régions, chacune son identité ; le curseur Musique du panneau ♪ la règle), sur de vrais instruments enregistrés : `sons/musique/`, tirés de VSCO 2 CE (CC0). `sons.js` : les bruitages (tirs, impacts, cris, morts, pas par sol et par taille, sorts, bonus, tremplins, monstres, dangers, partie, bêtes du monde, vent et ambiance par région), placés dans le monde autour de la caméra. Ils passent par 5 bus (voix, effets, bêtes du monde, ambiance, interface) ; `volumes.js` : le bouton ♪ (au-dessus de H) ouvre le panneau des volumes, une ligne par section, enregistré sur la machine. Fichiers dans `sons/bruits/` : freesound en CC0 (auteurs dans `sons/bruits/credits.json`) et les bruitages de VSCO 2 CE (CC0).
- `src/net.js` : la room en pair-à-pair, le canal « etat » sans renvoi et le simulateur de mauvais réseau (`?lag=100&gigue=20&perte=2` sur la page d'un joueur) ; `src/etat.js` : les positions en binaire (10 octets par corps) ; `src/chargement.js` : l'écran de chargement.
- `test/` : `npm test` (node --test).
- `journal-todo.md` : les choses à faire et les idées.
- `perf-game.md` : tout ce qu'on a appris sur la perf (shaders, raymarching, three.js, chargement, calibration, outils), à reprendre pour un prochain jeu.
- `mode-debug.md` : le mode debug rangé en bancs (construit le 03/12) ; `charte.md` : la charte visuelle, de jeu et d'écriture.
- `maquettes/bancs.js` : la barre des bancs de `?debug` (1 Jeu, 2 Visuel avec le studio et les loupes, 3 Perf, 4 Réseau, 5 Textes, 6 Équilibre avec ses 4 arènes de duels de bots, 7 Son pour écouter la musique couche par couche et voix par voix, et tous les bruitages dans un tableau, Charte) ; `src/style.js` : le lint d'écriture de la charte, lancé par le banc 5 et `npm test`.

## Licence

Le code et les créations du jeu sont sous [PolyForm Noncommercial 1.0.0](LICENSE.md) : libre de les lire, les modifier, les partager et y jouer, mais pas d'en faire un usage commercial.
Ce qui vient d'ailleurs garde sa propre licence :
- les bruitages de freesound (CC0, auteurs dans `maquettes/sons/bruits/credits.json`) et les sons et instruments de VSCO 2 CE (CC0) ;
- les polices Fredoka, Lilita One et Shantell Sans (SIL Open Font License) ;
- Three.js (MIT), chargé depuis un CDN.
