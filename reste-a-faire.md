# Tohu-Bohu : ce qui reste à faire

La liste courte, tirée de `journal-todo.md` après le ménage du 02/12. Le détail et l'historique sont dans le journal.

**Priorité (01/12)** : le visuel du monde d'abord, les questions de gameplay attendent.

## Rendu et ambiance

1. Idées Outcast (04/12) : la musique est faite (`musique.js`, 5 thèmes, calme et combat), le vent par région aussi (`sons.js`). Le survol pendant le 3 2 1 est fait (05/12, la plongée de l'intro). Reste le nom de la région qui glisse à l'entrée. Repères géants et portails : en attente de réponse.

## Héros

2. Membres percés ou écrasés qui pendent, inertes (laissé de côté, 03/12).
3. Personnalités et expressions par personnage (peur, sadisme, joie, fierté), et où les montrer : cartes ou en jeu.
4. Bras et armes à la 1re personne plus détaillés (06/12) : les pattes sont cuites en images, leur détail ne coûte plus rien en jeu, seulement à la cuisson.

## Essence

4. Une essence par couleur, comptée comme une ressource.
5. Paliers d'arme payés en essence, plus un pouvoir secondaire ; l'essence dépensée sort du score.
6. Petits restes : une lueur au sol sous l'essence ; un corps tombé hors du socle garde sa flamme à la hauteur du socle.

## Plaisir et rejouabilité

- Armes secondaires à l'essai (05/12, touche R) : la poupée vaudou de Pinpin et l'écureuil enragé de Croacroa suivent le même schéma : des cris, toutes les parties touchées, des dégâts visibles jusque sur les avant-bras à la 1re personne. Disponibles dès le début ; d'autres armes et pouvoirs viendront aux niveaux supérieurs. Depuis le 05/12, les 6 autres persos ont aussi leur pouvoir ⭐ (dentier, bébés manchots, cactus câlin, broche, avalanche de fromages, art contemporain ; détails dans le journal). Il reste à valider le visuel de tous, puis à équilibrer. `ESSAI_R` est temporaire : à remettre à null.
- Analyse du 05/12 dans `journal-todo.md` : progression horizontale qui change le jeu (maîtrise par espèce, variantes de sort, défis), chronique des moments forts au récap, bots « Auto », gestes ; premier lot à choisir.

## Gameplay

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
