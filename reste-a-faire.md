# Tohu-Bohu : ce qui reste à faire

La liste courte, tirée de `journal-todo.md` après le ménage du 02/12. Le détail et l'historique sont dans le journal.

**Priorité (01/12)** : le visuel du monde d'abord, les questions de gameplay attendent.

## Rendu et ambiance

1. Idées Outcast (04/12) : la musique est faite (`musique.js`, 5 thèmes, calme et combat), le vent par région aussi (`sons.js`). Le survol pendant le 3 2 1 est fait (05/12, la plongée de l'intro). Reste le nom de la région qui glisse à l'entrée. Repères géants et portails : en attente de réponse.

## Histoire

0. ✅ 09/12 : le dieu Tohu-Bohu remplace la fontaine du vœu (JS et Rust) : il s'ennuie, on se bat pour le faire rire, il lève le pouce pour les gagnants.

## Héros

2. Membres percés ou écrasés qui pendent, inertes (laissé de côté, 03/12).
3. Personnalités et expressions par personnage (peur, sadisme, joie, fierté), et où les montrer : cartes ou en jeu.
4. Bras et armes à la 1re personne plus détaillés (06/12) : les pattes sont cuites en images, leur détail ne coûte plus rien en jeu, seulement à la cuisson.

## Essence

3. Idée 08/12, à réfléchir : remplacer l'essence (une âme, ton trop sérieux) par un trophée drôle : un totem à l'effigie du mort ou son objet préféré en doudou (carotte du lapin, mouche de la grenouille…). Suite : chaque trophée ramassé compte comme une ressource à côté de son perso au tableau (qui tue qui se voit) ; un kill paie plus quand la victime est rarement tuée (un joueur fort vaut plus, un débutant peu) ; titres « Tueur de lapins »…
4. Une essence par couleur, comptée comme une ressource.
5. Paliers d'arme payés en essence, plus un pouvoir secondaire ; l'essence dépensée sort du score.
6. Petits restes : une lueur au sol sous l'essence ; un corps tombé hors du socle garde sa flamme à la hauteur du socle.

## Plaisir et rejouabilité

- Armes secondaires à l'essai (05/12, touche R) : la poupée vaudou de Pinpin et l'écureuil enragé de Croacroa suivent le même schéma : des cris, toutes les parties touchées, des dégâts visibles jusque sur les avant-bras à la 1re personne. Disponibles dès le début ; d'autres armes et pouvoirs viendront aux niveaux supérieurs. Depuis le 05/12, les 6 autres persos ont aussi leur pouvoir ⭐ (dentier, bébés manchots, cactus câlin, broche, avalanche de fromages, art contemporain ; détails dans le journal). Il reste à valider le visuel de tous, puis à équilibrer. `ESSAI_R` est temporaire : à remettre à null.
- Analyse du 05/12 dans `journal-todo.md` : progression horizontale qui change le jeu (maîtrise par espèce, variantes de sort, défis), chronique des moments forts au récap, bots « Auto », gestes ; premier lot à choisir.

## Gameplay

- Rééquilibrer (duels du banc Équilibre) depuis que bras et jambes ont 20 % de la vie au lieu de 35 % (10/12 : un membre ne tombait presque jamais).

7. Centre neutre avec ses propres appâts et avantages.
8. Rebonds sur certains matériaux de chaque région.
9. Réflexes lents : pouvoir gagner par le monde ou par un style de jeu.
10. Équilibrage : recette 2 (05/12 soir), avec les 8 R : les 8 espèces entre 42 et 59 % en duel (un R prend à un Petit la part qu'il prend à un Moyen, B-025 ; arme du Bouquetin −10 %, du Manchot +8 %) et la Montagne à 8 parties sur 24 (B-006 ✅) ; restent des contres adoucis le 05/12 : Grenouille > Chouette 95 → 71 %, mais trois paires restent au-dessus de 80 % (Morse > Bouquetin 90 %, B-015). Avant : les monuments faisaient encore ≈ 63 % des points avec la tenue à 60 s, la prise à 1 point les ramène à ≈ 54 % et la Montagne à 10 parties sur 24 (B-006, B-007) ; one-shot à la tête du morse, morse bot qui démembre de loin, précision des bots.
11. « Décapité ! » : depuis le 03/12, seul décapité tranche la tête (volatilisé et statue ont leur carte). Reste à voir si le coup final à la tête doit toujours décapiter.
12. Vie du monde utile : les créatures volantes ont un rôle (utiles, nuisibles ou drôles).
13. D'autres idées de monde, encore à trouver.
14. Perf machine modeste (recette 2, 05/12 soir : vraie partie 10 ms, aucune image > 50 ms même sous CPU ×4, mémoire stable ; la scène des mourants 20–22 ms machine chargée) : sous CPU ×4 la partie est limitée par le processeur (décor figé : 17,8 → 17,3 ms, le reste est la vie du monde, B-011) ; le lissage de `kit.js` (bêtes, végétation : 3,6 s du chargement) pourrait passer aux Web Workers comme les monstres (−1 s, 05/12) ; la scène des 4 mourants pile au budget (B-014). La recette se rejoue d'un clic : `?debug`, banc 8.
15. Zones à risque : les bots ne fuient pas l'annonce et ne contournent pas une crue. À revoir si ça se voit en partie.
16. Mutateurs de room : une case par mutateur dans la room, au choix du joueur ; choisir lesquels dans la liste du journal.

## Grands chantiers

17. Réseau : tout passe depuis le 02/12 (positions, tirs, morts, membres, points, monuments, essences, actions E, orbe et monstre, cœurs, bonus), testable sur une machine avec `?lag=100&gigue=20&perte=2`. Première partie à deux faite le 03/12 (deux onglets) : un seul bug, le point d'un membre, corrigé. La suite se découvre en jouant, avec les rapports « Envoyer à l'hôte » et le « Diagnostic auto » (coché dans la room, lu dans `?debug` → « Parties »). Notre TURN seulement si un joueur passe en relais.
18. Changer de techno (Godot ou Rust) : décider d'abord navigateur ou téléchargement, puis un POC.
19. Passe son faite le 04/12 (`sons.js`, banc 7 Son), 2e passe le jour même : niveaux mesurés, 5 bus, panneau ♪ des volumes (`volumes.js`). Cris des héros refaits en cartoon le 04/12 (Fenfen et Pinpin gardés). Reste à l'écouter en vraie partie ; les bruitages VSCO ne sont compensés que par la table `NIV`. Pas encore de son : les membres qui touchent le sol, les bêtes qui fuient (sauf l'envol des oiseaux), le monstre qui bouge. Jamais ElevenLabs.

## Performance

20. Le pire cas est la fontaine, à 7,3 ms et 1250 draw calls. La campagne basse est passée à 4–8,5 ms sans le miroir (03/12). Restent les bêtes (1,8 ms), le mode léger CPU (fait le 06/12, −16 % ; reste l'envoi des ~800 draw calls, 64 % du CPU), et les pattes à la 1re personne (cuites en images le 06/12 : −9,7 ms sur le portable ; restent raymarchés le bras perdu, pendant, fondu). Les morts durent 6,5 s depuis le 03/12 (8 mourantes : 17–21 ms) : un corps couché coûte plus longtemps (figer le corps immobile dans le jeu, comme le POC). Mourants sur le portable (06/12) : une boule par partie comme le POC, Combat 45,4 → 40,8 ms, il ne reste que 1 à 3 ms ; le folioscope de maillages (chaque mort précalculée en suite de maillages) reste noté, gain faible. Poupée du HUD redessinée seulement quand elle change : moyenne du portable 30,6 → 29,5 ms. Décor (07/12) : éparpillé, ni pixels ni triangles ni matériau ; prochaines mesures : répartition CPU / GPU, flou des panneaux de l'interface.
    Occultation précalculée par case, pour plus tard (02/12) : borne mesurée −1 à −3 ms, réaliste 1–2 ms en ville. Les autres pistes des gros jeux sont rayées (moins de matériaux, ombres en cache, imposteurs, HLOD).
21. Pistes à petite perte : ombres en demi-résolution, rendu réduit puis agrandi.
22. Portable Linux AMD (06/12) : le jeu charge (≈ 90 s au 1er lancement, 30 s ensuite) mais saccade (médiane 30 img/s, à-coups 100–800 ms). Pistes : compiler les 8 programmes mourants pendant la room (−35 s au 1er lancement, mais des gels de 4 s dans la room), trouver d'où viennent les à-coups.

23. Idée 07/12 : vue spectateur (suivre n'importe quel perso, vue du dessus à la Counter-Strike), après un abandon ou choisie dès la room ; un fantôme qui interagit de façon amusante, à réfléchir.

24. Idée 07/12 : parler au micro en jeu (voix par les connexions WebRTC déjà ouvertes ; équipe ou tous, voix à distance dans le monde, appuyer pour parler).

## Publication

25. Le jeu est jouable en ligne sur https://illyr.github.io/tohu-bohu/ ; chaque envoi sur `main` le met à jour (07/12).
26. Conversion complète en Rust (Bevy) pour Steam, dans `rust/` (07/12) : lot 0 fait (shaders), lot 1 (le monde) fini, régions grises comprises (09/12) ; lot 2 (les héros) commencé le 08/12 : le shader tourne, les poses, les blessures, les morts, les essences les ombres et les pattes à la 1re personne aussi ; lot 2 fini le 08/12, les héros un tiers moins chers par pixel qu'en JS sur le portable. Lot 3 (le jeu) commencé le 08/12 : on marche dans le monde comme en JS (3a), incarné dans une espèce avec ses pattes (3b), avec les 8 bots qui chassent, tournent autour et fuient comme en JS (3c), les tirs qui partent et volent comme en JS (3d1), et les coups qui blessent, arrachent et tuent les bots comme en JS, puis renaissance (3d2), les effets : membres qui volent, étincelles, sang, glace, flaques, essences (3d3), et le marcheur blessé : coups, bords rouges, recul, boiterie, caméra de mort, renaissance, K suicide (3d2b), les points et les monuments : membres, mises à mort et exploits, essences payées à l'ennemi, 4 anneaux à prendre, bonus de terrain, renaissance au monument ou en exil, bots qui vont aux anneaux (3e1), bonus et cœurs faits (3e2), l'orbe et les 4 monstres qui se réveillent et frappent (3e3), les dangers : morts par poussée, rafales, glaçons, vagues, les 5 zones de danger (3e4), les 3 niveaux des bots (3e5), les bruitages (3f1), la musique des régions (3f2), les sorts E et le mirage (3g1), les 8 armes R (3g2), le bouclier M et les étoiles d'étourdissement (3g3) ; lot 4 (l'interface) commencé le 08/12 : le HUD de base (4a : carte du marcheur, réticule, classement, fil des morts, annonces) les cartes (4b : monde, proche, grande carte M), le haut, les cartes d'exploit et la poupée (4c), la salle, « 3 2 1 Go ! », le mode au temps avec mort subite et le récapitulatif (4d, solo), les cinématiques (4e : intro qui raconte à la première partie, courte ensuite, fête de fin) ; le livre des règles, les fiches, l'aide et l'abandon (4f, 09/12) ; la lunette du morse, le cercle du tir en cloche, les titres, « Son et texte » N et Debug P (4g, 09/12) : lot 4 fini. Ponts de corde coupés (09/12 ; rafales et lave déjà là, herses : debug seulement). Vue V, moignons à l'œil, chute dans un trou après un saut (09/12). Teinte par membre de la poupée, zones de danger remises entre deux parties (09/12). Le bot camouflé reste opaque comme en JS (son `ghost()` ne touche que les anciens maillages, cachés). Solo fini le 09/12 (fête complète : terrain des gagnants, plaintes, voix en syllabes). Lot 6 (réseau, sans Steam) commencé le 09/12 : `bevy_replicon` + iroh, POC `rust/reseau-poc/` concluant (code de 5 lettres, direct, relais si l'UDP est coupé) ; 6a la salle en réseau faite le 09/12 (room, rejoindre, prénoms, tour des animaux, départs, exclusion, ping) ; 6b la partie en réseau faite le 09/12 (positions, pantins, tirs, morts, membres, points) ; 6c fait le 09/12 (coups/sorts/armes R chez le propriétaire, bouclier et étourdi, règles, zones, orbe, monstres, bonus et abandon de l'hôte). Reste : une vraie partie à plusieurs pour sentir le jeu en ligne. Bascule tout en Rust (09/12) : livre des règles et 8 fiches dessinés en Rust (fini les photos des pages JS), banc d'équilibre en Rust (`TOHU_EQUILIBRE=n`, sans fenêtre) ; générateur du monde en Rust (09/12 soir) identique au JS maillage par maillage, lissage, regroupement et AO compris ; `TOHU_FABRIQUE` écrit `monde.bin` et `marche.json`, le jeu Rust tourne dessus ; tout `assets/` est maintenant écrit par le Rust (`TOHU_FABRIQUE`, 09/12 nuit : monde, marche, dangers, monstres, dieu, tables, musique, HUD et ses PNG, espèces, armes R, bonus, shaders des héros) ; équilibre dans le bruit du JS (n=20, seule Fennec–Chouette à part) ; **JS supprimé le 09/12** (tag `js-final`, servi par Pages). À l'envoi de fin : pousser aussi le tag `js-final` et le commit `0e2f7aa`, sinon le workflow Pages échoue et le dieu, puis la suppression du JS. Plan dans `rust/README.md`.
