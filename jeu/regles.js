// The rules of the game, a page of their own over the room (user 02/12: « la carte en grand avec une légende complète mais aussi toutes les règles du jeu bien expliquées à part,
// avec une page dédiée super jolie »). The numbers come from the game itself (vignette.js REGLES), the keys from the help (raccourcis.js), the boons from bonus.js.
import { BOONS } from "./bonus.js";
import { KEYS } from "./raccourcis.js";
import { nom } from "./carte.js";
import { LISTE } from "./titres.js";

const fr = (n) => String(n).replace(".", ",");
const pts = (n) => `<b class="pts">+${n}</b>`;
const ICO = { // small hand-drawn badges, one per section
  but: `<path d="M-10 7L-11-6L-5-1L0-9L5-1L11-6L10 7Z" fill="#FFD84A" stroke="#8a5a10" stroke-width="1.2" stroke-linejoin="round"/><circle cy="-9" r="2" fill="#ff5a7a"/>`,
  points: `<path d="M0-11L3-3.5L11-3.2L4.8 1.8L7 10L0 5.4L-7 10L-4.8 1.8L-11-3.2L-3-3.5Z" fill="#FFD84A" stroke="#8a5a10" stroke-width="1.2" stroke-linejoin="round"/>`,
  animal: `<path d="M0 1.5C4.5 1.5 8 5.5 7 8.6C6.2 11 3 10.4 0 10.4C-3 10.4-6.2 11-7 8.6C-8 5.5-4.5 1.5 0 1.5Z" fill="#f0c8a0" stroke="#6a3a1a" stroke-width="1.2"/><ellipse cx="-8.4" cy="-2" rx="2.4" ry="3.1" transform="rotate(-24 -8.4 -2)" fill="#f0c8a0" stroke="#6a3a1a" stroke-width="1.1"/><ellipse cx="-3.4" cy="-7.4" rx="2.5" ry="3.3" transform="rotate(-8 -3.4 -7.4)" fill="#f0c8a0" stroke="#6a3a1a" stroke-width="1.1"/><ellipse cx="3" cy="-7.8" rx="2.4" ry="3.2" transform="rotate(10 3 -7.8)" fill="#f0c8a0" stroke="#6a3a1a" stroke-width="1.1"/><ellipse cx="8.2" cy="-2.6" rx="2.3" ry="3" transform="rotate(28 8.2 -2.6)" fill="#f0c8a0" stroke="#6a3a1a" stroke-width="1.1"/>`,
  essence: `<path d="M0-11C4-5 9-2 7 4C6 9 2 11 0 11C-2 11-6 9-7 4C-8-1-3-3-2-7C-1-4 0-3 1-2C2-5 1-8 0-11Z" fill="#ffb84a" stroke="#8a4a10" stroke-width="1.2"/><path d="M0 1C2 4 3 6 0 8C-3 6-2 3 0 1Z" fill="#fff4c0"/>`,
  monument: `<path d="M4.6-11.1L11.1-4.6L11.1 4.6L4.6 11.1L-4.6 11.1L-11.1 4.6L-11.1-4.6L-4.6-11.1Z" fill="#e8e0f0" stroke="#241a2c" stroke-width="1.6"/><path d="M-1.2-6H1.2V6H-1.2Z M0-6L6-3.4L0-0.6Z" fill="#241a2c"/>`,
  orbe: `<path d="M0-11L8 0L0 11L-8 0Z" fill="#C49AFF" stroke="#4a2a80" stroke-width="1.2"/><path d="M0-6L4 0L0 6L-4 0Z" fill="#fff"/>`,
  coeur: `<path d="M0 10C-6 6-11 2-11-4C-11-8-8-10-5.5-10C-3-10-1-8.5 0-6.5C1-8.5 3-10 5.5-10C8-10 11-8 11-4C11 2 6 6 0 10Z" fill="#E8263C" stroke="#8a1424" stroke-width="1"/><path d="M-7-6C-6-8-3.5-8-2.5-6" fill="none" stroke="#fffa" stroke-width="2" stroke-linecap="round"/>`,
  bonus: `<rect x="-9" y="-4" width="18" height="14" rx="3" fill="#7ee07a" stroke="#2a6a2a" stroke-width="1.2"/><rect x="-10.5" y="-8" width="21" height="5" rx="2" fill="#a8f0a0" stroke="#2a6a2a" stroke-width="1.2"/><path d="M-1.6-8H1.6V10H-1.6Z" fill="#ff5a7a"/><path d="M0-8C-4-13-9-10-5-8M0-8C4-13 9-10 5-8" fill="none" stroke="#ff5a7a" stroke-width="2"/>`,
  blessure: `<path d="M-9 7L7-9" stroke="#f6f2ff" stroke-width="6" stroke-linecap="round"/><circle cx="-9" cy="4" r="3.4" fill="#f6f2ff"/><circle cx="-6" cy="7.5" r="3.4" fill="#f6f2ff"/><circle cx="6" cy="-7.5" r="3.4" fill="#f6f2ff"/><circle cx="9" cy="-4" r="3.4" fill="#f6f2ff"/>`,
  retour: `<path d="M-8 2A8.5 8.5 0 1 0-5-6.2" fill="none" stroke="#8fd0ff" stroke-width="3" stroke-linecap="round"/><path d="M-9.5-10L-4.5-6.4L-9-2.6" fill="none" stroke="#8fd0ff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`,
  monde: `<path d="M-11 9L-4-5L0 1L4-8L11 9Z" fill="#8E98A8" stroke="#3a3e4c" stroke-width="1.2" stroke-linejoin="round"/><path d="M4-8L6.4-3.6L4-2.4L2-4Z M-4-5L-2.4-2L-5-1.4Z" fill="#F6F8FA"/>`,
  risques: `<path d="M-1.4-9.6C-0.6-11 1-10.8 1.7-9.4L10.6 7.4C11.3 8.9 10.4 10 8.8 10.1L-9.1 9.8C-10.6 9.7-11.3 8.6-10.5 7.2Z" fill="#ff9a5a" stroke="#7a3410" stroke-width="1.2" stroke-linejoin="round"/><path d="M0.2-4.6L-0.4 3" stroke="#3a1a08" stroke-width="2.4" stroke-linecap="round"/><circle cx="-0.5" cy="6.6" r="1.4" fill="#3a1a08"/>`, // a warning sign, drawn by hand
  equipes: `<circle cx="-4.5" cy="-2" r="6" fill="#8fd0ff" stroke="#241a2c" stroke-width="1.2"/><circle cx="4.5" cy="1" r="6" fill="#f0b050" stroke="#241a2c" stroke-width="1.2"/>`,
  titres: `<path d="M-10.5-6.2C-6-8.4 5.6-9.2 10.2-5.6L9.1 3.4C4.8 1.2-5.2 1.6-9.4 4.1Z" fill="#F2BCC6" stroke="#241a2c" stroke-width="1.6" stroke-linejoin="round"/><path d="M-6.5 3.6L-8.2 10.4L-4.6 8.2L-2.2 11L-1.4 2.8" fill="#E89AA8" stroke="#241a2c" stroke-width="1.4" stroke-linejoin="round"/>`,
  touches: `<rect x="-11" y="-7" width="22" height="14" rx="3" fill="#e8e0f0" stroke="#241a2c" stroke-width="1.2"/><path d="M-7-3H-5M-2-3H0M3-3H5M-7 1H-5M-2 1H0M3 1H5M-5 4.5H5" stroke="#241a2c" stroke-width="1.6" stroke-linecap="round"/>`,
};
const touche = ([k, v]) => { // « Clic gauche ou F, maintenu » → two keys, « maintenu » to the words; « Morse : clic droit » → who, then the key
  const [who, keys] = k.includes(" : ") ? k.split(" : ") : ["", k], [main, tail] = keys.split(", ");
  return `<dt>${who ? `${who} : ` : ""}${main.split(" ou ").map((t) => `<kbd>${t}</kbd>`).join(" ou ")}</dt><dd>${v === "cette aide" ? "l'aide des touches, en jeu" : v}${tail ? ` (${tail})` : ""}</dd>`;
};
const badge = (k, hue) => `<span class="badge" style="--hue:${hue}"><svg viewBox="-12 -12 24 24">${ICO[k]}</svg></span>`;
const card = (k, hue, title, body, wide = false) => `<section class="carte${wide ? " large" : ""}" style="--hue:${hue}">${badge(k, hue)}<h2>${title}</h2>${body}</section>`;

export const regles = (R, GOAL) => {
  const P = R.PTS0, groups = []; // the barème told in runs: « ×3 jusqu'à 2 joueurs, ×2,5 à 3, ×2 de 4 à 8 »
  for (const [n, m] of Object.entries(R.BAREME).map(([n, m]) => [Number(n), m])) { const g = groups.at(-1); if (g && g.m === m) g.to = n; else groups.push({ m, from: n, to: n }); }
  const bareme = groups.map((g, i) => `×${fr(g.m)} ${g.from === g.to ? `à ${g.from}` : i === 0 ? `jusqu'à ${g.to}` : `de ${g.from} à ${g.to}`}`).join(", ");
  const spread = (l) => (Math.min(...l) === Math.max(...l) ? `${Math.min(...l)}` : `${Math.min(...l)} à ${Math.max(...l)}`); // « 8 à 12 », or « 20 » when all agree
  const pct = (k) => `${Math.round((k - 1) * 100) > 0 ? "+" : "−"}${Math.abs(Math.round((k - 1) * 100))} %`;
  const steps = [
    ["Choisis ton animal", "Huit animaux, deux par territoire : les deux d'un même territoire font équipe. Quatre équipes, et des bots pour les places vides."],
    ["Marque des points", "Abats, démembre, ramasse les essences de tes victimes, prends les monuments et tiens-les."],
    ["Fais rire le dieu", `Au milieu ${nom("centre", "du")} est couché <b>Tohu-Bohu</b>, le dieu qui s'ennuie : il a fait les régions et les animaux pour se distraire. L'équipe qui le fait le plus rire aura son vœu.`],
    ["Gagne", `La première équipe à ${GOAL} points gagne. Ou, en partie au temps, la meilleure au bout du chrono ; à égalité, le point suivant gagne.`],
  ];
  return `<main>
<header><h1>Les règles du jeu<small>Tout ce qu'il faut savoir avant de lâcher les fauves</small></h1><button class="retour">← Retour à la room</button></header>
<ol class="etapes">${steps.map(([t, d], i) => `<li><span class="num">${i + 1}</span><b>${t}</b><p>${d}</p></li>`).join("")}</ol>
<div class="grille">
${card("points", "#ffd84a", "Les points", `<ul class="bareme">
<li>${pts(P.kill)}<span><b>Abattre</b> un ennemi : ces points restent sur son essence, à ramasser</span></li>
<li>${pts(P.push)}<span><b>Le pousser</b> dans la lave, le vide ou l'eau glacée : comptés tout de suite</span></li>
<li>${pts(P.limb)}<span><b>Arracher un membre</b> (tête, bras, jambe)</span></li>
<li>${pts(P.total)}<span><b>Tout démembrer</b> : en plus, quand il ne lui reste plus rien</span></li>
<li>${pts(P.take)}<span><b>Prendre un monument</b></span></li>
<li>${pts(P.hold)}<span><b>Le tenir</b> : toutes les ${R.HOLD} s tant que ton équipe le garde</span></li>
<li>${pts(P.feat)}<span><b>Chaque exploit</b>, pour le tueur, tout de suite</span></li></ul>
<p class="exploits"><span>Premier sang</span><span>Doublé <em>deux en 5 s</em></span><span>En série <em>3, 5, 7…</em></span><span>Vengeance <em>sur ton dernier tueur</em></span><span>Détrôné <em>le premier du classement</em></span><span>À cloche-pied <em>sur une jambe</em></span></p>
<p class="note">Les points ci-dessus sont multipliés selon le nombre de joueurs (${bareme}), pour qu'une partie dure une dizaine de minutes.</p>`, true)}
${card("titres", "#f2bcc6", "Les titres", `<p>Toutes les 10 s, chacun reçoit un <b>titre</b> sous son nom, au classement : ce qui le distingue le plus des autres dans cette partie. Jamais deux joueurs n'ont le même. Survole un titre pour voir ce qu'il veut dire.</p>
<dl class="titres">${LISTE.map(([d, t]) => `<dt>${d[0].toUpperCase() + d.slice(1)}</dt><dd>${t.join(", ")}</dd>`).join("")}</dl>`, true)}
${card("animal", "#f0a070", "Ton animal", `<ul><li><b>Son arme</b> (clic gauche ou F, maintenu) : à chacun la sienne, perçante, tranchante, brûlante, glaçante ou contondante.</li>
<li><b>Son action</b> (E ou clic droit) : un tour farfelu qui dérange l'ennemi, puis ${spread(Object.values(R.ACTS))} s de recharge. Touché par un tour ? Une carte en bas de l'écran te dit comment t'en sortir.</li>
<li><b>Son pouvoir</b> (R) : toutes les ${spread(Object.values(R.ARME2).map((a) => a.every))} s, sur l'ennemi visé, jusqu'à ${spread(Object.values(R.ARME2).map((a) => a.r))} m selon l'animal. Il ne rate jamais, mais blesse moins les petits gabarits.</li>
<li>Trois gabarits : les petits sont vifs et fragiles, les grands lents et solides. Tout est dans sa <b>fiche</b> : clique son portrait dans la room.</li></ul>
<p class="exploits">${Object.values(R.ARME2).map((a) => `<span>${a.nom}</span>`).join("")}</p>`)}
${card("essence", "#ffb84a", "Les essences", `<p>Un animal abattu brûle et laisse une <b>essence</b> à l'endroit où il est tombé. Elle porte les points du coup.</p>
<ul><li>Un <b>ennemi</b> du mort qui passe dessus marque ces points.</li><li>Un <b>coéquipier</b> du mort qui passe dessus la sauve : personne ne l'aura.</li>
<li>Une mort sans tueur (chute, suicide) laisse une essence de ${pts(P.stray)}, à voler.</li><li>Une seule essence par animal : sa mort suivante remplace l'ancienne.</li></ul>`)}
${card("monument", "#e8e0f0", "Territoires et monuments", `<p>Chaque territoire a son monument, au milieu d'un <b>anneau de runes</b>.</p>
<ul><li>Reste <b>seul ${R.CAP} s</b> dans l'anneau pour le prendre. À plusieurs, c'est disputé : la prise attend. Vide, elle retombe.</li>
<li>Le monument reste à ton équipe jusqu'à ce qu'un autre le prenne.</li>
<li><b>Chez toi</b> (ton territoire, ou une région dont ton équipe tient le monument), tu frappes ${pct(R.DEALT.home)} et tu encaisses ${pct(R.TAKEN.home)}.</li>
<li>Dans le territoire <b>d'en face</b> (${nom("froid")} ↔ ${nom("desert")}, ${nom("montagne")} ↔ ${nom("campagne")}), c'est l'inverse, en plus doux : ${pct(R.DEALT.far)} et ${pct(R.TAKEN.far)}. ${nom("centre")} est neutre.</li></ul>`)}
${card("retour", "#8fd0ff", "Mourir et revenir", `<ul><li>Ta mort dure <b>${fr(R.MORT)} s</b>, la même pour toutes : tu la regardes de loin, d'abord ta tête, puis ton tueur dans le cadre (la souris tourne autour), et un compteur te dit quand tu reviens. Puis ton corps brûle en essence et tu reviens <b>près de ton monument</b>.</li>
<li>Si une autre équipe tient le monument de ton territoire, c'est l'<b>exil</b> : tu reviens loin, à 45–70 m du monument.</li>
<li>Reprends ton monument pour revenir chez toi !</li></ul>`)}
${card("orbe", "#c49aff", "L'orbe et les monstres", `<ul><li>L'orbe, c'est la bille de <b>Tohu-Bohu</b> : elle roule près de lui, ${nom("centre", "au")}, ${R.ORB.first} s après le début, puis ${R.ORB.again / 60} min après chaque usage.</li>
<li>Prends-la : tu la portes au-dessus de la tête, et tu la lâches si tu tombes.</li>
<li>Porte-la dans un <b>anneau de ton équipe</b> : le monstre de cette région, un des animaux du dieu, se réveille (le Géant de glace, la Tortue de terre, le Dragon, le Grand Aigle).</li>
<li>Il prévient ${R.FURY.warn} s, puis frappe ${R.FURY.strike} s la région où il y a le plus d'ennemis du porteur. Ses victimes comptent pour le porteur. Un seul monstre à la fois, et rien ne l'arrête.</li></ul>`)}
${card("coeur", "#ff6a7a", "La vie et les cœurs", `<ul><li>La vie ne remonte pas toute seule : seuls les <b>cœurs</b> soignent.</li>
<li>Trois par territoire, deux ${nom("centre", "au")}. Passe dessus : <b>+${R.HEAL}</b> de vie, et les brûlures et le gel s'arrêtent.</li>
<li>Un cœur pris revient ${R.AGAIN} s plus tard. Un membre perdu, lui, reste perdu jusqu'à ta mort.</li></ul>`)}
${card("blessure", "#f6f2ff", "Les blessures", `<ul><li>Chaque coup touche une partie du corps, et les membres tombent.</li>
<li>Une jambe en moins : à cloche-pied. Les deux : tu rampes. Un bras en moins : tu lances d'une main.</li>
<li>Chaque arme blesse à sa façon (perçant, tranchant, brûlant, glaçant, contondant), et chaque animal y résiste plus ou moins : tout est dans sa fiche.</li></ul>`)}
${card("bonus", "#7ee07a", "Les bonus", `<p>Huit sortes de bonus flottent sur la carte, à dix endroits. Un bonus dure ${R.BOON.last / 60} min ; pris, il revient ${R.BOON.again} s plus tard.</p>
<div class="boons">${Object.values(BOONS).map((b) => `<span style="--b:${b.css}"><i></i><b>${b.nick}</b>${b.say}</span>`).join("")}</div>`, true)}
${card("monde", "#a8c8e0", "Le monde", `<ul><li>La <b>lave</b>, le <b>vide</b> et l'<b>eau glacée</b> tuent sur le coup : pousses-y tes ennemis.</li>
<li>Les <b>tremplins</b> lancent sur les toits, les mesas, la corniche du dessus.</li>
<li>Les <b>passages</b> (tunnels, défilé, corniche) relient deux territoires voisins sans passer par ${nom("centre", "le")}.</li>
<li><b>M</b> ouvre toute la carte : tu es intouchable mais immobile, ${R.GUARD.most} s au plus, puis ${R.GUARD.rest / 60} min de recharge.</li></ul>`)}
${card("risques", "#ff9a5a", "Les zones à risque", `<p>Toutes les ${(R.RISQUE.every / 60).toLocaleString("fr-FR")} min (la première après ${(R.RISQUE.first / 60).toLocaleString("fr-FR")} min), Tohu-Bohu a une humeur, et une région en pâtit : elle s'annonce ${R.RISQUE.warn} s avant, avec un ⚠ en haut de l'écran. Ceux qui sont chez eux ne craignent rien : ils connaissent leur terre. Ses morts ne rapportent rien à personne.</p><ul>
<li><b>Éboulement</b>, ${nom("montagne", "au")}, quand il se roule par terre : des rochers tombent ${R.RISQUE.rocks} s au pied des falaises. Leur ombre au sol prévient ; dessous, ${R.RISQUE.damage} de dégâts et un choc.</li>
<li><b>Avalanche</b>, ${nom("froid", "au")}, quand il se gratte le bonnet : un mur de neige dévale le massif vers le sud. Pris dedans : ${R.RISQUE.damage} de dégâts, projeté et étourdi.</li>
<li><b>Crue de lave</b>, ${nom("desert", "au")}, quand il rote : la lave déborde sur les berges, case après case, ${R.RISQUE.hold} s. Qui s'y trouve meurt.</li>
<li><b>Crue du fleuve</b>, ${nom("campagne", "au")}, quand il éternue : le fleuve déborde ${R.RISQUE.hold} s et entraîne vers la cascade. Remonte le courant ou sors de l'eau.</li>
<li><b>Pont qui s'effondre</b>, ${nom("centre", "au")}, quand il tape du poing : le pont du canal tremble, puis tombe à l'eau. Il revient ${R.RISQUE.gone} s plus tard. Personne n'est épargné.</li></ul>`)}
${card("equipes", "#f0b050", "Équipes et bots", `<ul><li>Deux animaux du même territoire font équipe : pas de tir ami entre eux.</li>
<li>L'hôte de la room remplit les places vides de bots, de Facile à Difficile.</li>
<li>Pour lancer, il faut au moins deux équipes.</li></ul>`)}
${card("touches", "#d8b4ff", "Les commandes", `<dl class="touches">${KEYS.filter(([k]) => k !== "P").map(touche).join("")}</dl>`, true)}
</div></main>`;
};

export const REGLES_CSS = `
#regles { display: none; position: fixed; inset: 0; z-index: 60; overflow: auto; padding: 22px 16px 48px; --ink: #f6f2ff; --dim: #d6cde6; --gold: #ffd84a; color: var(--ink); font: 500 15px/1.45 Fredoka, system-ui, sans-serif; -webkit-font-smoothing: antialiased;
  background: radial-gradient(ellipse at 18% 4%, #6a4a8a 0%, transparent 46%), radial-gradient(ellipse at 88% 30%, #2f4a7a 0%, transparent 50%), radial-gradient(ellipse at 40% 100%, #5a3a58 0%, #1d1730 70%); }
#regles.on { display: block; }
#regles * { box-sizing: border-box; }
#regles main, #regles .retour { zoom: var(--t, 1); }
#regles main { max-width: 1120px; margin: 0 auto; display: grid; gap: 22px; }
#regles h1 { margin: 0; font: 600 66px/0.95 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; color: #fff; text-shadow: 0 2px 14px #0008, 0 0 30px #8a70d080; }
#regles h1 small { display: block; margin-top: 16px; font: 600 17px Fredoka, sans-serif; letter-spacing: 0.5px; color: var(--dim); text-shadow: none; }
#regles .retour { position: fixed; top: 18px; right: 24px; z-index: 2; font: 600 15px/1 Fredoka, sans-serif; letter-spacing: 0.4px; padding: 11px 20px 11px 16px; border: 1px solid #ffffff3a; border-radius: 999px; background: #140f22c0; backdrop-filter: blur(10px); color: #fff; box-shadow: 0 8px 24px #0005; cursor: pointer; }
#regles .retour:hover { background: #2a2042e0; border-color: #ffd84a99; }
#regles .etapes { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; }
#regles .etapes li { position: relative; padding: 16px 18px 16px 74px; border-radius: 22px 26px 20px 24px; border: 1px solid #ffd84a55; background: linear-gradient(160deg, #ffd84a26, #1c1626b0 60%); backdrop-filter: blur(8px); box-shadow: 0 10px 30px #0005; }
#regles .etapes li:nth-child(1) { transform: rotate(-0.8deg); } #regles .etapes li:nth-child(2) { transform: rotate(0.5deg) translateY(4px); } #regles .etapes li:nth-child(3) { transform: rotate(-0.3deg); }
#regles .etapes .num { position: absolute; left: 16px; top: 8px; font: 700 64px/1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; color: var(--gold); text-shadow: 0 3px 10px #0007; }
#regles .etapes b { display: block; font: 700 22px/1.1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 50, "INFM" 100; color: #fff; }
#regles .etapes p { margin: 6px 0 0; font-size: 14px; color: var(--dim); }
#regles .grille { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; align-items: start; }
#regles .carte { position: relative; padding: 16px 20px 18px; border-radius: 20px; border: 1px solid color-mix(in srgb, var(--hue) 30%, #ffffff1a); background: linear-gradient(170deg, color-mix(in srgb, var(--hue) 13%, #1c1626b8), #1c1626b8 55%); backdrop-filter: blur(8px); box-shadow: 0 8px 28px #0004; }
#regles .carte.large { grid-column: 1 / -1; }
#regles .badge { position: absolute; top: -12px; left: 16px; width: 44px; height: 44px; display: grid; place-items: center; border-radius: 46% 54% 50% 50% / 54% 48% 52% 46%; background: color-mix(in srgb, var(--hue) 26%, #241a2c); border: 1.5px solid color-mix(in srgb, var(--hue) 70%, #fff); box-shadow: 0 6px 14px #0006; transform: rotate(-6deg); }
#regles .carte:nth-child(even) .badge { transform: rotate(5deg); border-radius: 52% 48% 46% 54% / 47% 55% 45% 53%; }
#regles .badge svg { width: 28px; height: 28px; overflow: visible; }
#regles h2 { margin: 0 0 10px 56px; font: 700 27px/1.1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 50, "INFM" 100; color: #fff; }
#regles p { margin: 0 0 8px; color: var(--dim); }
#regles b { color: var(--ink); font-weight: 600; }
#regles ul { margin: 0; padding: 0; list-style: none; display: grid; gap: 7px; }
#regles .carte > ul:not(.bareme) li { position: relative; padding-left: 20px; color: var(--dim); }
#regles .carte > ul:not(.bareme) li::before { content: ""; position: absolute; left: 3px; top: 0.55em; width: 8px; height: 7px; border-radius: 50% 45% 55% 50%; background: var(--hue); opacity: 0.85; }
#regles .bareme { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px 24px; margin-bottom: 12px; }
#regles .bareme li { display: flex; align-items: center; gap: 12px; color: var(--dim); }
#regles .pts { flex: none; min-width: 46px; padding: 3px 0 2px; text-align: center; border-radius: 12px 14px 11px 13px; background: var(--gold); color: #3a2410 !important; font: 22px/1 "Lilita One", sans-serif; box-shadow: 0 3px 0 #b88a10, 0 6px 12px #0005; }
#regles p .pts, #regles .carte > ul:not(.bareme) .pts { min-width: 0; padding: 1px 8px; font-size: 15px; box-shadow: 0 2px 0 #b88a10; }
#regles .titres { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 3fr); gap: 5px 14px; margin: 8px 0 0; font-size: 14px; } #regles .titres dt { color: #ffe0e6; font-weight: 600; } #regles .titres dd { margin: 0; color: var(--dim); }
#regles .exploits { display: flex; flex-wrap: wrap; gap: 6px; }
#regles .exploits span { padding: 4px 12px; border-radius: 999px; border: 1px solid #ffd84a55; background: #ffd84a1c; font-weight: 600; font-size: 14px; color: #fff1cc; }
#regles .exploits em { font-style: normal; font-weight: 500; font-size: 12px; color: var(--dim); margin-left: 4px; }
#regles .note { margin: 4px 0 0; font-size: 13px; }
#regles .boons { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; }
#regles .boons span { display: grid; gap: 2px; padding: 10px 12px 11px; border-radius: 16px 18px 15px 17px; border: 1px solid color-mix(in srgb, var(--b) 45%, transparent); background: color-mix(in srgb, var(--b) 12%, #140f22a0); font-size: 13px; color: var(--dim); }
#regles .boons i { width: 16px; height: 16px; margin-bottom: 4px; border-radius: 50% 46% 54% 50%; background: radial-gradient(circle at 35% 30%, #fff9, var(--b) 45%); box-shadow: 0 0 10px var(--b); }
#regles .boons b { font-size: 15px; }
#regles .touches { margin: 0; display: grid; grid-template-columns: repeat(2, auto minmax(0, 1fr)); gap: 9px 14px; align-items: baseline; }
#regles .touches dt { text-align: right; white-space: nowrap; color: var(--dim); font-size: 13px; }
#regles .touches dd { margin: 0; color: var(--dim); }
#regles kbd { display: inline-block; padding: 1px 8px; border: 1px solid #ffffff40; border-bottom-width: 3px; border-radius: 7px; background: #ffffff14; color: #fff; font: 600 13px Fredoka, sans-serif; }
@media (max-width: 900px) { #regles .etapes, #regles .grille, #regles .bareme { grid-template-columns: 1fr; } #regles .boons { grid-template-columns: repeat(2, minmax(0, 1fr)); } #regles .touches { grid-template-columns: auto minmax(0, 1fr); } #regles h1 { font-size: 46px; } }
`;
