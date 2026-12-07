// La musique, jouée sur place (Web Audio ; user 04/12 : « une musique par région … commence par une musique », d'après Outcast).
// De vrais instruments enregistrés, pas de synthé (user 04/12 : « éviter le coté synthé ») : VSCO 2 CE (CC0, sans attribution), dans sons/musique/<instrument>-<midi>.mp3.
// Deux couches calées sur la même grille, calme et combat : la couche combat monte quand un ennemi approche et redescend après un temps calme.
// Un thème par région, chacun son identité (user 04/12 : « essaies une identité différente/distincte ») ; ses instruments ne se chargent qu'en y entrant. Coupée par localStorage muted=1 (les tests) ; le joueur la règle au panneau ♪ (plus de touche U ni de « coupée » retenue : user 05/12, elle restait coupée sans qu'on sache pourquoi).
const MANIFESTE = { // les notes enregistrées (midi ; les percussions : leurs frappes 0, 1, …) ; une note manquante = la plus proche, accordée
  basson: [34, 38, 41, 45, 48, 51, 55, 60, 64], cbpizz: [28, 31, 34, 38, 42, 45, 49, 52], cbspic: [34, 36, 38, 40, 42, 44, 45, 49, 52], cbsus: [34, 36, 38, 40, 42, 44, 45], cc: [0, 1, 2, 3],
  clar: [50, 53, 58, 62, 65, 70, 74, 77, 82, 86, 90], clarstac: [50, 53, 58, 62, 65, 70, 74, 77, 82, 86, 89], claves: [0], cloches: [0, 1, 2, 3], cor: [46, 50, 53, 57, 60, 74, 77],
  corstac: [39, 43, 46, 50, 53, 57, 60, 74], crotale: [0], cymbale: [0, 1], doum: [0, 1], enclume: [0, 1], flute: [69, 72, 76, 81, 84], gc: [0, 1], glissando: [43, 49, 55],
  glock: [79, 84, 91, 96, 103, 108], gong: [0, 1], grandtambour: [0, 1], grelots: [0, 1], guiro: [0, 1], harpe: [62, 65, 69, 72, 76, 79, 83, 86, 89, 93, 95, 98, 101],
  hautbois: [58, 62, 65, 70, 74, 77, 82, 86, 89], hbstac: [58, 62, 65, 70, 74, 77, 82, 86, 89], logdrum: [0, 1], marimba: [41, 48, 55, 59, 65, 72, 79, 83, 89, 96],
  piano: [21, 25, 29, 33, 37, 41, 45, 49, 53, 57, 61, 65, 69, 73, 77, 81, 85, 89, 93, 97, 101, 105, 109], piccolo: [82, 91, 94, 103, 106], tamb: [0, 1, 2], tambour: [0, 1], tar: [0, 1], tek: [0, 1, 2],
  tenor: [0, 1, 2], timbale: [29.84, 37.33], trbstac: [34, 41, 46, 53, 58, 62, 65], trbsus: [34, 37, 41, 46, 50, 53, 60, 63], triangle: [0, 1], trpsourd: [58, 62, 67, 70, 74, 77, 81],
  trpstac: [53, 57, 60, 63, 67, 70, 74, 77, 81, 84], tuba: [29, 34, 39, 46, 50, 53], tubastac: [34, 39, 46, 50, 53], vcpizz: [36, 40, 43, 47, 50, 53, 57, 60, 64, 67],
  vcspic: [53, 57, 60, 64, 67, 71, 74, 77], vcsus: [36, 40, 43, 47, 50, 53, 57, 60], vctrem: [36, 40, 43, 47, 50, 53, 57, 60, 64, 67], vla: [48, 50, 52, 55, 59, 62, 65, 69, 72, 76],
  vlapizz: [55, 59, 62, 65, 69, 72, 76, 79], vlaspic: [69, 72, 76, 79, 83, 86], vlnpizz: [55, 59, 62, 66, 69, 72, 76, 79, 83, 86], vlnspic: [55, 59, 62, 66, 69, 72, 76, 79, 83, 86],
  vlnsus: [62, 66, 69, 72, 76, 79, 83, 86], xylo: [67, 72, 79, 84, 91, 96, 103, 108],
};
const HOLD = 6, FADE_IN = 0.8, FADE_OUT = 3; // le combat reste HOLD s après le dernier ennemi proche, monte en FADE_IN s, retombe en FADE_OUT s

// Un thème : bpm (à la noire), pas (doubles croches par mesure : 16 en 4/4, 12 en 3/4 ou 6/8), 8 mesures (chords, bass, melody en [croche, note, durée en croches]),
// voix { clé: { nom, inst (un ou plusieurs instruments du manifeste : la note la plus proche parmi eux), combat (sur la couche combat), gain, att, rel, pan, dur } },
// et step(v, t, mesure, pas, tour, rnd) qui pose les notes : v.<voix>(t, note ou frappe, vélocité, { dur, pan, from }), v.beat = une noire en secondes.

// ---- la Grelotte (le froid) : ré mineur, 80 ; harpe et glockenspiel, nappe de cordes, flûte au-dessus ; au combat, cordes et contrebasse spiccato en 3+3+2, grosse caisse, timbales et cors
const GRELOTTE = {
  bpm: 80, pas: 16,
  chords: [[50, 57, 60, 64, 65], [46, 53, 57, 62, 65], [41, 48, 57, 60, 64], [48, 55, 62, 64, 67], [50, 57, 62, 65, 69], [43, 50, 58, 62, 65], [46, 53, 58, 62, 69], [45, 52, 57, 61, 64, 67]], // Dm9, Sib7M, Fa7M, Do sus2, Rém, Solm7, Sib7M, La (sa sensible do#, qui relance la boucle)
  bass: [38, 34, 41, 36, 38, 43, 34, 33],
  melody: [
    [[0, 69, 3], [3, 74, 1], [4, 76, 2], [6, 77, 2]], [[0, 76, 3], [3, 74, 1], [4, 69, 4]], [[0, 72, 2], [2, 69, 1], [3, 72, 1], [4, 76, 4]], [[0, 74, 6], [6, 72, 2]],
    [[0, 69, 2], [2, 74, 1], [3, 77, 1], [4, 81, 4]], [[0, 79, 2], [2, 77, 2], [4, 74, 2], [6, 70, 2]], [[0, 69, 3], [3, 77, 1], [4, 76, 2], [6, 74, 2]], [[0, 73, 6]],
  ],
  voix: {
    pad: { nom: "Nappe de cordes", inst: ["vcsus", "vla", "vlnsus"], gain: 2, att: 0.7, rel: 1.6 },
    bass: { nom: "Contrebasse tenue", inst: "cbsus", gain: 1.5, att: 0.2, rel: 1 },
    bell: { nom: "Harpe", inst: "harpe", gain: 4 },
    glock: { nom: "Glockenspiel", inst: "glock", gain: 4 },
    flute: { nom: "Flûte", inst: "flute", gain: 2.5, att: 0.05, rel: 0.35, pan: 0.1 },
    horn: { nom: "Cor (mélodie)", combat: true, inst: "cor", gain: 1.5, att: 0.06, rel: 0.4, pan: -0.15 },
    strings: { nom: "Cordes spiccato", combat: true, inst: ["vcspic", "vlaspic"], gain: 2, pan: 0.25 },
    contrebasse: { nom: "Contrebasse spiccato", combat: true, inst: "cbspic", gain: 1.6, pan: -0.05 },
    taiko: { nom: "Grosse caisse", combat: true, inst: "gc" },
    timpani: { nom: "Timbales", combat: true, inst: "timbale", pan: -0.2 },
    shaker: { nom: "Grelots", combat: true, inst: "grelots", gain: 3, dur: 0.05, att: 0.002, rel: 0.07, pan: 0.35 },
    brass: { nom: "Cors (accords)", combat: true, inst: "cor", gain: 1.5, att: 0.35, rel: 0.7 },
  },
  step(v, t, bar, s, loop, rnd) {
    const ch = this.chords[bar], root = this.bass[bar], e = s / 2, b = v.beat, sing = loop % 2 === 0; // la flûte chante un tour sur deux, l'autre laisse la place à la harpe
    if (s === 0) { for (const m of ch) v.pad(t + rnd() * 0.04, m, 0.05, { dur: 4 * b, pan: (m - 58) / 40 }); v.bass(t, root, 0.16, { dur: 4 * b }); }
    if (s % 2 === 0) {
      const top = ch.slice(-4).map((m) => m + 12), k = [0, 2, 1, 3, 2, 3, 1, 2][e];
      if ((sing ? [0, 3, 6].includes(e) : rnd() > 0.2) && !(bar === 7 && e > 4)) v.bell(t + rnd() * 0.01, top[k], sing ? 0.05 : 0.07, { pan: e % 2 ? 0.35 : -0.35 });
      for (const [at, m, d] of this.melody[bar]) if (at === e) { if (sing) v.flute(t, m, 0.11, { dur: (d * b) / 2 }); v.horn(t, m - 12, 0.13, { dur: (d * b) / 2 }); }
    }
    if (s === 8 && rnd() < 0.3) v.glock(t + rnd() * 0.3, [86, 89, 91, 93, 96][Math.floor(rnd() * 5)], 0.025, { pan: rnd() * 1.4 - 0.7 }); // un cristal qui tinte, au hasard
    // combat
    const accent = [0, 6, 12].includes(s);
    v.strings(t + rnd() * 0.008, root + 24 + [0, 0, 12, 0, 7, 0, 12, 0, 0, 0, 12, 0, 10, 0, 7, 0][s], (accent ? 0.16 : 0.08) * (0.85 + rnd() * 0.3));
    if (s % 2 === 0) v.contrebasse(t + rnd() * 0.006, root + (s === 10 ? 7 : s === 14 ? 12 : 0), (accent ? 0.5 : 0.28) * (0.9 + rnd() * 0.2)); // la basse du combat (user 04/12 : « un peu de basse en combat »)
    if (accent) v.taiko(t, s === 0 ? 1 : 0, s === 0 ? 0.4 : 0.26);
    if (s === 0 && bar % 2 === 0) v.timpani(t, root, 0.32);
    if (bar === 7 && s >= 8) v.timpani(t, root + 7, 0.05 + (s - 8) * 0.02); // le roulement qui relance
    v.shaker(t, rnd() < 0.5 ? 0 : 1, [0.35, 0.1, 0.5, 0.12][s % 4] * 0.12, { from: rnd() * 0.6 }); // un éclat pris au hasard dans la secousse
    if (s === 0) for (const m of ch.filter((m) => m >= 50 && m <= 66).slice(0, 3)) v.brass(t, m, bar % 4 === 0 ? 0.12 : 0.08, { dur: 4 * b - 0.5 });
  },
};

// ---- le Sablazar (le désert) : ré hijaz (ré mib fa# sol la sib do), 92 ; la caravane : un luth (cordes pincées) sur un bourdon de violoncelles, le tar en maqsum, un hautbois de charmeur au 2e tour ;
// au combat, la darbouka serrée, tambourin, contrebasse pincée sur la seconde mineure, violons qui courent la gamme, trombones
const SABLAZAR = {
  bpm: 92, pas: 16,
  chords: [[50, 54, 57], [51, 55, 58], [50, 54, 57], [43, 50, 55, 58], [48, 51, 55], [51, 55, 58], [50, 54, 57], [50, 54, 57, 60]], // Ré, Mib, Ré, Solm, Dom, Mib, Ré, Ré7
  bass: [38, 39, 38, 43, 36, 39, 38, 38],
  melody: [
    [[0, 69, 2], [2, 70, 1], [3, 69, 1], [4, 66, 2], [6, 67, 1], [7, 66, 1]], [[0, 63, 3], [3, 66, 1], [4, 67, 2], [6, 70, 2]], [[0, 69, 4], [4, 72, 2], [6, 70, 2]], [[0, 67, 3], [3, 70, 1], [4, 74, 4]],
    [[0, 72, 2], [2, 75, 2], [4, 74, 1], [5, 72, 1], [6, 70, 2]], [[0, 70, 2], [2, 67, 2], [4, 66, 2], [6, 63, 2]], [[0, 62, 1], [1, 63, 1], [2, 66, 1], [3, 67, 1], [4, 69, 4]], [[0, 70, 1], [1, 69, 1], [2, 66, 1], [3, 63, 1], [4, 62, 4]],
  ],
  gamme: [62, 63, 66, 67, 69, 70, 72, 74, 75, 78, 79, 81, 82, 84, 86, 87],
  voix: {
    bourdon: { nom: "Bourdon de violoncelles", inst: "vcsus", gain: 2, att: 1.2, rel: 2 },
    oud: { nom: "Luth (cordes pincées)", inst: ["vcpizz", "vlapizz"], gain: 1, pan: -0.2 },
    hautbois: { nom: "Hautbois", inst: "hautbois", gain: 1, att: 0.05, rel: 0.3, pan: 0.15 },
    tar: { nom: "Tar", inst: "tar", gain: 1, pan: -0.3 },
    crotale: { nom: "Crotales", inst: "crotale", gain: 1, pan: 0.4 },
    doum: { nom: "Darbouka (doum)", combat: true, inst: "doum", gain: 0.45, pan: -0.1 },
    tek: { nom: "Darbouka (tek)", combat: true, inst: "tek", pan: 0.2 },
    tamb: { nom: "Tambourin", combat: true, inst: "tamb", pan: 0.4 },
    contrebasse: { nom: "Contrebasse pincée", combat: true, inst: "cbpizz", gain: 0.45 },
    violons: { nom: "Violons spiccato", combat: true, inst: "vlnspic", pan: 0.25 },
    trombones: { nom: "Trombones", combat: true, inst: "trbstac", pan: -0.15 },
    hbstac: { nom: "Hautbois piqué", combat: true, inst: "hbstac", pan: 0.15 },
  },
  step(v, t, bar, s, loop, rnd) {
    const ch = this.chords[bar], root = this.bass[bar], e = s / 2, b = v.beat, sing = loop % 2 === 1; // le premier tour, le luth seul ; le hautbois entre au second
    if (s === 0) { v.bourdon(t, 38, 0.1, { dur: 4 * b }); v.bourdon(t, 45, 0.06, { dur: 4 * b }); if (bar % 2 === 0) v.crotale(t, 0, 0.18); }
    if (s % 2 === 0) {
      if ([0, 4].includes(e)) v.tar(t, 0, e ? 0.25 : 0.35); // maqsum : doum tek . tek doum . tek .
      if ([1, 3, 6].includes(e)) v.tar(t, 1, 0.13);
      if (!(sing && e % 2)) v.oud(t + rnd() * 0.012, ch[[0, 1, 2, 1, 2, 1, 0, 1][e] % ch.length] + (bar === 3 ? 0 : 12), e % 4 === 0 ? 0.3 : 0.2);
      for (const [at, m, d] of this.melody[bar]) if (at === e) sing ? v.hautbois(t, m, 0.3, { dur: (d * b) / 2 }) : v.oud(t, m, 0.4, { pan: 0.1 });
    }
    // combat
    if (s === 0 || s === 8) v.doum(t, s ? 0 : 1, s ? 0.45 : 0.6);
    if ([2, 6, 12].includes(s)) v.tek(t, 0, 0.45); else if (s % 2 && rnd() < 0.5) v.tek(t, 1 + Math.floor(rnd() * 2), 0.12 + rnd() * 0.1);
    if (s % 4 === 2) v.tamb(t, Math.floor(rnd() * 3), 0.25);
    const bl = { 0: 0, 3: 0, 6: 1, 8: 0, 11: 7, 14: 4 }[s]; // la seconde mineure (mib sur ré) qui fait le désert
    if (bl !== undefined) v.contrebasse(t, root + bl, s % 8 === 0 ? 0.55 : 0.4);
    if (bar % 2) v.violons(t + rnd() * 0.006, this.gamme[bar === 7 ? 15 - s : s], 0.16 + (s % 4 === 0 ? 0.08 : 0)); // la gamme qui court, en montant puis en descendant
    else if (s % 2 === 0) v.violons(t, ch[e % ch.length] + 12, s % 8 === 0 ? 0.22 : 0.13);
    if (s === 0 || s === 6) for (const m of ch.slice(0, 3)) v.trombones(t, m, s ? 0.18 : 0.26);
    if (bar === 7 && s >= 8) v.hbstac(t, s % 2 ? 75 : 74, 0.2); // le trille qui relance
  },
};

// ---- le Rocabrupt (la montagne) : mi mineur en 6/8, la noire pointée à 60 ; un appel de cor que la montagne renvoie en écho, un choral de tuba et trombones, des cloches népalaises, un tambour de bois comme un cœur ;
// au combat, le galop des tambours, grand tambour et enclume, tuba et contrebasse qui martèlent, violoncelles en trémolo, cors piqués, gong
const ROCABRUPT = {
  bpm: 90, pas: 12,
  chords: [[40, 47, 52, 55, 59], [36, 43, 52, 55, 60], [38, 45, 50, 54, 57], [40, 47, 52, 55, 59], [33, 45, 52, 57, 60], [36, 43, 52, 55, 60], [38, 45, 50, 54, 57], [35, 47, 51, 54, 59]], // Mim, Do, Ré, Mim, Lam, Do, Ré, Si
  bass: [40, 36, 38, 40, 33, 36, 38, 35],
  melody: [[[0, 59, 3], [3, 64, 2], [5, 62, 1]], [[0, 60, 2], [2, 59, 1], [3, 55, 3]], [[0, 57, 3], [3, 62, 3]], [[0, 59, 6]], [[0, 64, 3], [3, 67, 2], [5, 66, 1]], [[0, 64, 2], [2, 62, 1], [3, 60, 3]], [[0, 62, 3], [3, 66, 2], [5, 69, 1]], [[0, 66, 3], [3, 63, 3]]],
  voix: {
    cor: { nom: "Cor et son écho", inst: "cor", gain: 1.6, att: 0.08, rel: 0.6 },
    choral: { nom: "Choral (tuba, trombones)", inst: ["tuba", "trbsus"], gain: 1.3, att: 0.9, rel: 1.5 },
    cloches: { nom: "Cloches népalaises", inst: "cloches", gain: 0.9 },
    gong: { nom: "Gong", inst: "gong", gain: 0.8 },
    bois: { nom: "Tambour de bois", inst: "logdrum", gain: 0.8, pan: -0.2 },
    tambours: { nom: "Tambours", combat: true, inst: "tenor", pan: 0.15 },
    grandtambour: { nom: "Grand tambour", combat: true, inst: "grandtambour" },
    enclume: { nom: "Enclume", combat: true, inst: "enclume", gain: 0.6, pan: 0.35 },
    tuba: { nom: "Tuba piqué", combat: true, inst: "tubastac", gain: 1.3 },
    contrebasse: { nom: "Contrebasse spiccato", combat: true, inst: "cbspic", gain: 1.4 },
    trem: { nom: "Violoncelles trémolo", combat: true, inst: "vctrem", gain: 1.2, att: 0.5, rel: 0.6, pan: -0.25 },
    cors: { nom: "Cors piqués", combat: true, inst: "corstac", pan: 0.2 },
    gongc: { nom: "Gong (combat)", combat: true, inst: "gong" },
  },
  step(v, t, bar, s, loop, rnd) {
    const ch = this.chords[bar], root = this.bass[bar], e = s / 2, b = v.beat, sing = loop % 2 === 0, dot = 1.5 * b; // la noire pointée
    if (s === 0) { for (const m of ch.slice(0, 4)) v.choral(t + rnd() * 0.05, m, 0.05, { dur: 2 * dot, pan: (m - 48) / 40 }); if (bar === 0) v.gong(t, 0, 0.12); }
    if (s === 0 || s === 6) v.bois(t, s ? 1 : 0, s ? 0.1 : 0.16);
    if (s % 2 === 0 && sing) for (const [at, m, d] of this.melody[bar]) if (at === e) { const dur = (d * b) / 2; v.cor(t, m, 0.3, { dur, pan: -0.25 }); v.cor(t + 0.45, m, 0.09, { dur, pan: 0.5 }); } // l'écho de la vallée
    if (s === 6 && rnd() < (sing ? 0.3 : 0.6)) v.cloches(t + rnd() * 0.4, Math.floor(rnd() * 4), 0.15, { pan: rnd() * 1.2 - 0.6 });
    // combat
    if ([0, 4, 6, 10].includes(s)) v.tambours(t, s === 0 || s === 6 ? 1 : 0, s === 0 || s === 6 ? 0.45 : 0.25); // le galop : X . x X . x
    if (bar === 7 && s >= 6 && s % 2 === 1) v.tambours(t, 2, 0.2);
    if (s === 0 || (s === 6 && bar % 2)) v.grandtambour(t, s ? 1 : 0, s ? 0.4 : 0.6);
    if (s === 8 && bar % 2 === 0) v.enclume(t, Math.floor(rnd() * 2), 0.25);
    if ([0, 4, 6, 10].includes(s)) v.tuba(t, root + (s === 10 ? 7 : 0) + 12 * (root < 36), s % 6 === 0 ? 0.45 : 0.3);
    if (s % 2 === 0) v.contrebasse(t + rnd() * 0.006, root + 12 * (root < 36) + (s === 8 ? 7 : 0), s % 6 === 0 ? 0.5 : 0.3);
    if (s === 0) for (const m of ch.slice(1, 4)) v.trem(t, m, 0.12, { dur: 2 * dot - 0.3 });
    if ([0, 4, 6].includes(s) && bar % 2 === 0) for (const m of ch.slice(2, 4)) v.cors(t, m, s ? 0.2 : 0.3);
    if (s === 0 && bar === 0) v.gongc(t, 1, 0.3);
  },
};

// ---- la Verdouille (la campagne) : sol majeur, 112 ; la promenade : basson qui fait oum-pa, violons pincés, clarinette et marimba à tour de rôle, un piccolo qui fait l'oiseau ;
// au combat, la course-poursuite : xylophone qui dévale, caisse claire, grosse caisse, basson piqué qui saute d'octave, clarinette piquée sur l'air
const VERDOUILLE = {
  bpm: 112, pas: 16,
  chords: [[43, 55, 59, 62], [48, 55, 60, 64], [43, 55, 59, 62], [50, 54, 57, 62], [52, 55, 59, 64], [48, 55, 60, 64], [50, 54, 57, 60], [43, 55, 59, 62]], // Sol, Do, Sol, Ré, Mim, Do, Ré7, Sol
  bass: [43, 48, 43, 50, 40, 48, 50, 43],
  melody: [
    [[0, 67, 2], [2, 71, 2], [4, 74, 3], [7, 72, 1]], [[0, 71, 2], [2, 72, 1], [3, 71, 1], [4, 69, 4]], [[0, 67, 2], [2, 71, 2], [4, 74, 2], [6, 79, 2]], [[0, 78, 3], [3, 76, 1], [4, 74, 4]],
    [[0, 76, 2], [2, 74, 1], [3, 72, 1], [4, 71, 2], [6, 67, 2]], [[0, 72, 2], [2, 76, 2], [4, 74, 2], [6, 72, 2]], [[0, 71, 1], [1, 72, 1], [2, 74, 2], [4, 69, 2], [6, 66, 2]], [[0, 67, 4], [4, 62, 1], [5, 64, 1], [6, 66, 2]],
  ],
  voix: {
    basson: { nom: "Basson", inst: "basson", gain: 1, pan: -0.15 },
    pizz: { nom: "Violons pincés", inst: "vlnpizz", gain: 1, pan: 0.25 },
    clar: { nom: "Clarinette", inst: "clar", gain: 1, att: 0.04, rel: 0.25, pan: 0.1 },
    marimba: { nom: "Marimba", inst: "marimba", gain: 1, pan: -0.1 },
    piccolo: { nom: "Piccolo (l'oiseau)", inst: "piccolo", gain: 0.7, pan: 0.5 },
    claves: { nom: "Claves", inst: "claves", gain: 0.8, pan: -0.4 },
    guiro: { nom: "Guiro", inst: "guiro", gain: 0.8, pan: 0.4 },
    xylo: { nom: "Xylophone", combat: true, inst: "xylo", pan: 0.2 },
    cc: { nom: "Caisse claire", combat: true, inst: "cc", pan: 0.1 },
    gc: { nom: "Grosse caisse", combat: true, inst: "gc" },
    bassonc: { nom: "Basson piqué", combat: true, inst: "basson", gain: 1.2, pan: -0.15 },
    clarstac: { nom: "Clarinette piquée", combat: true, inst: "clarstac", pan: 0.1 },
    contrebasse: { nom: "Contrebasse pincée", combat: true, inst: "cbpizz", gain: 1.1 },
  },
  step(v, t, bar, s, loop, rnd) {
    const ch = this.chords[bar], root = this.bass[bar], e = s / 2, b = v.beat, sing = loop % 2 === 0;
    if (s === 0 || s === 8) v.basson(t, s ? root + 7 - 12 * (root + 7 > 55) : root, s ? 0.3 : 0.4); // oum … pa
    if (s === 4 || s === 12) for (const m of ch.slice(1)) v.pizz(t + rnd() * 0.01, m + 12, 0.12);
    if (s % 2 === 0) for (const [at, m, d] of this.melody[bar]) if (at === e) sing ? v.clar(t, m, 0.3, { dur: (d * b) / 2 }) : v.marimba(t, m + 12, 0.35);
    if ((s === 6 || s === 14) && rnd() < 0.7) v.claves(t, 0, 0.12);
    if (s === 12 && bar % 4 === 3) v.guiro(t, Math.floor(rnd() * 2), 0.2);
    if (s === 10 && rnd() < 0.22) for (let k = 0; k < 4; k++) v.piccolo(t + k * 0.07, k % 2 ? 94 : 91, 0.08 - k * 0.012); // un merle dans la haie
    // combat
    const arp = [...ch.slice(1), ...ch.slice(1).map((m) => m + 12)];
    v.xylo(t, arp[(bar % 2 ? 7 - (s % 8) : s % 8) % arp.length] + 12, s % 4 === 0 ? 0.3 : 0.18); // il monte, il dévale
    if (s === 4 || s === 12) v.cc(t, 0, 0.4); else if (s % 2 === 0) v.cc(t, 2, 0.1); else if (bar === 7 && s > 8) v.cc(t, 1, 0.15 + (s - 8) * 0.03);
    if (s === 0 || s === 8) v.gc(t, s ? 0 : 1, 0.4);
    if (s % 2 === 0) v.bassonc(t, root + (e % 2 ? 12 : 0) - 12 * (root > 46), e % 2 ? 0.2 : 0.3); // il saute d'octave à chaque croche
    if (s % 2 === 0) for (const [at, m] of this.melody[bar]) if (at === e) v.clarstac(t, m, 0.25);
    if (s === 0 || s === 8) v.contrebasse(t, root - 12 * (root > 45), 0.4);
  },
};

// ---- Tohubourg (le centre) : valse de fête foraine en fa majeur, 168 à la noire ; tuba qui fait oum, piano qui fait pa-pa, trompette bouchée et clarinette à tour de rôle, le glockenspiel du manège, un triangle ;
// au combat, la fanfare : trompettes, tambour, cymbale, grosse caisse, trombones, et le glissando qui retombe à la fin du tour
const TOHUBOURG = {
  bpm: 168, pas: 12,
  chords: [[41, 53, 57, 60], [38, 53, 57, 62], [43, 55, 58, 62], [36, 52, 55, 58], [41, 53, 57, 60], [41, 51, 57, 60], [46, 53, 58, 62], [36, 52, 55, 58]], // Fa, Rém, Solm, Do7, Fa, Fa7, Sib, Do7
  bass: [41, 38, 43, 36, 41, 41, 46, 36],
  melody: [[[0, 72, 3], [3, 69, 1], [4, 72, 1], [5, 77, 1]], [[0, 76, 4], [4, 74, 2]], [[0, 70, 3], [3, 67, 1], [4, 70, 1], [5, 74, 1]], [[0, 72, 6]], [[0, 69, 2], [2, 72, 2], [4, 77, 2]], [[0, 75, 3], [3, 74, 1], [4, 72, 2]], [[0, 74, 2], [2, 70, 2], [4, 67, 2]], [[0, 64, 2], [2, 67, 2], [4, 70, 2]]],
  voix: {
    tuba: { nom: "Tuba", inst: "tubastac", gain: 1.2 },
    piano: { nom: "Piano", inst: "piano", gain: 1, pan: 0.2 },
    trompette: { nom: "Trompette bouchée", inst: "trpsourd", gain: 1, att: 0.04, rel: 0.25, pan: -0.1 },
    clarinette: { nom: "Clarinette", inst: "clar", gain: 1, att: 0.04, rel: 0.25, pan: 0.1 },
    glock: { nom: "Glockenspiel", inst: "glock", gain: 1, pan: 0.3 },
    triangle: { nom: "Triangle", inst: "triangle", gain: 0.7, pan: 0.45 },
    trompettes: { nom: "Trompettes", combat: true, inst: "trpstac", pan: -0.2 },
    tambour: { nom: "Tambour", combat: true, inst: "tambour", pan: 0.15 },
    cymbale: { nom: "Cymbale", combat: true, inst: "cymbale", gain: 0.7, pan: 0.3 },
    gc: { nom: "Grosse caisse", combat: true, inst: "gc" },
    trombones: { nom: "Trombones", combat: true, inst: "trbstac", pan: -0.25 },
    glissando: { nom: "Trombone qui glisse", combat: true, inst: "glissando" },
    contrebasse: { nom: "Contrebasse pincée", combat: true, inst: "cbpizz", gain: 1 },
  },
  step(v, t, bar, s, loop, rnd) {
    const ch = this.chords[bar], root = this.bass[bar], e = s / 2, b = v.beat, sing = loop % 2 === 0;
    if (s === 0) v.tuba(t, bar % 2 && root > 40 ? root - 5 : root, 0.4); // oum …
    if (s === 4 || s === 8) for (const m of ch.slice(1)) v.piano(t + rnd() * 0.012, m + 12, s === 4 ? 0.14 : 0.1); // … pa-pa
    if (s % 2 === 0) for (const [at, m, d] of this.melody[bar]) if (at === e) { if (sing) v.trompette(t, m, 0.3, { dur: (d * b) / 2 }); else { v.clarinette(t, m, 0.3, { dur: (d * b) / 2 }); v.glock(t, m + 12, 0.06); } }
    if (s === 0) v.triangle(t, bar === 0 ? 1 : 0, bar === 0 ? 0.15 : 0.06);
    // combat
    if ([0, 4, 6, 8].includes(s)) v.trompettes(t, ch[ch.length - 1] + 12 - (s === 6 ? 3 : 0), s === 0 ? 0.35 : 0.22); // ta, ta-ta, ta
    if (s === 0) v.tambour(t, 1, 0.45); else if (s % 2 === 0 || bar === 7) v.tambour(t, 0, bar === 7 ? 0.1 + s * 0.02 : 0.15);
    if (s === 0 && bar % 4 === 0) v.cymbale(t, bar ? 1 : 0, 0.3);
    if (s === 0) v.gc(t, 1, 0.4);
    if (s === 4 || s === 8) for (const m of ch.slice(1)) v.trombones(t, m - 12 + 12 * (m < 52), 0.16);
    if (bar === 7 && s === 6) v.glissando(t, 55, 0.4); // wah-wah : la retombée comique avant de relancer
    if (s === 0 || s === 10) v.contrebasse(t, s ? root + 7 - 12 * (root + 7 > 45) : root - 12 * (root > 45), s ? 0.3 : 0.45);
  },
};
const THEMES = { froid: GRELOTTE, desert: SABLAZAR, montagne: ROCABRUPT, campagne: VERDOUILLE, centre: TOHUBOURG };
// chaque thème ramené au même niveau (médiane des tranches de 3 s sur 150 s rendues, 04/12 : de −24,3 à −28,1 dB avant)
const NIVEAU = { froid: -0.3, desert: 1.7, montagne: -2.1, campagne: 1.2, centre: 0.8 }; // dB, pour −26,4 dB
for (const [z, db] of Object.entries(NIVEAU)) THEMES[z].niveau = 10 ** (db / 20);

// ---- les enregistrements : décodés une fois, chaque instrument au premier thème qui le demande ; ils servent au contexte du jeu comme au rendu hors temps réel
const bufs = {}, enCours = {};
const charge = (c, inst) => (enCours[inst] ??= Promise.all(MANIFESTE[inst].map(async (m) => {
  const r = await fetch(new URL(`sons/musique/${inst}-${String(m).replace(".", "_")}.mp3`, import.meta.url)), buf = await c.decodeAudioData(await r.arrayBuffer()), d = buf.getChannelData(0);
  let max = 0; for (const x of d) max = Math.max(max, Math.abs(x));
  const i = d.findIndex((x) => Math.abs(x) > max * 0.02); // le MP3 ajoute un blanc en tête : on part de la première vraie onde
  return { m, buf, off: Math.max(0, i) / buf.sampleRate };
})).then((l) => (bufs[inst] = l)));
const insts = (th) => [...new Set(Object.values(th.voix).flatMap((d) => [d.inst].flat()))];
const pret = (th) => insts(th).every((i) => bufs[i]);
const charger = (c, th) => Promise.all(insts(th).map((i) => charge(c, i)));

export const musique = (() => {
  let ctx = null, theme = null, next = 0, n = 0, calm, combat, master, lastFoe = -1e9, timer = 0, seed = 1, rendu = false; // rendu : un rendu hors temps réel tient ctx, la boucle du jeu n'y touche pas
  let on = true, force = null, couche = "auto", volume = 0.5, zone0 = null;
  const coupees = new Set(); // les voix coupées depuis le banc Son
  try { on = localStorage.getItem("muted") !== "1"; } catch {}
  const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const build = (c) => { // le graphe : bus calme et bus combat, une réverbération, un compresseur
    ctx = c;
    master = ctx.createGain(); master.gain.value = 0;
    const comp = ctx.createDynamicsCompressor(); comp.threshold.value = -12; comp.ratio.value = 4; comp.attack.value = 0.002;
    const verb = ctx.createConvolver(), ir = ctx.createBuffer(2, ctx.sampleRate * 3.5, ctx.sampleRate); // une salle : 3,5 s de bruit qui s'éteint
    for (let k = 0; k < 2; k++) { const d = ir.getChannelData(k); for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / d.length) ** 3; }
    verb.buffer = ir;
    master.connect(comp).connect(ctx.destination); verb.connect(master);
    const bus = (g, wet) => { const b = ctx.createGain(), w = ctx.createGain(); b.gain.value = g; w.gain.value = wet; b.connect(master); b.connect(w).connect(verb); return b; };
    calm = bus(1, 0.4); combat = bus(0, 0.22); // les notes enregistrées ont déjà leur salle : peu de réverbération
  };
  const start = () => {
    if (ctx || !on || !window.AudioContext) return ctx?.state === "suspended" && on && ctx.resume();
    build(new AudioContext());
    timer = setInterval(tick, 25);
  };
  for (const ev of ["pointerdown", "keydown"]) addEventListener(ev, start); // le navigateur n'ouvre le son qu'après un geste
  const allumer = (b) => { on = b; if (!on) ctx?.suspend(); else start(); }; // le banc Son : jusqu'au rechargement seulement

  // ---- une note : l'enregistrement le plus proche parmi les instruments de la voix, accordé (playbackRate), sous une enveloppe
  const env = (g, t, a, peak, hold, rel) => { g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(peak, t + a); g.gain.setValueAtTime(peak, t + a + hold); g.gain.exponentialRampToValueAtTime(1e-4, t + a + hold + rel); return t + a + hold + rel; };
  const amp = (to, pan = 0) => { const g = ctx.createGain(); g.gain.value = 0; if (pan) { const p = ctx.createStereoPanner(); p.pan.value = Math.max(-1, Math.min(1, pan)); g.connect(p).connect(to); } else g.connect(to); return g; }; // gain à 0 d'abord : sinon un clic avant l'enveloppe
  const sample = (inst, m, t, vel, o) => { // o : dur (tenue puis relâche ; sans dur, la note sonne jusqu'au bout), att, rel, pan, bus, from (secondes sautées)
    let best = null; for (const i of [inst].flat()) for (const x of bufs[i] ?? []) if (!best || Math.abs(x.m - m) < Math.abs(best.m - m)) best = x;
    if (!best) return;
    const src = ctx.createBufferSource(), g = amp(o.bus, o.pan ?? 0), att = o.att ?? 0.004, at = best.off + (o.from ?? 0);
    src.buffer = best.buf; src.playbackRate.value = 2 ** ((m - best.m) / 12); src.connect(g);
    const full = (best.buf.duration - at) / src.playbackRate.value;
    const end = o.dur == null ? (g.gain.setValueAtTime(0, t), g.gain.linearRampToValueAtTime(vel, t + att), t + full) : env(g, t, att, vel, Math.max(0, o.dur - att), o.rel ?? 0.3);
    src.start(t, at); src.stop(Math.min(end, t + full) + 0.05);
  };
  const voixDe = (th) => (th.v ??= { beat: 60 / th.bpm, ...Object.fromEntries(Object.entries(th.voix).map(([k, d]) => [k, (t, m, vel, o) => { if (!coupees.has(k)) sample(d.inst, m, t, vel * (d.gain ?? 1), { ...d, ...o, bus: d.combat ? combat : calm }); }])) });
  const poser = (th, k, t) => { const S = th.pas, L = th.chords.length; th.step(voixDe(th), t, Math.floor(k / S) % L, k % S, Math.floor(k / S / L), rnd); };

  const tick = () => { // tout ce qui tombe dans les 0,3 s à venir est posé d'avance, à l'heure exacte
    if (rendu || !theme || ctx.state !== "running") return;
    if (next < ctx.currentTime) next = ctx.currentTime + 0.05; // revenu d'une pause : on reprend sans rattraper
    while (next < ctx.currentTime + 0.3) { poser(theme, n, next); next += 60 / theme.bpm / 4; n++; }
  };

  return { // à chaque image : la région où l'on est (zone de carte.js) et s'il y a un ennemi proche
    update(zone, foe) {
      zone0 = zone;
      if (!ctx || rendu) return;
      const t = ctx.currentTime, want = on ? THEMES[force ?? zone] ?? null : null;
      if (foe) lastFoe = t;
      if (want && !want.demande) { want.demande = true; charger(ctx, want).catch((e) => console.warn("musique : enregistrements introuvables", e)); } // en entrant dans la région
      if (want !== theme && (!theme || master.gain.value < 0.01) && (!want || pret(want))) { theme = want; n = 0; next = t + 0.1; seed = 1; } // l'ancien thème s'éteint d'abord, puis le nouveau part du début
      const vol = theme && theme === want ? volume * (theme.niveau ?? 1) : 0;
      if (vol !== master.k) { master.k = vol; master.gain.cancelScheduledValues(t); master.gain.setTargetAtTime(vol, t, vol ? 1 : FADE_OUT / 3); }
      const fight = couche === "combat" ? 1 : couche === "calme" ? 0 : t - lastFoe < HOLD ? 1 : 0;
      if (fight !== combat.k) { combat.k = fight; combat.gain.cancelScheduledValues(t); combat.gain.setTargetAtTime(fight, t, (fight ? FADE_IN : FADE_OUT) / 3); calm.gain.setTargetAtTime(fight ? 0.55 : 1, t, 1); }
    },
    get on() { return on; },
    // le banc Son (?debug) : allumer, le thème imposé (une zone, ou null = selon la région), la couche (auto, calme, combat), le volume, les voix coupées, reprendre au début
    allumer, coupees, themes: Object.keys(THEMES),
    voix: (zone) => Object.entries((THEMES[zone] ?? GRELOTTE).voix).map(([k, d]) => [k, d.nom, !!d.combat]), // [clé, nom, combat] du thème de cette zone
    regle(o) { ({ force = force, couche = couche, volume = volume } = o); if (master) master.k = -1; }, // master.k = -1 : le volume se recalcule à l'image suivante
    debut() { if (ctx) { n = 0; next = ctx.currentTime + 0.1; seed = 1; } },
    etat() { // ce qui joue, pour le banc
      const S = theme?.pas ?? 16, t = theme && ctx ? Math.max(0, n - Math.round((next - ctx.currentTime) / (60 / theme.bpm / 4))) : 0, l = theme?.chords.length ?? 8;
      return { on, force, couche, volume, zone: force ?? zone0, joue: !!theme && ctx?.state === "running", charge: !!(THEMES[force ?? zone0] && !pret(THEMES[force ?? zone0])), mesure: (Math.floor(t / S) % l) + 1, temps: (Math.floor((t % S) / 4)) + 1, tour: Math.floor(t / S / l) + 1, combat: combat?.k === 1, son: ctx?.state ?? "pas encore ouvert (un clic)" };
    },
    async rendre(zone, sec, fights = []) { // hors temps réel, pour écouter un thème en fichier (le banc et les tests) : fights = [[début, fin], …] en secondes
      const keep = [ctx, master, calm, combat, seed]; rendu = true;
      try {
        build(new OfflineAudioContext(2, Math.round(sec * 44100), 44100)); seed = 1;
        const th = THEMES[zone]; master.gain.value = 0.5 * (th.niveau ?? 1); await charger(ctx, th);
        for (const [a, b] of fights) { combat.gain.setTargetAtTime(1, a, FADE_IN / 3); calm.gain.setTargetAtTime(0.55, a, 1); combat.gain.setTargetAtTime(0, b + HOLD, FADE_OUT / 3); calm.gain.setTargetAtTime(1, b + HOLD, 1); }
        for (let k = 0, t = 0.05; t < sec; k++, t += 60 / th.bpm / 4) poser(th, k, t);
        return await ctx.startRendering();
      } finally { [ctx, master, calm, combat, seed] = keep; rendu = false; }
    },
  };
})();
