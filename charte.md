# Tohu-Bohu : la charte

La référence qui sert à juger qu'une chose est cohérente. Les bancs du mode debug la vérifient (voir `mode-debug.md`), et le banc 5 Textes vérifie seul la partie écriture, aussi avec `npm test`.

Rassemblée le 03/12 à partir du journal et des notes. Une règle change : on la change ici d'abord.

## 1. Visuel

### Principes

- **Rien à la règle.** Rien de droit, de symétrique ni de répété à l'identique : arrondi, irrégulier, fait main. Le modèle : la herse (« la herse c'est génial »).
- **La variété à l'échelle de l'écran.** Un humain repère vite un motif qui se répète, et le trouve moche. Peu de pièces suffisent si deux pareilles ne se touchent jamais et qu'un écran en montre plusieurs différentes. On juge sur ce que voit le joueur (loupe Répétitions).
- **Tout lisse.** Héros, bêtes, végétation et monde sont lissés : pas de facettes dures, sauf les grandes facettes chanfreinées de la roche.
- **Couleurs sourdes.** Courbe de film (AgX), palette retenue, pas de couleurs crues. L'eau est sombre et ne reflète que le ciel.
- **Lisible en gris.** Une scène qui ne se lit plus en noir et blanc a des contrastes faux (loupe Gris).
- **Ce qu'on a retiré, on ne le remet pas** : halos de feu, arc-en-ciel, feu de camp (« c'est moche »), miroir de l'étang.

### Palette par région

| Région | Nom affiché | Pierre | Roche (`kit.ROCK`) | Caractère |
|---|---|---|---|---|
| Centre | Tohubourg | — | — | la ville, pavés, canaux |
| Froid | la Grelotte | `#A8A4B4` | hauts blocs, contreforts profonds, rugueux | glace, neige, eau glacée |
| Désert | le Sablazar | `#E0B888` | strates fines en longues corniches | sable pâle, mesas, lave |
| Montagne | le Rocabrupt | `#B8A888` | aiguilles étroites entre des failles | pics, rivière, éboulis |
| Campagne | la Verdouille | `#C4C0A2` | blocs de granit arrondis | herbe en coussin, pins plissés |

La lumière du désert ne s'appelle jamais « brume ».

### Couleurs des héros

Une couleur par espèce, reprise partout (cartes, carte du monde, bord des boutons) :

| Espèce | Nom | Couleur |
|---|---|---|
| Morse | Moumoute | `#3E8BFF` |
| Manchot | Glagla | `#B07CFF` |
| Fennec | Fenfen | `#FFB13C` |
| Varan | Feufeu | `#FF4A3C` |
| Bouquetin | Boumboum | `#A0703C` |
| Chouette | Houhou | `#FF6FD0` |
| Grenouille | Croacroa | `#5CE05C` |
| Lapin | Pinpin | `#F5F5F5` |

### Interface

- **Polices** : Shantell Sans pour les noms d'animaux et les grands titres ; Lilita One pour ce qui s'affiche par-dessus le jeu (annonces, exploits, 3 2 1, chrono, nombres) ; Fredoka pour le reste.
- **Cadres** : un seul cadre de verre, bords de 1 px, pas de contour gras.
- **Défilement** : toujours notre barre (`defile.js`), jamais celle du navigateur.

## 2. Jeu

« Il y a des patterns en toute chose » : chaque famille suit un même modèle. En tableau, chaque case se teste, et les trous se voient.

### Pouvoirs (E)

Modèle : une **cible** (soi, zone, visée), un **effet**, une **durée** de 3 à 6 s, une **parade**.

| Pouvoir | Espèce | Cible | Effet | Durée | Parade |
|---|---|---|---|---|---|
| La Danse | Morse | zone, tout près | dansent sans bouger ni tirer | 3 s | rester à distance |
| Le Glaçon | Manchot | visée | bloc de glace, glisse si poussé | 4 s | le bouclier (M) ; taper Espace casse la glace (0,5 s par coup) |
| Le Mirage | Fennec | soi | deux sosies copient tes pas et tes tirs (sans dégâts), tu prends une place au hasard | 6 s | tirer : un sosie touché crève |
| Le Piment | Varan | visée | court tout droit sans s'arrêter | 3 s | le bouclier (M) ; l'eau l'éteint |
| Le Ressort | Bouquetin | soi, puis le premier touché | charge, le touché part en boule et rebondit 3 fois | 3 s | s'écarter de la charge |
| L'Hypnose | Chouette | zone, devant elle | gauche et droite inversées | 4 s | ne pas être devant |
| La Gonfle | Grenouille | visée | énorme, lent, facile à toucher | 6 s | le bouclier (M) ; chaque saut le dégonfle d'1 s |
| Le Chapeau | Lapin | visée | échange de places | instantané | le bouclier (M) ; se mettre à couvert |

Le bouclier (M) pare tout sort et toute poussée (`ensorcele`, `shove`). Chaque pouvoir a en plus sa parade à lui (03/12). Un sort visé ne traverse pas les murs : se mettre à couvert pare les quatre. Le Chapeau reste sans durée : c'est voulu (03/12).

### Armes

Modèle : un **type de dégât**, une **blessure**, une **mort** (et une autre selon la tête, le torse ou la zone).

| Espèce | Arme | Type | Mort | Autre mort |
|---|---|---|---|---|
| Morse | Harpon | glaçant | statue de glace | trou béant (torse) |
| Manchot | Éclats de glace | perçant | criblé | — |
| Fennec | Boomerang | tranchant | coupé en deux | décapité (tête) |
| Varan | Boule de feu | brûlant | explosé | carbonisé (zone) |
| Bouquetin | Pierre-tonnerre | contondant | électrocuté | aplati (tête) |
| Chouette | Plumes-lames | tranchant | tranché | décapité (tête) |
| Grenouille | Crachat d'acide | brûlant | fondu | volatilisé (tête) |
| Lapin | Piquants | perçant | pelote d'épingles | — |

La source : `morts.js` (`mortPar`) et les cartes de `especes.js`.

### Morts

Modèle (Fallout) : un **arrêt** (le corps se fige), une **chute**, un **bruit par contact**. Puis la flaque, puis l'essence.

Les 13 morts : criblé, pelote d'épingles, trou béant, statue de glace, coupé en deux, tranché, carbonisé, fondu, aplati, décapité, explosé, électrocuté, volatilisé. Chacune doit pouvoir arriver en partie, par une arme, le monde (lave, eau glacée, glaçon) ou un monstre.

### Règles transverses

- Coéquipiers : pas de tir ami, pas de poussée, pas de cible.
- Le chez-soi aide : bonus ×1,25 et zones à risque épargnées.
- Personne ne marque sur le monde seul (zones à risque, vide, lave sans poussée).

## 3. Écriture

| Règle | Oui | Non |
|---|---|---|
| Tutoiement partout | « Choisis ton animal ! » | « Choisissez votre animal » |
| Espace avant `: ; ! ?` | « Le Mirage : deux Fenfen » | « Le Mirage: deux Fenfen » |
| Guillemets français, espacés | « Diagnostic auto » | "Diagnostic auto", «Diagnostic auto» |
| Points de suspension en un signe | … | ... |
| Unités espacées | 3 s, 20 m | 3s, 20m |
| Annonces : un titre court, une ligne en minuscules sans point | « À terre » / « attends de revenir, ou soigne-toi » | « À TERRE. » |
| Capitales accentuées | À terre, État | A terre, Etat |
| Noms des régions par `nom()` | « la Verdouille », « de la Grelotte » | « Verdouille » écrit à la main |
| Noms d'animaux : un seul, à syllabes doublées | Moumoute, Glagla | deux noms pour la même espèce |
| Ton | court, joueur, drôle | technique, sec |

L'apostrophe droite `'` est acceptée (c'est l'usage du code).

Le banc 5 Textes et `npm test` vérifient seuls les lignes « tutoiement », « espace avant », « guillemets », « points de suspension » et « unités ». Le reste se juge à l'œil dans le banc.
