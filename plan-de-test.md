# Tohu-Bohu : plan de la grande recette (05/12)

Ta demande : « tester tout le jeu (phase de test / optimisation / recherche de bugs) ; étape 1 un plan, une méthode ; étape 2 tu testes et tu notes les bugs ; étape 3 tu enchaînes et corriges ; en même temps tu apprends à chaque étape (rétrospective) ; que faudrait-il améliorer dans le debug panel ».

## Recette 3 : le jeu en Rust (10/12)

Ta demande : « un recettage du jeu en Rust : tu testes le jeu, les effets visuels, les sons, les morts des personnages… » ; signalé d'avance : des saccades à l'arrivée des animations de mort, et les bras à la 1re personne (lancer, perfs).

Même méthode (question, oracle écrit avant, test, relevé dans `bugs.md` à partir de B-028, correction, rétro). Outils : les captures `TOHU_CAPTURE` (+ `TOHU_JEU`, `TOHU_SALLE`, `TOHU_K`, `TOHU_R`, `TOHU_TIRE`, `TOHU_PRES`, `TOHU_MOIGNON`…), et, depuis le 10/12, la ligne `saccade à t s : n ms` que le mode capture écrit pour chaque image de plus de 50 ms.

| # | Campagne | La question | Oracle |
|---|---|---|---|
| G | **Gels** | l'image se fige-t-elle en partie ? | aucune image > 50 ms en partie après la salle (mort, 1re apparition d'une espèce, R, E, film) |
| P | **Parcours** | salle → film → 3 2 1 → partie → fin → récap → revanche tiennent ? | chaque écran vient, 0 panique, 0 `ERROR` au journal |
| C | **Combat et blessures** | chaque tir blesse et se voit ? | trous, entailles, brûlures, épingles, membres coupés visibles sur les bots |
| D | **Morts** | les 13 morts se jouent ? | chaque `TOHU_K=1…13` : la bonne mort, le corps, la flaque, l'essence, la caméra de mort |
| A | **Pouvoirs** | les 8 E, les 8 R et le M marchent ? | chaque effet visible, ses cartes, ses points |
| S | **Son** | chaque événement a son son ? | aucun son demandé absent de la table, aucun fichier manquant au journal |
| V | **Visuel** | chaque région rend comme prévu ? | captures des 5 régions, de la carte, du HUD relues |

Résultats (10/12) :
- **G** : les gels de 0,1 à 0,4 s à la 1re mort, à la 1re apparition d'une espèce, au 1er coup reçu et au « 1 » du compte à rebours venaient tous de macOS, qui compile un pipeline à la première image qui le dessine (B-029…B-031). Tout se compile maintenant derrière la salle, en un gel de ≈ 3 s au lancement (B-032). Vrai parcours (salle → film → partie de 50 s, tir tenu) : une seule image à 50 ms. En lancement direct (`TOHU_JEU=1`, sans salle), la 1re mort coûte encore 50 à 100 ms : des pipelines du décor que la salle aurait déjà vus.
- **S** : chaque nom de son demandé par le code, littéral ou construit (`tir.*`, `sol.*`, `touche.*`, `mort.*`, `sort.*`, `cri.*`, `pas.*`, `monstre.*`), est dans `sons.json` ; chaque fichier existe (test `table_complete`).
- **D** : les 13 morts (`TOHU_K=1…13`) se jouent sans erreur. Ton propre corps manquait à la caméra de mort (B-033, bloquant) : corrigé, chaque mort montre son corps, sa flaque et ses effets ; la statue de glace disparaît après 1,8 s, comme en JS.
- **A** : les 8 espèces lancent leur E et leur R près d'un bot (`TOHU_E=1 TOHU_R=1 TOHU_PRES`) sans erreur ; chaque sort et chaque arme se voient : Glaçon, Piment, Ressort électrocuté, Hypnose, Gonfle, Chapeau, harpon, cactus, broche, fromages. Les mesures de saccades de cette passe ne valent rien : la machine était chargée par trois JVM (charge moyenne 60), et même un Fennec sans pouvoir y saccadait.
- **C** : les blessures des bots (B-028) se voient depuis le 10/12 ; un vrai combat montre « Brisé ! », « Démembré ! », « trou béant » et les essences.

## Recette 2 : « prêt à jouer » (05/12 soir)

Ta demande : « stabiliser le jeu en vue de le rendre accessible pour y jouer ; une phase de recette pour tester le jeu (en réseau), avec équilibrage et optimisation perf ; le jeu est jouable et prêt à la fin ; s'il y a des bugs tu les corriges ».

Même méthode que la 1re recette (question, oracle écrit avant, test, relevé dans `bugs.md`, tri, correction, rétro), mais la question change : **une bande d'amis peut-elle lancer une partie à plusieurs et la finir sans souci ?** Le réseau passe donc avant tout le reste.

**Critère de sortie (le jeu est « prêt »)** : aucun bug B ni M ouvert ; une partie complète à 2 puis à 4 humains donne les mêmes scores, morts et monuments sur chaque machine, aussi en mauvais réseau ; pire scène ≤ 16,7 ms sur ce Mac et aucune image > 50 ms en partie ; chaque espèce et chaque équipe dans son oracle d'équilibre ; `ESSAI_R` remis à `null` ; toute la recette verte.

| # | Phase | La question | Oracle | Outil |
|---|---|---|---|---|
| R0 | **État des lieux** | d'où on part ? | `npm test` vert, toute la recette (debug + room) relancée, les écarts notés | `recette.mjs tout` |
| R1 | **Réseau à 2** | une partie complète à deux tient-elle ? | 2 onglets (hôte + invité) + 6 bots, partie « au temps » courte : tableaux identiques à ±1 image (au plus 1 point d'écart, rattrapé en 3 s), mêmes monuments, même récap, retour en room des deux côtés, 2e partie sans recharger ; 0 erreur | `reseau.mjs` étendu |
| R2 | **Mauvais réseau** | et avec un invité loin ? | idem avec `?lag=150&gigue=30&perte=3` chez l'invité ; le jeu reste jouable (l'invité voit les autres bouger sans à-coups > 300 ms, ses tirs comptent) | `reseau.mjs '&lag=…'` |
| R3 | **Les actions en réseau** | chaque action de l'invité arrive-t-elle chez les autres ? | l'invité joue E, R, M, un bonus, un monument, une essence, une mort : chacun vu et compté pareil chez l'hôte | script piloté côté invité |
| R4 | **Arrivées et départs** | un départ casse-t-il la partie ? | un invité part en cours : l'hôte et les autres continuent, son animal passe bot ou disparaît proprement ; l'hôte part : les invités ont un message clair et reviennent en room ; un invité recharge la page : il peut revenir | `reseau.mjs` + fermetures |
| R5 | **Réseau à 4** | et à quatre humains ? | 4 onglets + 4 bots, partie courte : scores identiques partout ; l'hôte garde ≤ 16,7 ms de médiane ; débit par invité noté | `reseau4.mjs` |
| R6 | **Équilibre** | personne ne gagne d'office ? | duels 43–63 % par espèce (contres voulus ≤ 80 %) ; parties à 8 bots : chaque espèce 8–18 % des points de combat, aucune équipe > 50 % des victoires (B-006) ; R à 20 s de recharge, ses dégâts ne dépassent pas ceux d'un tir sur la même durée ; Facile < Normal < Difficile | banc 6, `equilibre.parties` |
| R7 | **Perf** | ça tourne sur une machine modeste ? | pire scène ≤ 16,7 ms (B-014, les mourants) ; aucune image > 50 ms en partie, CPU ×4 compris ; mémoire stable sur 20 min | `perf.*`, `profil.mjs` |
| R8 | **Endurance et sortie** | ça tient une soirée ? | 3 parties de suite sans recharger, dont une de 20 min, 0 erreur ; `ESSAI_R = null` ; toute la recette verte | `recette.mjs tout` |

### Résultats (05/12)

- **R0** : `npm test` vert. Le banc Perf est faussé par la charge de la machine (une machine virtuelle de 24 Go et d'autres onglets Chrome tournaient) : scènes 1–4 entre 6 et 12 ms, scène 5 (les mourants) entre 20 et 22 ms. Les moignons agrandis en coûtent environ 1 ms ; corps.js n'explique pas le reste (testé avec 4 versions anciennes).
- **R1** ✅ hôte + 1 invité, 5 min : tableaux et monuments identiques à chaque relevé, même récap, retour en room, 2e partie sans recharger, 0 erreur.
- **R2** ✅ invité à `lag=150&gigue=30&perte=3` : identiques aussi.
- **R3** ✅ E, R et M d'un invité vus chez l'hôte et chez l'autre invité.
- **R4** ✅ après correction de B-020 et B-021 : l'animal d'un invité parti continue en bot ; l'invité revenu attend la partie suivante ; l'hôte parti → les invités reviennent en room.
- **R5** ✅ après correction de B-022 et B-023 : 4 humains + 4 bots, tableaux identiques pendant 5 min, les 4 récaps ensemble et pareils, 0 erreur ; 30–50 ms par image avec 4 instances du jeu sur ce Mac (pas une mesure de perf).
- **R6** ✅ après B-025 et B-006 : duels, les 8 espèces entre 42 et 59 % (960 duels, ±7 points de bruit) ; parties à 8 bots, aucune équipe au-dessus de 8 sur 24, les espèces entre 5 et 19 % des points de combat selon le tour (le bruit à 24 parties) ; un R (≈ 30–55 de dégâts toutes les 20 s) reste loin d'une arme principale sur 20 s ; Facile < Normal < Difficile par construction (chaque réglage de niveaux.js est ordonné), pas mesuré. Restent les contres à 81–95 % (B-015) ; le soir, après le harpon en deux coups contre un grand gabarit : espèces 44–54 %, plus haut contre 83 % (Chouette > Varan).
- **R7** : vraie partie 10 ms de médiane, 99 % ≤ 12,2 ms, aucune image > 50 ms ✅ ; sous CPU ×4 aucune image > 50 ms ✅ mais médiane 17,7 ms (B-011) ; mémoire stable sur 4 parties ✅ ; la scène des 4 mourants à 20–22 ms machine chargée (B-014).
- **R8** ✅ : partie réseau de 20 min puis une 2e sans recharger, 0 erreur ; `ESSAI_R = null` ; recette complète 13/14 (le banc debug `'&debug'` pas relancé). Ajouts du soir : l'hôte retire un joueur qui ne choisit jamais (`exclure.mjs` ✅), le pouvoir R dans les fiches, la carte « Ton animal » des règles, les règles en jeu par I ou le livre (`regles-jeu.mjs` ✅). Contres adoucis en partie (B-015).

- **Intro et fin (05/12 nuit)** ✅ `cine.mjs` : intro longue de 31 s (récit, les 8 répliques, titre, 3 2 1 à 28 s, Go à 31 s), cérémonie (vœu de la Grelotte exaucé, plaintes des perdants), récap (7 trophées, 4 courbes, boutons ; un clic à côté ne ferme plus), revanche avec l'intro courte (3 2 1 à 2,6 s), 0 erreur. Corrigés en relisant les captures : un dôme noir dans le ciel (la sphère du ciel suivait la caméra du joueur, pas celle du film), une bulle décalée (matrice de caméra pas à jour), deux plans bouchés par un arbre, les étiquettes de la courbe empilées en haut.
- **Voix et traducteur (06/12)** ✅ `cine.mjs` : intro longue 53,5 s (3 cartons sépia, les 8 répliques en glyphes puis traduites, ratures, notes, 4e carton, titre, 3 2 1 à 50,4 s), fin ≈ 20 s (carton du vœu, réplique des gagnants, « tricheurs », « rancune », « Bravo. » rouge + note), récap, revanche (3 2 1 à 2,6 s), 0 erreur. `bulle.mjs` (1280×720 et 1920×1080 texte ×1,4) : captures des bulles toutes les 0,25 s relues. Corrigés : queue creuse, bulle collée au bandeau, queue en crochet de côté.

Hors de portée sur ce Mac : de vraies machines séparées (des réseaux domestiques différents, un relais TURN) et une vraie carte graphique faible. Les onglets se parlent par le vrai serveur PeerJS et WebRTC, mais en local.

## La méthode : une campagne = une question

Chaque campagne suit le même cycle, du début à la fin, avant de passer à la suivante :

1. **La question** : ce qu'on veut savoir (« le chargement choisit-il la bonne résolution ? »).
2. **L'oracle** : ce qui veut dire « bon », écrit **avant** de tester, en chiffres quand on peut (« pas de gel de plus de 200 ms », « 40–60 % de victoires »). Sans oracle, on ne sait pas si c'est un bug ou un goût.
3. **Le test** : scénario scripté quand il se rejoue (navigateur piloté, mesures), à la main quand il faut un œil (beau, drôle, lisible).
4. **Le relevé** : chaque écart va dans `bugs.md`, tout de suite, au format plus bas.
5. **Le tri** : à la fin de la campagne, chaque bug reçoit une gravité.
6. **La correction** : bloquants et majeurs corrigés tout de suite, puis le scénario de la campagne rejoué (non-régression). Les mineurs attendent la fin de la recette.
7. **La rétro** : trois lignes dans la section Rétrospective plus bas : ce qui m'a ralenti, ce qui aurait évité l'erreur, l'outil à ajouter au mode debug.

### Gravités

| Gravité | Sens | Quand on corrige |
|---|---|---|
| **B** bloquant | la partie ne se lance pas, plante, écran noir, perte de partie | tout de suite |
| **M** majeur | règle fausse, action cassée, injuste, chute de perf nette, texte faux | en fin de campagne |
| **m** mineur | visuel, son, texte maladroit, confort | en fin de recette, ou listé |
| **?** question | je ne sais pas si c'est voulu | posée à toi, groupée |

### Le registre `bugs.md`

Une ligne par bug :
`B-012 · M · Room · « Jouer » reste grisé après retour de partie · repro : partie → récap → room → choisir un animal · attendu : actif · ✅ corrigé (accueil.js) / ⏳ / ❓`

## Les campagnes, dans cet ordre

L'ordre suit le parcours du joueur, et ce dont dépend la suite : inutile d'équilibrer un jeu qui ne se lance pas.

| # | Campagne | La question | Oracle (ce qui veut dire « bon ») | Outils |
|---|---|---|---|---|
| 0 | **État des lieux** | d'où on part ? | `npm test` vert ; liste des erreurs console au chargement, en room, en partie (la base) | npm test, script navigateur |
| 1 | **Chargement** | l'écran de chargement fait-il son travail ? | barre qui avance sans gel > 200 ms (tâches longues mesurées) ; temps total noté ; la calibration choisit une résolution qui tient 60 img/s ; sur une machine ralentie (CPU ×4, résolution forcée), elle descend bien et active le mode léger (`window.calibration.leger`) ; le pire cas contient les R les plus chers en vol et la caméra de mort ; rien ne se compile après le chargement (pas d'à-coup au 1er tir, à la 1re mort) | banc 3 Perf, `window.calibration`, ralentissement CPU du navigateur |
| 2 | **Room** | tout marche dans la room ? | chaque bouton, case et curseur fait ce qu'il dit ; prénom, animal, équipes, bots, niveaux, mutateurs, durée ; règles, carte, fiches, Mes stats, ♪, aide ; « Jouer » s'allume quand il faut ; 3 2 1 ; retour après partie : tout est remis à zéro | script navigateur + œil |
| 3 | **Une partie de bout en bout** | le jeu tient une partie entière ? | 8 bots, partie « au temps » courte puis « premier à 100 » : pas d'erreur, score cohérent (somme des points = barème), mort subite, récap juste, retour en room, 2e partie sans recharger | partie accélérée, journal des points |
| 4 | **Actions** | chaque action fait ce que disent les règles ? | pour chaque espèce : tir, tir tenu, lob, sniper, E (les 8 sorts et leurs parades), R (les 8 armes secondaires à l'essai : `actions.arme2`), M (carte + bouclier, recharge 1 min), tremplins, bonus (8 + cœur), monuments (10 s seul), orbe et monstres, zones à risque, essence (ennemi seulement), K, L | banc 1 Jeu, mannequins |
| 5 | **Morts** | les morts sont-elles justes et belles ? | 10 morts × 8 espèces : bonne mort par type d'arme, pas de lévitation, flaques à plat, sons au contact, carte titrée juste, caméra de mort, renaissance à 6,5 s, essence à la fin ; perf avec 8 morts à la fois | banc 2 Visuel (côte à côte), banc 3 |
| 6 | **Règles et textes** | ce qui est écrit est-il vrai ? | chaque chiffre de la page des règles = la valeur dans le code ; chaque touche de l'aide existe (et plus de U ni de J) ; fiches d'espèce = vrais chiffres ; lint de la charte vert ; relecture de toutes les phrases | banc 5 Textes, un test qui compare règles et code |
| 7 | **Équilibre** | personne ne gagne d'office ? | duels 1 contre 1 : 40–60 % par paire ; parties à 8 bots × N : chaque espèce gagne entre 8 et 18 % ; Facile < Normal < Difficile se voit au score | banc 6 Équilibre, parties accélérées |
| 8 | **Perf** | ça tourne sur une machine modeste ? | pires scènes (fontaine, 8 héros, 4 morts) sous 16,7 ms à la résolution choisie ; pas de pic > 50 ms en partie ; mémoire stable sur 20 min (pas de fuite) ; nombre d'appels de dessin noté par région ; aucun objet du décor figé ne bouge en 9 min de partie (`perf.fige`, 05/12) | banc 3 Perf, audit + JSON |
| 9 | **Réseau** | ça tient à plusieurs ? | 2 onglets, puis `?lag=100&gigue=20&perte=2` : mêmes points, mêmes morts, mêmes monuments des deux côtés ; un joueur qui quitte ne casse rien | banc 4 Réseau |
| 10 | **Son** | chaque événement sonne ? | chaque événement de `sons.js` joué au moins une fois en partie (compteur) ; rien de saturé ; la musique change de région | banc 7 Son |

## Ce qui fera aller plus vite : la recette dans le jeu

Ce qui m'a ralenti jusqu'ici, et ce que j'en tire avant même de commencer :

- **Attendre à l'aveugle** : la compilation des shaders (j'attends 25 s « au cas où »). → un signal « prêt » que le test peut attendre.
- **Un état caché** : la musique coupée par U, retenue sans le dire (05/12). → une vue de tout ce que le navigateur garde (`localStorage`), avec un bouton « tout remettre à zéro ».
- **Une mesure faussée** : le rendu de la musique, baissé au hasard par la boucle du jeu (04/12). → toujours vérifier qu'une mesure se répète à l'identique avant de la croire.
- **Des scripts hors du jeu** : chaque test réécrit le chemin de la room (prénom, animal, bots, Jouer), `me.fly=false`, cacher le HUD… → une petite API de test dans le jeu.
- **Une erreur console perdue** : rien ne la signale tant qu'on ne lit pas la console. → un compteur rouge d'erreurs dans le coin, en `?debug`.

Je propose donc, au début de la recette, un **banc 8 Recette** dans `?debug` :

- la liste des scénarios de toutes les campagnes, chacun avec ▶ et un voyant vert ou rouge, plus « Tout lancer » ;
- l'API qu'ils utilisent, appelable aussi depuis mes scripts : `tohu.test.partie({ bots, duree })`, `incarner(espece)`, `aller(lieu)`, `tuer(cible, mort)`, `attendrePret()`, `graine(n)` pour rejouer une partie à l'identique ;
- le compteur d'erreurs console ;
- la vue du stockage local, avec sa remise à zéro ;
- un export JSON du résultat (comme l'audit perf), à comparer d'une recette à l'autre.

Le banc grandit à chaque campagne : chaque scénario écrit pour tester devient un ▶ rejouable. La recette suivante sera un seul clic.

## Rétrospective (remplie au fil des campagnes)

| Campagne | Ce qui m'a ralenti | Ce qui l'aurait évité | Ajouté au debug |
|---|---|---|---|
| 0–1 État des lieux, chargement | la surveillance de la barre par captures (elles se bloquent pendant les gels) ; les durées à froid prises pour des fautes | mesurer dans la page (`PerformanceObserver` des tâches longues) ; un oracle « à froid : noter, à chaud : juger » | `rapports.js` exporte les gels ; `chargement.js` garde le début de chaque étape |
| 2–3 Room, partie | 10 min sur une fausse piste (PeerJS lent) alors que la room disait « Écris ton prénom » | lire ce que l'écran dit avant de supposer | un délai dépassé cite le texte de `#etat` ; `pretAJouer()` fait le chemin prénom → animal → bots |
| 4 Actions | `vite()` n'accélère que le monde (`kit.ticks`) : le joueur bouge dans `frame()`, donc tremplins et course du piment en vrai temps ; un mannequin resté devant moi prenait l'action d'un autre | le dire dans l'outil ; remettre la scène à zéro entre deux essais | `window.corps()`, `window.shield`, `window.boons` ; `neuf()` (corps neuf + mannequins à leur poste) |
| 5 Morts | la vie d'un mannequin n'existe qu'après sa 1re mort ; l'écran de mort part une image après le retour | comparer à « vie > 0 » plutôt qu'à une valeur lue avant ; attendre 2 images après un changement d'état | – |
| 6 Règles et textes | rien : les chiffres viennent déjà du code (`REGLES`), seul un compte écrit à la main était faux | tirer aussi du code les derniers chiffres écrits à la main (6,5 s, 20 s, 1 min, 45–70 m) | `MORT` et `GUARD` lus dans `REGLES` |
| 7 Équilibre | 8 parties prises pour une mesure (la part d'une espèce y varie du simple au triple) ; les points de kill comptés sous « kill » alors qu'ils se paient sous « essence » ; `?n=16` effacé par la room | répéter une mesure avant d'y croire (le Morse à 34 % deux fois : vrai ; le Manchot à 5 % une fois : bruit) ; lire `par` (les points par raison) avant d'écrire un oracle | `equilibre.parties` sépare combat et monuments, compte morts et essences, 24 parties ; la room garde les paramètres d'URL |
| 8 Perf | les compteurs d'appels s'additionnaient sur tout le bench (120 905 « appels ») ; le tas JS lu sans ramasse-miettes (789 → 1 033 Mo, une fausse fuite) | remettre à zéro avant de compter une image ; `gc()` avant un relevé de mémoire | `profil.mjs` : profil CPU sous CPU ×N et les fonctions des images longues, ce qui a trouvé la recherche de chemin en 1 essai |
| R1–R5 Réseau (recette 2) | une partie qui ne finissait que chez certains : chaque machine finissait sur sa propre horloge, en retard sur une machine lente | une seule autorité pour tout ce qui compte (l'hôte décide la fin, événement X) | `exclure.mjs`, `reseau2.mjs` rejouables |
| R6 Équilibre (recette 2) | deux corrections de dégâts pour rien : la vraie cause était qu'un R ne rate jamais, donc la petite taille ne protège plus | chercher ce qui a changé d'abord (les R), puis la règle, avant de toucher aux chiffres | `vieR` : les dégâts d'un R selon le gabarit de la victime |
| 9–10 Réseau, son | un bug de bonus trouvé par le son : compter les appels a montré un événement joué 167 000 fois | un compteur d'événements par seconde rendrait visible tout ce qui tourne en boucle | `son.evenements` : noms inconnus = faute, top des plus fréquents |

## Ce que la recette ne couvre pas

- Le rendu sur une autre machine que ce Mac : je simule une machine modeste (CPU ralenti, résolution forcée), mais je ne simule pas une vraie carte graphique faible.
- L'écoute : les tests tournent sans sortie audio (Chrome lancé avec `--mute-audio`), donc les sons sont mesurés, pas écoutés. Depuis le 05/12 (B-017), le moteur son tourne pendant la recette (plus de `muted=1`) : une erreur de son y compte comme une erreur de page, et la recette échoue si le moteur n'a pas démarré.
- Le « c'est drôle, c'est beau » : je le juge sur captures, et c'est toi qui tranches.
