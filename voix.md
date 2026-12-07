# Tohu-Bohu : les voix de l'intro et de la fin (propositions du 06/12)

Demande : « trouver des voix cartoons pour chaque perso … des dialogues un peu moins enfantins, un peu plus acides comme les premiers Fallout. Pour la fin aussi. Ce serait vraiment cool si on n'avait pas besoin de ces bulles. Par contre pas de voix synthétique. »

✅ **Construit le 06/12** (`maquettes/cine.js`) avec les répliques choisies : le traducteur de la Fontaine (glyphes tohubiens tracés à la plume de chaque espèce, puis traduits mot à mot ; version polie rayée, vrai mot, ajout après « | »), notes grises entre crochets, bulles dessinées à la main (contour d'encre, liseré à la couleur de l'équipe, respiration, queue en virgule vers la bouche, disparition en « pouf »), cartons de film muet (sépia pour l'intro), et deux charabias humains CC0 de Freesound accélérés ou ralentis par espèce : `sons/bruits/charabia-0.mp3` (« Female Gibberish », cloyen, 800349) et `charabia-1.mp3` (« Old man gibberish sound effect », Mastersoundboy2005, 763331), crédités dans `credits.json`. Sans eux, le babil synthétisé (`sons.babil`) reprend. Intro longue ≈ 53 s à 4 équipes (Espace passe), fin ≈ 20 s. Le même jour, les persos parlent « en mode monkey » (phrases simplettes, même sens) : intro 49,5 s ; les répliques ci-dessous sont les versions d'avant. Le texte ci-dessous reste comme trace des propositions.

✅ **Changé le 06/12 au soir : plus de traduction.** « finalement on peut peut-être laisser que le narrateur et les personnages ne parlent qu'en sigles incompréhensibles sans traduction. Le narrateur se charge du contexte lui-même. » Les persos ne disent plus que des glyphes (mots de 2 à 5 signes qui arrivent avec le charabia), le traducteur, ses ratures, ses notes et ses sons `cine.mot` / `cine.raye` sont retirés. Le 2e carton devient « Les dialogues n'ont pas été traduits. Croyez-nous, c'est mieux. ». Chaque équipe a son carton avant de babiller (« La Grelotte souhaite que rien ne change. Jamais. Et que tout gèle, pour être sûre. », « Le Sablazar souhaite réchauffer les cœurs. Et les toits. Et les voisins. », « Le Rocabrupt souhaite offrir du fromage à chacun. Sur chacun, en fait. », « La Verdouille souhaite plus de biodiversité. Surtout des mouches. »). À la fin, la tirade rouge des perdants est suivie du carton « Les perdants félicitèrent les vainqueurs. Le compliment dura quatre minutes trente. ». Le son des cartons devient une page qu'on tourne (freesound CC0 457767 et 346835, adoucis).

✅ **Voix cartoon en syllabes (06/12, plus tard)** : « on pourrait utiliser les cris des perso non ? si tu altères les sons de leur voix ça peut simuler des phrases ? en tout cas faut trouver des bruitages de perso plus cartoon ». Les deux charabias humains sont remplacés par 7 voix cartoon CC0 de Freesound (`charabia-0` à `6` : goofi 109161, Male Voice « bum bum bum » 264880, Talk Monster 333476, mamie_gibberish 541663, Cartoon Phone Voice 184447, cartoon gibberish 869776, Chipmunk Telephone Gibberish 463821). `sons.charabia(v, h, d, cri, fort)` les découpe en syllabes de 75 à 145 ms prises dans les passages forts, à la hauteur de l'espèce, sur l'air d'une phrase (monte puis retombe), en mots de 2 à 5 syllabes séparés de courts silences ; 15 % des syllabes viennent du cri de l'espèce (35 % dans la tirade rouge, plus aiguë et plus hachée). Voix par espèce : `VOIX` dans `cine.js`. Intro raccourcie : les cartons « Ce soir, un vœu… » et « La fontaine souhaite bonne chance… » retirés.

✅ **Voix au choix (06/12, fin de soirée)** : « voix de la grenouille → pas bien ». 21 voix cartoon CC0 (`charabia-0..20`, noms dans `SOURCES` de `cine.js`). Le banc 7 Son, « Voix des persos », fait écouter chaque animal (source, hauteur, ▶ une phrase, ▶! en colère) ; le choix est gardé dans `tohu-voix` et lu par l'intro et la fin ; « Copier » donne le JSON à reporter dans `VOIX`.

## Les voix (pas de voix synthétique)

**C. Un charabia cartoon enregistré, façon Les Sims.** Des marmonnements humains sous licence libre (CC0) sur Freesound, un timbre par animal.

- Ça ne coûte rien, mais il faut quand même des sous-titres pour comprendre.

Ok pour les sous titre mais faudrait une fausse langue bizarre qui s'affiche en 1er et qui se "traduit" en français -&gt; des sigles bizarres apparaissent dans les bulles et y-a un effet visuel qui les "traduit" en français -&gt; j'ai déjà vu ça dans des jeux ou l'n incarnait un perso qui etait dans une contrée etrangère et il avait un "traducteur automatique" ; ça pourrait en ce sens justifier de mettre des bruits cartoons pour les voix et donc pas des mots en français.

On ne se passe pas des bulles du coup mais faut que ces bulles soient super jolies / "lechées"

## Le ton « acide »

Le modèle, ce sont les actualités des années 50 de Fallout : un narrateur enjoué qui annonce des horreurs, avec des personnages blasés.

### Intro

- *Narrateur* : « Tohubourg. Capitale abandonnée depuis cent ans. Climat doux, vue imprenable, taux de survie : nul. »
- *Narrateur* : « Ce soir, la fontaine exauce un vœu. Un seul. Les perdants serviront de décor. »
- *Moumoute* : « Un monde gelé. Plus de guerre, plus de bruit. Plus personne, en fait. » *Glagla* : « Le calme, enfin. »
- *Fenfen* : « Tout griller. C'est pas de la haine, on aime le croustillant. » *Feufeu* : « Et ça désinfecte. »
- *Boumboum* : « Des montagnes de fromage. De quoi ensevelir une ville. » *Houhou* : « Ça tombe bien, on en a une. »
- *Croacroa* : « Des mouches. Des milliards. » *Pinpin* : « On s'habitue à tout. Même aux carottes. »
- *Narrateur* : « Huit héros. Un vœu. Aucune assurance. »

### Fin

Une conclusion du narrateur par vœu :

- Grelotte : « Le monde gela. Les historiens le décrivent comme frais. »
- Sablazar : « Tout fut grillé. Le monde sentit bon. Brièvement. »
- Rocabrupt : « Il plut du fromage quarante jours. On appela ça le Grand Affinage. »
- Verdouille : « Les mouches gagnèrent. Les carottes aussi. Les autres, moins. »

Puis une réplique de gagnant et une de perdant :

- Un gagnant : « On a gagné. Quelqu'un a vu mes orteils ? »
- Un perdant : « J'aurais dû choisir la Verdouille. »



## À trancher

1. Quelle option pour les voix (A, B, C ou D) ? Si c'est A, qui peut enregistrer ? C.
2. Ce ton, ou plus acide encore ? oui plus acide et plus subtil. ça passe ça "Le monde gela. Les historiens le décrivent comme frais." c'est un euphemisme c'est un peu amusant. Mais surprends moi et fais plus plus acide et plus subtil

---

## Réponse du 06/12 : la langue des bêtes et son traducteur

Rien n'est encore construit. Tout ce qui suit est à valider.

### L'idée qui tient tout

Les animaux parlent **le tohubien**. Ce sont des glyphes à l'écran et un charabia cartoon à l'oreille.

Ce qui traduit, c'est **la fontaine**. Le premier carton l'annonce : *« Traduction offerte par la Fontaine. Fidélité non garantie. »*

C'est de là que vient l'acide. Le traducteur est poli : il écrit d'abord une version diplomatique, puis se corrige et laisse la vraie phrase. Le joueur voit l'euphémisme et la vérité, l'un après l'autre. C'est la mécanique de « les historiens le décrivent comme frais », mais en direct.

Le traducteur ajoute parfois une petite note grise en italique, comme un sous-titrage sérieux qui ne comprend pas l'humour :

- [sarcasme détecté]
- [traduction adoucie]
- [intraduisible]
- [rire nerveux]

Ce sont les notes qui font l'humour subtil. Il en faut peu : une ou deux par scène.

### L'effet de traduction, dans la bulle

1. La bulle s'ouvre, avec un écrasement puis un rebond. Elle se remplit de glyphes tohubiens tracés à la main, à l'encre de la couleur de l'animal. En même temps, on entend le charabia et la tête bouge au rythme du son.
2. Après 0,6 s, une lueur de fontaine (crème, filets d'eau) balaie la bulle de gauche à droite. Chaque glyphe touché tremble, se retourne comme une carte et devient une lettre française. Un petit « tic » cristallin accompagne chaque mot.
3. Le gag, si la réplique en a un : un mot de la version polie se raye d'un trait d'encre qui tremble. Le vrai mot pousse à sa place, en glyphes, puis il est traduit à son tour.
4. La note grise apparaît en dernier, en dessous, plus petite.

### Les glyphes

On les dessine nous-mêmes, sans police payante. Environ 30 signes faits de 2 ou 3 traits irréguliers, jamais symétriques, dans l'esprit de la herse.

Une même phrase donne toujours les mêmes glyphes : si une réplique revient, elle est écrite pareil, comme une vraie langue.

Chaque animal garde le même alphabet, mais avec son propre coup de plume :

- le morse anguleux et givré ;
- le varan avec des boucles de flamme ;
- la chouette avec des plumes ;
- et ainsi de suite.

### Des bulles « léchées »

- Pas de rectangle arrondi en CSS : une forme tracée à la main, un peu bancale, différente à chaque réplique. Elle a un trait d'encre épais, un fond crème, un liseré de la couleur de l'équipe et une ombre portée douce.
- La queue de la bulle suit la bouche de celui qui parle à chaque image, même quand la caméra tourne.
- Pendant qu'elle reste ouverte, la bulle respire (±2 %). Elle se ferme dans un petit nuage.
- Le texte français est en Shantell Sans, déjà dans le jeu. Le mot qui compte est un peu plus gros ou un peu penché, à la main.
- Une seule bulle à la fois par plan, avec plus de temps pour lire que maintenant : au moins 1,2 s après la fin de la traduction.

### Les voix : du charabia (C)

- Des marmonnements humains CC0 de Freesound, un timbre par espèce en jouant sur la vitesse et la hauteur. C'est un vrai enregistrement transformé, pas une voix de synthèse.
- Le narrateur n'a pas de voix : ses phrases passent en cartons de film muet, avec un grésillement de gramophone et la musique décalée. Le narrateur enjoué des années 50, on le lit au lieu de l'entendre.
- Un « tic » cristallin par mot traduit, et un froissement pour le mot rayé.

### Les répliques, plus acides et plus subtiles

La flèche → sépare la version polie de la traduction corrigée.

**Intro**

- *Carton* : « Tohubourg. Cent ans sans un habitant. Les agents immobiliers parlent d'un fort potentiel. »
- *Carton* : « Ce soir, la fontaine exauce le vœu d'une équipe. Les autres participeront aussi, d'une certaine façon. »
- *Moumoute* : « Nous voulons apaiser le monde. » → « Nous voulons ~~apaiser~~ congeler le monde. »
  - *Glagla* : « Le silence, c'est reposant. Surtout le définitif. » [ton : sincère]
- *Fenfen* : « Nous voulons réchauffer les cœurs. » → « Nous voulons réchauffer les cœurs. Et les toits. Et les voisins. »
  - *Feufeu* : « À point. On n'est pas des sauvages. »
- *Boumboum* : « Nous voulons nourrir le monde. » → « Nous voulons ~~nourrir~~ ensevelir le monde. Sous le fromage. »
  - *Houhou* : « Au-delà d'un mètre, on appelle ça du relief. »
- *Croacroa* : « Nous voulons plus de biodiversité. » → « Nous voulons plus de ~~biodiversité~~ mouches. Seulement des mouches. »
  - *Pinpin* : « Et des carottes pour ceux qui restent. » [traduction adoucie]
- *Carton* : « Huit candidats. Un vœu. La fontaine décline toute responsabilité. »

**Fin : le carton du narrateur, par vœu exaucé**

- Grelotte : « Le monde gela. Les historiens le décrivent comme frais. » (gardé) -&gt; t'as mieux sinon pas grave on garde
- Sablazar : « Le monde fut grillé à point. La critique salua la cuisson, à titre posthume. » -&gt; super
- Rocabrupt : « Il tomba du fromage quarante jours. Les survivants ne mangent plus que du pain. » -&gt; autre idée ?
- Verdouille : « Les mouches héritèrent de la Terre. Elles ne l'ont pas encore remarqué. » -&gt; bien

**Fin : les gagnants (une réplique)**

- Grelotte : « C'est calme. Exactement ce qu'on voulait. Je crois. » -&gt; t'as mieux ?
- Sablazar : « Ça sent bon. C'est normal que ça crie encore ? » -&gt; génial
- Rocabrupt : « On en a pour cent ans. Minimum. Au secours. » [enthousiasme détecté] -&gt; t'as mieux ?
- Verdouille : « Elles m'aiment bien. Elles m'aiment trop. » -&gt; bien

**Fin : les perdants**

Le gag tient au traducteur, qui hésite :

- « Bravo. C'est mérité. » → « Bravo. » [sarcasme détecté] -&gt; correct -&gt; t'as mieux ?
- « Nous acceptons la défaite avec dignité. » → « ~~dignité~~ rancune. » -&gt; génial
- « … » → [intraduisible] (un glyphe énorme qui tremble, puis le traducteur renonce) -&gt; bonne idée si tu arrrives a correctement transmettre l'idéeÒ

### Ce que ça coûte à construire

Tout tient dans `cine.js`, sans toucher au jeu :

- les glyphes : un tracé SVG par signe, généré une fois ;
- la bulle tracée à la main et sa queue qui suit la bouche ;
- l'effet de traduction et le mot rayé ;
- les cartons du narrateur ;
- le charabia : 8 timbres tirés de 2 ou 3 enregistrements CC0.

## Il faut environ une grosse session. Le seul vrai risque est de trouver un bon charabia CC0. Si on ne le trouve pas, on garde les cris actuels de chaque animal, rythmés syllabe par syllabe.

## Variantes du 06/12 : 5 propositions par ligne à revoir

Il y a 5 propositions nouvelles pour chaque ligne marquée « t'as mieux ? », « autre idée ? » ou « correct ». Les répliques notées « super », « génial » ou « bien » restent telles quelles. Coche ta préférée, ou garde la version actuelle (notée « actuel »).

### Fin, carton du narrateur : Grelotte (actuel : « Le monde gela. Les historiens le décrivent comme frais. »)



- **D.** « Le monde gela. On parle depuis d'une époque de grand calme. On en parle peu. »



### Fin, carton du narrateur : Rocabrupt

- **C.** « Le monde fut enseveli sous le fromage. Les archéologues du futur le classeront parmi les pâtes dures. »

### Fin, gagnants : Grelotte (actuel : « C'est calme. Exactement ce qu'on voulait. Je crois. »)

- **A.** « On a gagné. J'aimerais le dire à quelqu'un. »

### Fin, gagnants : Rocabrupt (actuel : « On en a pour cent ans. Minimum. Au secours. »)



- **B.** « Le premier qui dit "ça pue" retourne à la mine. »



### Fin, perdants : le traducteur hésite (actuel : « Bravo. C'est mérité. » → « Bravo. » [sarcasme détecté])

- **A.** « Félicitations aux vainqueurs. » → « Félicitations aux ~~vainqueurs~~ tricheurs. »



### Fin, perdants : l'« intraduisible », 5 façons de faire passer l'idée

Le joueur doit comprendre tout de suite : « il a dit quelque chose d'horrible, et la fontaine refuse de le traduire ».



- **C.** Une longue tirade de glyphes, traduite d'un coup en un seul mot poli, « Bravo. », avec la note « [4 minutes 30 de jurons, résumées] ».



Ma recommandation : C pour l'intraduisible. C'est le plus clair (le contraste tirade/« Bravo. » se comprend sans lire la note) et le plus acide. Il remplacerait alors la ligne « Bravo » actuelle, et on garderait A ou B des perdants pour le deuxième perdant.

### Intro, 1er carton (actuel : « Tohubourg. Cent ans sans un habitant. Les agents immobiliers parlent d'un fort potentiel. »)



- **D.** « Tohubourg, ville fantôme. Même les fantômes sont partis. »



### Intro, le carton du traducteur (actuel : « Traduction offerte par la Fontaine. Fidélité non garantie. »)

### on garde « Traduction offerte par la Fontaine. Fidélité non garantie. »

### Intro, le carton du vœu (actuel : « Ce soir, la fontaine exauce le vœu d'une équipe. Les autres participeront aussi, d'une certaine façon. »)



- **D.** « Ce soir, un vœu sera exaucé. La fontaine tient à préciser qu'elle ne juge pas. Elle exécute. »



### Intro, dernier carton (actuel : « Huit candidats. Un vœu. La fontaine décline toute responsabilité. »)



- **D.** « La fontaine souhaite bonne chance à tous. Elle ne le pense que pour une équipe. »



### Intro, Moumoute (actuel : « Nous voulons ~~apaiser~~ congeler le monde. »)



- **D.** « Nous voulons que le monde reste comme il est. » → « …comme il est. Pour toujours. Bien conservé. » [traduction adoucie]



### Intro, Glagla (actuel : « Le silence, c'est reposant. Surtout le définitif. » [ton : sincère])



- **D.** Deux glyphes seulement → « Je soutiens sans réserve ce projet de refroidissement définitif de la population. » [traduction littérale] (le gag est dans l'écart entre les deux glyphes et la longue phrase)



### Intro, Fenfen (actuel : « Nous voulons réchauffer les cœurs. Et les toits. Et les voisins. »)

on garde « Nous voulons réchauffer les cœurs. Et les toits. Et les voisins. »

### Intro, Feufeu (actuel : « À point. On n'est pas des sauvages. »)

on garde « À point. On n'est pas des sauvages. »

### Intro, Boumboum (actuel : « Nous voulons ~~nourrir~~ ensevelir le monde. Sous le fromage. »)

- **A.** « Nous voulons offrir un plateau de fromages à chacun. » → « …un plateau de fromages ~~à chacun~~ sur chacun. Quatre cents mètres d'épaisseur. »

### Intro, Houhou (actuel : « Au-delà d'un mètre, on appelle ça du relief. »)



- **B.** « On a voté. C'était serré : deux voix contre zéro. »



### Intro, Croacroa (actuel : « Nous voulons plus de ~~biodiversité~~ mouches. Seulement des mouches. »)

on garde « Nous voulons plus de ~~biodiversité~~ mouches. Seulement des mouches. »

### Intro, Pinpin (actuel : « Et des carottes pour ceux qui restent. » [traduction adoucie])



- **E.** « Et des carottes. Les mouches, c'est pour lui. »