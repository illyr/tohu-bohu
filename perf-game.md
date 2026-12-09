# Perf d'un jeu web 3D — ce qu'on a appris sur Tohu-Bohu

Base de connaissance pour ce jeu et pour le prochain. Les leçons générales viennent d'abord, puis le détail par sujet, chiffres mesurés à l'appui. Un ✗ marque ce qui a été essayé et n'a rien donné : ne pas le refaire sans raison neuve.

- Pile technique : three.js (WebGL 2) pour le monde, et un shader de raymarching maison pour les héros (`poc/corps.js`, `jeu/heros.js`).
- Les deux machines de mesure :
  - **Mac mini M5 Pro** : machine de développement.
  - **Portable Lenovo Legion** : Ryzen 7 4800H, iGPU Radeon Renoir (Vega 7), Mesa, Ubuntu. C'est la **machine cible** : ce qui tourne là tourne presque partout.
- Écart mesuré entre les deux : le CPU du portable est ≈ 3,5 à 4× plus lent, son GPU ≈ 12× plus lent par pixel sur nos héros.

---

## 1. Les règles d'or

1. **Mesurer avant de couper, puis mesurer après.** Toujours dans la même scène, la même session, avec le même rapport de pixels. La moitié des « bonnes idées » n'ont rien donné : voir les ✗.
2. **Mesurer sur la machine faible, pas sur la machine de dev.** Le Mac a caché pendant des jours que le shader des héros ne compilait pas du tout sous Mesa, et que le jeu était limité par le GPU sur un iGPU. Le Mac garde les shaders compilés en cache (Metal) : ses temps de compilation ne veulent rien dire.
3. **Savoir de quoi on est limité avant d'optimiser** : CPU (draw calls, JS), GPU par pixel (fragments), GPU par sommet ou triangle, ou compilation des shaders. Le levier n'est pas le même :
   - Sur le Mac, c'était les **draw calls** (CPU).
   - Sur le portable, c'est le **GPU** : les triangles minuscules et le raymarching plein écran.
4. **Le temps entre deux rAF ne mesure pas le GPU.** Il est calé sur le vsync, et Chrome empile les images. Pour mesurer : un `readPixels` d'un pixel par image (synchro), un fence, ou le temps JS par callback rAF pour le CPU.
5. **Un rythme irrégulier (17 ms, 80 ms, 17 ms, 70 ms…) n'est pas une suite de « pics »** : c'est le GPU saturé. Le CPU attend la file une image sur deux ou trois. La seule vraie correction est de passer sous le budget GPU. Les ombres, le ramasse-miettes et les compilations ont été vérifiés image par image (portable, 06/12) : non coupables.
6. **Calibrer une fois au chargement, sur le pire cas**, plutôt que d'ajuster en cours de jeu (choix de l'utilisateur : simple et compréhensible ; pas de résolution dynamique).
7. **Garder des interrupteurs dans l'URL** (`?aa=0`, `?ombre=2048`, `?lisse=0`, `?batch=0`, `?proxy=0`, `?unfold=N`, `?worker=0`, `?fige=0`, `?leger=1`…) pour comparer A/B sans second serveur.

---

## 2. Shaders : compilation

- **GLSL recopie (inline) chaque appel de fonction.** Le coût de compilation vaut à peu près le nombre de sites d'appel × la taille de la fonction, et il croît plus vite que linéairement sous Mesa/LLVM.
  - **Ne jamais ajouter un 2ᵉ site d'appel d'une grosse fonction** (`map`, `pieceOf`, `hurt`, `alive`, `body`). Un 2ᵉ appel d'`alive()` coûtait +1 ms aux vivants. Dans une boucle : +20 à +50 %.
  - Tous les cas passent par **une seule boucle** dans `body()` : pièces debout, pièces volantes, moignons, explosion (TB), chemin rapide (FAST).
  - La normale est calculée par **4 pas de plus dans la boucle de `trace()`**, sans 2ᵉ copie de `map()`.
- **Découper le gros shader en programmes spécialisés** avec des `#define` : 16 programmes, `SP` par espèce × `DEAD` 0/1.
  - Avant, sur le portable, le programme unique ne compilait jamais.
  - Après : vivant 2,6 à 3,3 s, mourant 4,1 à 4,9 s.
  - Sur le Mac : −11 à −17 % de temps GPU en prime.
- **Code mort sous `#if`** : le code des morts n'entre que dans le programme `DEAD`. Sans lui, le shader se construit 4× plus vite à froid (10 s contre 45 s).
- **Chaque type de cible de rendu recompile le shader sur le GPU** (écran, cible float, R16F…). On fait donc tout passer par **une seule FBO RGBA32F + DEPTH24**, puis un petit shader de copie : 1ᵉʳ lancement 61 → 8–9 s, puis 0,6 s.
- **Pré-chauffer chaque programme au chargement** (une passe factice par cible). Sinon il compile au 1ᵉʳ tir, au 1ᵉʳ clic ou à la 1ʳᵉ mort (52 ms d'à-coup au 1ᵉʳ tir de R). La calibration met en scène le pire cas, ce qui compile tout ce qu'il faut.
- Sans `KHR_parallel_shader_compile` (portable) : compiler en séquence, avec des pauses de 30 ms pour que la page respire.
- ✗ Attendre la fin de compilation par un fence plutôt que `LINK_STATUS` : aucun gain.
- Le cache disque de Chrome divise ensuite le chargement : portable ≈ 90 s à froid, 30 s en cache.
- Pendant que le GPU construit un pipeline, **rien ne s'affiche, même pas le CSS** : l'écran de chargement doit prévenir avant (`fige: true`).
- Chrome perd le contexte WebGL si une compilation froide et une grosse cuisson tournent en même temps. Après plusieurs pertes, il bloque WebGL pour la page.

## 3. Raymarching (les héros)

- **Borner chaque rayon** :
  - 4 boules par héros, déplacées avec les morts ;
  - `rayMask` : chaque rayon ne regarde que les héros dont les boules le croisent ;
  - une boule autour de chaque pièce, autour de son pivot ;
  - **un scissor sur la boîte écran des boules**.
- **Une boule qui contient l'œil = tout l'écran tracé.** Les pattes à la 1ʳᵉ personne avaient une boule autour du bras entier, épaule comprise, donc l'œil était dedans : 100 % de l'écran tracé alors qu'elles en couvrent 10 %.
  - Correction (06/12) : chaque image, on garde les boules du bras qui sont dans le champ et on les enveloppe.
  - Résultat : boîte de 100 % à 20 % de l'écran, pattes −4 ms par image sur le portable (11,6–15,1 → 7,7–11,1 ms).
- **Les pattes à la 1ʳᵉ personne cuites en images (06/12)** : le plus gros gain de la passe portable. Chaque patte est rendue une fois par pose dans sa propre image (render target à la taille de sa boîte écran, `heroes.draw(..., { rt, R, at })` + uniform `OFF` dans le shader) : 10 niveaux de lancer, arme partie ou non, 6 niveaux d'action pour la patte gauche, soit 36 images, 3 par image de jeu. Ensuite on n'affiche qu'un quad texturé. Ce qui ne fait que déplacer la patte (balancement, pas, respiration, remontée après le lancer, recul) devient un décalage de l'image.
  - Portable : **−9,7 ms par image** (moyenne des 5 scènes 40,3 → 30,65 ms, deux A/B ; campagne 20 ms). C'était le premier poste GPU.
  - Recuit quand quelque chose change la forme : blessure au bras, arme passée à l'autre patte, taille d'écran ; entre-temps, raymarching. Restent raymarchés : bras perdu, pendant, fondu ou écrasé, et le zoom de la lunette.
  - Prix : éclairage figé (comme face au nord), une blessure cuite telle qu'elle est au moment du coup. À l'œil, la différence est faible.
  - Piège : un appel « boîte seulement » consommait le drapeau « blessures à envoyer » ; il est gardé maintenant jusqu'à un vrai envoi (`hitsDirty`).
  - Leçon : un objet toujours au même endroit de l'écran, dont la forme dépend de peu de paramètres, se précalcule en images.
  - Puis deux boules par bras au lieu d'une (avant-bras, puis main et arme, triées par distance à l'œil) : boîte à 18 %, encore −1 ms sur le portable (moyenne des 5 scènes 41,6 → 40,5 ms, deux passes A/B).
- **Le coût vient de la structure, pas des formes** : appel par pièce, rotations animées, mélanges `smin` entre pièces, à chaque pas de rayon.
  - Un héros en une seule boule : 6,6 ms ; une boule par pièce : 25 ms.
  - ✗ Grilles de distance par pièce : aucun gain.
- **Chemin rapide** (FAST) pour un corps entier : le corps vivant écrit en clair (`alive()`), puis seulement les pièces blessées une à une. C'est 6× plus rapide que pièce par pièce.
- **Ombres et occlusion ≈ la moitié du temps** : c'était le gros levier.
  - **Carte d'ombre** : la vue du soleil est tracée une fois, une image sur deux. Un texel vaut 1,5 pixel d'écran au héros le plus proche, 768 texels au plus. Lecture PCSS en 16 points. La recherche des bloqueurs doit être aussi large que le flou, sinon dents de scie.
  - **SSAO** en passe à part, qui n'assombrit que la part ambiante.
  - Résultat : −33 % en gros plan, −23 % de loin.
  - ✗ Capsules simplifiées pour l'ombre sur soi : le héros devient noir.
- **Programme séparé pour les mourants**, composé par la profondeur (V en ALWAYS, puis M en LESS) : vivants −20 à −26 %, mourants −15 à −23 %.
  - Règle : **tout code ajouté dans `who()` hors de la boucle des parties fait payer les vivants (+5 à +9 %)**, même s'il ne tourne jamais pour eux.
- **Grilles 3D 64³ de distances** :
  - cuites dès qu'un corps s'immobilise, un héros par image (3 à 5 ms chacun) ;
  - « grille de pose » à la chute pour les corps coupés : −18 à −26 % ;
  - loin de la peau, on lit la grille ; près, on calcule exactement ;
  - ✗ grille dans le chemin rapide (les vivants paient) ; ✗ grille des éclats d'explosé (plus lent).
- Flaques bornées (−2,5 ms) ; marge de grille = la vraie borne, une demi-cellule (−1 ms).
- **Une boule par partie pour les mourants (06/12)**, comme le POC (`deadBalls` dans `heros.js`, port de `heroBalls`) : la boule suit chaque partie que la mort déplace, plus les morceaux posés, les yeux, la pierre ; au-delà de 4, le reste est réuni dans la 4ᵉ. L'ancienne boule unique autour de toute la chute faisait 40–50 % de l'écran pour un corps qui en occupe 2 % (écrasé, explosé) ; maintenant 8–17 %. Portable, scène Combat : 45,4 → 40,8 ms ; il ne reste que 1 à 3 ms de mourants (la Fontaine, au même endroit sans mourants, est à 38–39). Leçon : **mesurer d'abord en réduisant la borne** (`×0,5`, `×0,25`) : si le temps suit, le coût est dans la borne, pas dans le calcul près de la peau. Vérifié sans rognure, au pixel près, contre des boules ×3 (13 morts × 5 instants, hasard fixé).
- **La poupée du HUD redessinée seulement quand elle change (06/12)** : elle était déjà cuite en 6 calques, mais recomposée à chaque image (12 `drawImage` + teintes sous le `drop-shadow` CSS), et le panneau de vie réécrivait son DOM à chaque image. Maintenant une clé (nom, blessures, teintes) : 0 redessin à l'arrêt, 1 par changement ; les largeurs, textes et classes ne s'écrivent que s'ils changent (`put`). Portable : moyenne des 5 scènes 30,6 → 29,5 ms.
- **Le décor sur le portable (07/12)** : l'audit le donne à 12,4 / 10,6 / 7,2 / 5,5 ms (Fontaine, Rue, Porte, Campagne), mais éparpillé : chaque groupe retiré seul (nuages, 6 grandes bandes de falaise, props 900/488/320 tri, pierres) ≈ 1 ms. Sans effet ou presque : décor + végétation en Lambert (−1,5 / 0 / 0), `?batch=0` et `?unfold=0` (neutres), brouillard du mode léger ×0,5 au lieu de ×0,7 (−0,4 ms, 12 % de triangles en moins), nuages allégés (icosaèdre 2 → 1, −55 % de triangles, gardé : ≈ −0,2 ms). `?lisse=0` est plus lent (+3,6 ms). Pixels ×0,3 au lieu de ×0,6 : −9,3 à la Fontaine (les mannequins raymarchés), −2 à −3 en ville. Ni les pixels, ni les triangles, ni le matériau : piste suivante, le CPU (l'envoi des ~800 draw calls ; c'est lui qui déclenche le mode léger, déjà actif sur le portable, −4 ms). Le « plancher » tout coupé (8,3 ms) n'est que la cadence 120 Hz de l'écran. L'audit fige le monde : sa colonne Combat (mourants 30 ms) n'est pas représentative.
- **L'interface coûte encore 1 à 2 ms sur le portable (07/12)** : cachée en `visibility`, donc pas le JS mais la peinture. Suspect : `backdrop-filter: blur(6px)` sur chaque panneau, re-flouté à chaque image sur la 3D qui bouge. A/B pas encore mesuré (`flou-ab.sh`).
- **Le coût des morts écrasés** (fondu, aplati) vient des rayons rasants sur un corps plat : chaque pas est 10× plus court. Aucune grille n'aide : il faudrait une forme simplifiée, ou accepter le coût.
- `uset()` / `drawWith()` : n'envoyer que les uniforms qui ont changé depuis le dernier dessin de ce programme.
- ✗ Tracé à demi-résolution puis posé par-dessus : à surface égale, il coûte autant.
- ✗ Flou de loin (Bokeh) : 0 à +1 ms, et l'utilisateur le préférait sans.

## 4. Le monde (three.js)

- **Draw calls d'abord** (sur une bonne carte graphique) :
  - `kit.batch` fusionne le décor fixe à matériaux semblables par bloc de 64 m : fontaine ~2170 → ~1250 appels ;
  - les petits props instanciés (≤ 2000 sommets en tout) sont dépliés dans le batch, couleur dans les sommets ;
  - toits : 2 groupes au lieu de 6 ;
  - `fuse` des pièces peintes d'une bête : 4460 → 2908 maillages, −1 ms.
- **Blocs de 64 m** pour les instances (`kit.chunks`), masqués hors du champ et au-delà du brouillard. Sans gain sur le Mac, c'est une assurance pour les GPU faibles (jusqu'à −60 % de triangles).
- **Ombres** :
  - `shadowMap.autoUpdate = false`, redessinée une image sur deux (une sur quatre en mode léger), et tout de suite quand la boîte du soleil saute ;
  - **proxy d'ombre** : pour les pierres, une simple boîte sur un calque que seule la caméra du soleil voit (`kit.SHADOW_ONLY`) ;
  - la petite vie ne projette pas d'ombre au-delà de 30 m.
- **Souder les sommets** après le lissage (`kit.weld`) : `toCreasedNormals` laisse 3 sommets par triangle, et le travail des sommets sur le GPU coûtait vraiment (fontaine 9,9 → 8,3 ms GPU).
- **Monde statique figé** : `matrixAutoUpdate = false` sur ce qui ne bouge pas (`userData.moves` sinon). Petit gain : le gros du nœud, c'est la vie.
- **Vie cachée** : bêtes lointaines masquées (60 m, 25 m pour les insectes et les poissons), et non animées une fois masquées.
- **Grille 4 m** pour le sol sous les pieds (`under`) au lieu de parcourir 2645 solides : 29,5 → 0,8 µs.
- Le lissage ne coûte rien au GPU sur le Mac. Les cuissons partent dans un pool de workers (`lisse-travail.js`).
- **Triangles minuscules (06/12, portable)** :
  - à la fontaine, ≈ 30 000 pierres instanciées de 108 triangles (coins arrondis), soit > 4 M de triangles à l'écran, presque tous de la taille d'un pixel ;
  - le décor y coûte 14 ms sur le portable, contre 6 en campagne ;
  - toutes les pierres en boîte de 12 triangles (borne haute) : −4,5 ms à la fontaine, −2,8 ms en moyenne ;
  - ✗ bascule par instance dans le vertex shader (pierre lointaine jetée hors de l'écran) : **aucun gain**. Ce qui coûte sur cet iGPU, c'est de traiter les sommets, et une pierre jetée passe quand même ses 108 triangles dans le vertex shader ;
  - ✅ **LOD par bloc de 16 m** (`kit.instances` `far`, `LOD_D` = 30 m, `LOD_CELL` = 16) : chaque bloc existe en version arrondie et en boîtes, et `frame()` n'envoie que l'une des deux selon la distance du bloc. Résultat : fontaine −2,3 à −2,8 ms, rue −2 à −2,6, porte −2, moyenne −1,8 ms (65 % de la borne), image identique à l'œil (`?lod=0` pour comparer).
- **Leçon : sur un iGPU, ne pas envoyer les sommets.** Rejeter un objet dans le shader ne fait rien gagner ; il faut le retirer du draw call (count, visibilité, autre bloc).
- ✗ BatchedMesh : ANGLE Metal dessine chaque copie à part (GPU ×2).
- ✗ Déplier plus de props (`unfold` 10 000) : −0,3 à −0,5 ms pour +58 Mo de géométrie.
- ✗ Ombres du décor fixe en cache : la recopie coûte ce que coûtait le décor.
- ✗ LOD des pierres mesuré sur le Mac : −0,2 à −0,5 ms seulement. Mais le portable est limité autrement : à remesurer là (voir ci-dessus).
- ✗ Le miroir de l'étang (re-rendu de la scène) : 1,3 à 7 ms, retiré. Un reflet bon marché serait en espace écran, ou une sonde précuite.
- Écartés pour l'instant :
  - imposteurs, HLOD : −1,5 ms au mieux ;
  - occultation précalculée (PVS) : −1 à −3 ms en borne haute, gardée pour plus tard.
- Mettre une instance à l'échelle 0 **ne retire pas** son coût en sommets : le vertex shader tourne quand même. Il faut réduire `count`.

## 5. Réglages du rendu (portable, 06/12, 5 scènes, ms par image)

| Réglage | Gain mesuré |
|---|---|
| MSAA (antialias) coupé | −2 ms (43,4 → 41,4) ; 07/12 −1,7 ms en moyenne ; gardé (user 07/12) |
| Carte d'ombre 4096² → 2048² | −1 ms |
| Les deux | −2 ms |
| Monde non lissé (`?lisse=0`) | +6 ms : le lissage soudé est **plus** léger (moins de triangles) |

Ce ne sont pas les gros leviers sur un iGPU : il faut d'abord réduire les triangles minuscules et les pixels raymarchés.

## 6. CPU

- Profil en ville, CPU ×4 :
  - 64 % dans la soumission du rendu de three (~800 appels) ;
  - 12 % dans `updateMatrixWorld` ;
  - 9 % dans le HUD.
- **Mode léger** automatique, quand la part CPU dépasse 3/4 du budget : ombres 1 image sur 4, brouillard ×0,7, petite vie ×0,5, HUD une image sur 2. Gain : −16 % de CPU.
- HUD, cartes (06/12) : les canvas des cartes ont la taille affichée × densité d'écran (la carte du monde dessinait 440² pour 170 px, la carte proche 720² pour 360), dessinés dans leurs unités par un `setTransform` ; visages et noms précuits une fois par taille (plus de `clip`, de portrait réduit ni de filtre gris par image) ; cartes à 20 Hz.
  - Mesuré sur le portable : seulement −0,45 ms (40,65 → 40,2, deux A/B). J'avais estimé 1,5–3 ms : le canvas 2D coûte peu au GPU, le coût « HUD » de l'audit est surtout ailleurs (DOM). Leçon : mesurer la partie seule avant d'estimer.
  - Piège : un code qui teste « hors du canvas » avec `canvas.width` casse quand le canvas n'a plus la taille de ses unités (les drapeaux des monuments disparaissaient) : prendre `canvas.width / getTransform().a`.
- Écran à 120 Hz : une image au-dessus de 8,3 ms fait empiler ~5 images à Chrome, et chaque `readPixels` (la visée) attend toute la file. Correction : un fence par image ; on ne dessine pas tant que la précédente n'est pas finie.

## 7. Chargement

- `src/chargement.js` : un seul écran pour tout, testé, réutilisable.
  - Étapes pesées par les temps de la dernière fois (localStorage), à froid ou à chaud, avec le texte du shader comme clé.
  - La barre ne recule jamais.
  - `programme()` et `gpuFini()` rendent la main au fil principal.
- Calibration bornée : mesure par paquets de 4 images, au plus 20 images ou 0,8 s. Sur le portable, une image de 300 ms faisait 25 s de chargement.
- Sur le portable, l'étape « territoires » attend derrière les compilations sur le GPU : 61 s à froid, 4,7 s à chaud.
- Portable à froid (07/12, après le correctif du gel) : 118 s = shaders 73 s, réglage (calibration) 19,8 s, lissage 11,3 s, modèles 6,2 s, territoires 4,9 s, monstres 1,6 s, vie 0,7 s. Les shaders seuls font 62 %, le calcul du monde 21 %.
- Partage d'une image (portable, pixels ×0,6, 07/12) : CPU logique 1,4–3,3 ms, CPU rendu (three + appels WebGL) 5,7–15,2 ms, GPU attendu 9,5–43,6 ms. Le GPU fait 57 à 70 % de l'image.

## 8. Calibration au chargement

- Un seul levier : le rapport de pixels, modélisé par a + b·r², par pas de 0,05.
  - Plancher : ×0,6.
  - Mesuré sur le **pire cas** mis en scène : 8 héros dont 4 mourants, le R le plus cher en vol, la caméra de mort.
- Refaite à chaque chargement, rien n'est gardé.
- Sur le portable, même le plancher reste au-dessus du budget (×0,6 : ≈ 130 ms dans le pire cas). C'est le contenu qu'il faut alléger.

## 9. Outils de mesure (à refaire dans le prochain jeu)

- **Audit `?debug` (perf.js)** : 5 scènes fixes × 12 catégories (decor, veg, eau, ciel, vie, monstres, heros, morts, pattes, fx, ombres, hud). Chaque partie est coupée tour à tour, avec le bruit affiché. C'est l'outil n°1.
- Boucle de rendu hors vsync (MessageChannel) + `readPixels` d'un pixel : le débit réel, en images/s.
- `perfCalls()` : appels de dessin par passe, partie et objet.
- `bench()` (POC), `benchParts()` : ms par passe. Ne comparer que dans une même scène.
- Mesures par image sur la machine cible, scripts Playwright via CDP à travers un tunnel SSH :
  - temps, part JS, ombres dessinées ou non, ramasse-miettes (chute du tas), programmes compilés ;
  - triangles par catégorie et par distance (frustum refait à la main).
- Pièges :
  - masquer des maillages puis appeler `bench()` ment, car `frame()` réaffiche les chunks : mesurer avec `R.render` direct ;
  - la machine chauffe sur les longues séries ;
  - sur Linux, fermer le dernier onglet ferme Chrome.
