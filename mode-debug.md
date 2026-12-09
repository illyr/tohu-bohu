# Tohu-Bohu : le mode debug rangé en bancs (idée et construction du 03/12)

Ta demande : « découper le mode debug en différentes catégories… on apparaît visuellement dans une zone vide… des icônes boutons en haut de l'écran qui sont des nombres… il y a des patterns en toute chose… mettre de l'ordre dans ce mode debug pour faciliter l'évolution du jeu au sens large ».

## Ce qui existe aujourd'hui (en vrac)

- **Panneau debug** (`?debug`, vignette.js) : jouer une espèce, partie touchée, subir une arme, coup fatal, subir le monde, zones à risque, subir un monstre, subir l'action (E), subir l'arme secondaire (R, essai du 05/12 : un bouton par espèce, de la poupée de Pinpin à la plume de Houhou), me soigner, relever les mannequins, niveau des bots.
- **Panneau perf** (perf.js) : F1–F12, O (ombres), sans limite, monde figé, résolution ×0,5, tout remettre, audit, JSON, Parties, Rapports.
- **Options d'adresse** : `?at=`, `?lag=`, `?gigue=`, `?perte=`, `?interp=`, `?sonde`, `?lisse=0`, `?batch=0`, `?cuit=0` (pattes à la 1ʳᵉ personne recalculées à chaque image, au lieu des images cuites), `?lod=0` (toutes les pierres arrondies), `?aa=0`, `?ombre=2048`, `?leger=1` / `?leger=0` (force le mode léger CPU, sinon décidé par la calibration), `?ombres`, `?ao`, `?fov`.
- **Pages à part** : les POC (joueurs, courbes, bestioles, voxel, ambiance), fiche.html, grande-carte.html.

Tout marche, mais rien ne dit à quoi sert chaque outil.

## L'idée qui range tout : un test répond à une question

| Question | Banc |
|---|---|
| Est-ce que ça marche ? | **1 Jeu** |
| Est-ce que c'est beau ? | **2 Visuel** |
| Est-ce que ça tourne vite ? | **3 Perf** |
| Est-ce que ça tient à plusieurs ? | **4 Réseau** |
| Est-ce que ça se lit bien ? | **5 Textes** |
| Est-ce que c'est équilibré ? | **6 Équilibre** (03/12) |
| Comment ça sonne ? | **7 Son** (04/12) |
| Le jeu fait-il ce qu'il promet ? | **8 Recette** (05/12) |

Ce sont les 8 boutons numérotés en haut de l'écran (touches 1 à 8). Chacun ouvre son propre panneau, et seulement le sien.

- **1 Jeu** : armes, pouvoirs E, monstres, monde et zones à risque, bots, score. Plus des scènes toutes prêtes : duel 1 contre 1, 8 bots. Section « Cinématique » (06/12) : l'intro (titre et plongée ; la longue est retirée le 08/12), et la fin de chacune des 4 équipes ; le menu debug se cache pendant le film, Espace passe, puis retour à l'endroit où l'on était, face aux mannequins.
- **2 Visuel** : voir plus bas.
- **3 Perf** : le panneau perf actuel.
- **4 Réseau** : simulateur de lag, deux joueurs sur une machine, rapports, Parties, Plantages (06/12 : chaque erreur non rattrapée et chaque exception attrapée dans la boucle du jeu, gardées sur cette machine dans IndexedDB, 50 au plus ; la même erreur répétée est comptée (« Fois ») ; ce qui se passait : perso, armes R en cours, sort subi, minute, position ; chaque ligne en JSON, survol = la pile).
- **5 Textes** : toutes les phrases du jeu, avec un contrôle du style.
- **6 Équilibre** : 4 petites arènes au nord du studio, où des bots de même niveau se battent en duel. Les 24 paires d'adversaires sont jouées 4 à la fois (7 manches) ; deux coéquipiers (même région) ne se battent pas, leur case vaut « = » et ils attendent à leur poste (05/12), N fois chacune (4, 10 ou 20), en changeant de côté. Le sol est neutre, sans cœur, bonus ni essence ; chaque bot a son arme et son action E. Un duel finit sur une mort, ou en nul après 60 s. Le tableau donne, par espèce, ses victoires, défaites et nuls, puis son % avec un intervalle à 95 % : « trop fort » ou « trop faible » seulement si cet intervalle exclut 50 %. Une matrice montre qui bat qui, et la colonne « avant » rappelle le dernier tour fini au même niveau (gardé dans le navigateur). Quitter le banc arrête les duels.
  - **Accéléré** (allumé par défaut) : entre deux images, la partie tourne jusqu'à 12 fois, autant que la machine le permet en ~10 ms. Éteint, les duels se jouent en temps réel.
  - **Précision des tirs** (« Tester les tirs ») : chaque espèce vise, en première personne puis de dos, le milieu de chaque membre de chaque mannequin du studio, à 4, 8 et 14 m. Ça fait 2 184 tirs, joués d'un coup (≈ 2 min), mannequins invincibles. On obtient, par tireur, le % de tirs qui touchent le membre visé en premier, l'écart médian et le pire écart (en cm) entre l'impact et le point du réticule, puis la liste des ratés. Les résultats sont aussi dans la console : `visee.res`.
- **7 Son** (04/12) : la musique (`musique.js`). Musique allumée ou coupée (jusqu'au rechargement), volume. Le thème : selon la région, ou imposé (les 5 régions ont le leur ; dans le studio, hors des régions, il faut en choisir un). La couche : selon le danger, calme ou combat. Les voix du thème affiché une à une, rangées calme et combat, avec Toutes, Aucune et « Reprendre au début ». Puis ce qui joue : thème, tour, mesure, temps, couche.
  Bruitages (`sons.js`, 04/12) : allumés ou coupés (jusqu’au rechargement), volume, et l'ambiance imposée (une région, aucune, ou selon la caméra ; Tohubourg imposé met la fontaine à l'oreille, sinon elle baisse avec la distance). « Tous les bruitages (tableau) » ouvre le grand tableau : les 114 événements du jeu rangés par famille (tirs, impacts, cris, morts, ramassage, déplacement, actions E et bouclier, partie, vie du monde, cinématique : carton = une page qu'on tourne). Sur chaque ligne : ▶ joue l'événement comme en jeu (ses couches mêlées, une variante au hasard), et 1 2 3 joue une variante précise de chaque fichier. « ▶ toute la famille » les enchaîne, une par seconde. Un champ filtre les lignes (morse, mort, pas…). Un fichier manquant s'affiche en rouge. Survoler une ligne dit quand le son est émis, et son bus (voix, effets, monde, ambiance, interface). « Volumes du jeu ♪ » ouvre le panneau des volumes du joueur (le même que le bouton ♪ du jeu, caché ici par le panneau du banc).
  « Voix des persos » (06/12) : une ligne par animal, la voix (21 enregistrements cartoon CC0) et sa hauteur, ▶ une phrase, ▶! une phrase en colère. Le choix est gardé dans ce navigateur (`tohu-voix`) et joué par l'intro et la fin ; « Par défaut » l'oublie, « Copier » met le JSON dans le presse-papier pour le reporter dans `VOIX` (`cine.js`).
- **8 Recette** (05/12, `?recette=a,b` pour en enchaîner plusieurs) : les scénarios de la grande recette (`jeu/recette.js`, plan dans `plan-de-test.md`), rangés par campagne, chacun avec son dernier résultat (✓ ✗, date, première faute) et son oracle au survol. ▶ joue ici ceux du debug ; ceux de la room (partie entière, perf en partie, équilibre en parties) s'ouvrent dans un nouvel onglet `monde.html?recette=<id>`. « Copier le JSON » pour comparer d'une recette à l'autre. En bas, tout ce que le navigateur garde (`localStorage`), chaque clé effaçable. Sur le bouton du banc, un compteur rouge : les erreurs de la console depuis l'ouverture. Les mêmes scénarios se jouent hors du debug : `monde.html?recette=tout`, ou une campagne (`?recette=4`), ou un seul (`?recette=actions.sorts`). Réglages par l'adresse : `&n=24` (parties de `equilibre.parties` ; à 8 la part d'une espèce n'est que du bruit), `&parties=6` (`perf.memoire`, qui force le ramasse-miettes si Chrome est lancé avec `--js-flags=--expose-gc`).

## Le banc Visuel : un sujet × une loupe

Ta liste visuelle mélange deux choses :

- **les sujets** : héros, armes, pouvoirs, effets, morts, démembrement, animations, décor, régions ;
- **les critères** : cohérence, harmonie, diversité, créativité.

On choisit donc un sujet, puis une loupe :

- **Côte à côte** (cohérence) : les 8 armes, les 8 morts ou les 8 pouvoirs alignés, même lumière, même distance. Ce qui détonne saute aux yeux.
- **Valeurs en gris** (harmonie) : l'écran en noir et blanc. Si une scène ne se lit plus en gris, les contrastes sont faux.
- **Palette** (harmonie) : les couleurs dominantes de l'écran, en bande, comparées à la palette de la région.
- **Répétitions** (diversité) : chaque pièce du décor est colorée selon sa variante, avec un compteur « vues en double à l'écran ».
- **Avant / après** (créatif) : un réglage en direct, et une bascule A/B pour le comparer à l'ancien.

Où regarder :

- les objets (héros, armes, morts) dans la **zone vide**, un studio avec plateau tournant et rangée de présentation ;
- le décor dans le **vrai monde**, un bouton par région, aux points de vue du joueur.

Une dizaine de « tests visuels de … » deviennent un seul banc, et un nouveau sujet s'y ajoute en une ligne.

### La diversité (ton principe)

Un humain repère vite un motif qui se répète, et le trouve moche. Il faut de la variété, ou au moins son illusion.

La herse plaît parce qu'elle varie à grande échelle. Il faut donc des motifs différents, mais pas trop, assemblés pour qu'on ne voie pas qu'ils sont les mêmes. On juge à l'échelle d'un écran, celui que voit le joueur.

Règle à mesurer : peu de pièces suffisent si deux pareilles ne se touchent jamais et qu'un écran en montre plusieurs différentes. La loupe Répétitions sert à ça.

## Le cadre : la charte d'abord

Pour juger qu'une chose est cohérente, il faut une référence. La charte (`charte.md`) aura trois parties, et la moitié existe déjà, éparpillée dans le journal et les notes :

- **Visuelle** : palette par région, rien de tiré à la règle ni de symétrique, formes arrondies et irrégulières, tout lisse, le principe de la herse.
- **De jeu** : chaque famille d'éléments suit un même modèle (« il y a des patterns en toute chose ») :
  - un pouvoir : une cible (zone, visée, soi), un effet, une durée de 3 à 6 s, une parade ;
  - une arme : un type de dégât, une blessure ;
  - une mort : un arrêt, une chute, des contacts.

  Une fois en tableau, chaque case se teste et les trous se voient.
- **D'écriture** : tutoiement partout, annonces courtes avec « ! », typographie française (« », espace avant : ? !), même ton partout.

Les bancs vérifient la charte. Une partie se vérifie seule : le banc Textes liste toutes les phrases et signale un vouvoiement ou une faute de typographie, lancé aussi par `npm test`.

## Ordre proposé

1. Écrire la charte, en rassemblant l'existant.
2. Construire la coquille : la zone vide, la barre 1–5, et le panneau actuel réparti dans les bancs Jeu et Perf.
3. La loupe Répétitions, la plus utile pour la diversité.
4. Les autres loupes, puis le banc Textes avec son contrôle automatique.

## Construit le 03/12

Les quatre étapes sont faites, avec les choix par défaut :

1. **5 bancs**, pas de banc séparé « Monde » ou « Créatif » : le décor est un sujet du banc Visuel.
2. **Studio gris neutre** hors carte (x = 400), un disque irrégulier : rien n'y distrait l'œil.
3. **`charte.md`**, affichée aussi dans le banc (bouton ✎ Charte).
4. **Options d'adresse gardées** ; le banc 4 Réseau les liste, et ses boutons de lag ouvrent `?lag=…` dans un nouvel onglet.

Réponses aux vérifications :

- Les touches 1 à 8 servent en jeu à incarner une espèce : elles changent de banc **seulement souris libre** (pas de pointer lock), sinon elles gardent leur rôle.
- Le décor n'a pas d'identifiant de variante : la loupe Répétitions prend la **géométrie** comme identifiant (même géométrie = même couleur ; vue une seule fois = gris). Les pièces fusionnées par `kit.batch` sortent grises ; `?batch=0` les montre à part.

Depuis le 03/12, le debug démarre dans le studio, face aux 8 mannequins rangés là. Seul un `?at=` dans l'adresse change ce départ. Les scènes du banc Perf ramènent les mannequins devant la fontaine le temps de la mesure.

Où c'est : `jeu/bancs.js` (barre, panneaux, loupes, charte), le studio dans `vignette.js`, le lint dans `src/style.js` et `test/style.test.js`. Le dernier banc ouvert est gardé (`localStorage` « tohu-banc »).

Reste pour plus tard : les scènes toutes prêtes du banc Jeu (duel 1 contre 1, 8 bots), les sujets « armes » et « pouvoirs » côte à côte dans le studio.
