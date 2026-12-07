// The characters' species: LBA fantasy animals standing on two legs, facing +z, feet at 0, two to a territory; shown in perso.html, walking the world in vignette.js.
// Each is a rig of pivots (torso, head, ears, arms, legs, tail, weapon) so a limb can later be cut, holed, melted or frozen on its own.
import * as THREE from "three";
import { B, C, CREAM, STONE, VIOLET, WOOD, ball, chain, merge, paint, rig, rough } from "./kit.js"; // the same module as the world's, not a second copy

// each species: its card, its pieces per pivot, and `at`: its scale, the hip's height, where the legs, head, ears (and their tilt), arms, tail and weapon (and its turn) hang
// and `shot`, how its weapon flies and wounds (in vignette.js): kind (pierce holes, cut severs, melt, freeze then shatter, blunt crushes and pushes), damage (times the build's power), speed m/s, fall m/s², every s between throws (over the build's rate), size (in flight, over the held weapon's: LBA shots read from afar), count and fan (rad between them), lob (rad above the aim),
// spin rad/s, along (point first), stick, sever (a limb hit breaks off at once), area (m: a lobbed one hurts all round where it bursts), back (returns to the hand), cuts (a rope bridge), mouth (spat), keep (the weapon stays in hand), trail, burst, splash and goo (what it melts to, else splash) colours, pieces (else the weapon itself)
// and `resist`, what its body's matter does to each kind of blow: damage times this (fat takes the cold and the blows, scales the fire, feathers burn, bare skin dreads the cold)
// every one wears the violet of the worlds somewhere: a scarf, a cap, a sash, a mantle, a neckerchief, a waistcoat
const BLACK = paint("#2A1E3A"), WHITE = paint("#FFFFFF");
const glints = (r, x, y, z) => [merge([-1, 1].map((s) => ball(r).translate(s * x, y, z))), WHITE];
// the arms seen close in first person: sticks of eight sides round at every joint, hands with digits and claws
const UP = new THREE.Vector3(0, 1, 0), V = (p) => new THREE.Vector3(...p);
const stick = (a, b, r0, r1 = r0) => { const d = V(b).sub(V(a)), l = d.length(); return C(r1, r0, l, 8).translate(0, l / 2, 0).applyQuaternion(new THREE.Quaternion().setFromUnitVectors(UP, d.normalize())).translate(...a); };
const bone = (pts, r0, r1) => { const r = (k) => r0 + ((r1 - r0) * k) / (pts.length - 1); return merge([...pts.map((q, k) => ball(r(k), 1).translate(...q)), ...pts.slice(1).map((q, k) => stick(pts[k], q, r(k), r(k + 1)))]); };
const nail = (at, dir, r, l) => new THREE.ConeGeometry(r, l, 5).translate(0, l / 2, 0).applyQuaternion(new THREE.Quaternion().setFromUnitVectors(UP, V(dir).normalize())).translate(...at);
// n digits from a hand at h, spread across x, reaching down and forward: [the digits, their tips, the way each points]
const digits = (h, n, spread, [dx, dy, dz], r) => { const all = [...Array(n)].map((_, k) => { const o = k - (n - 1) / 2, a = [h[0] + o * spread, h[1], h[2]], t = [a[0] + o * dx, a[1] + dy, a[2] + dz]; return { g: stick(a, t, r, r * 0.75), t, d: [o * dx, dy, dz] }; }); return [all.map((f) => f.g), all.map((f) => f.t), all.map((f) => f.d)]; };
const ellipsoidZ = ([cx, cy, cz], [rx, ry, rz], x, y, side = 1) => cz + side * rz * Math.sqrt(Math.max(0, 1 - ((x - cx) / rx) ** 2 - ((y - cy) / ry) ** 2)); // a point on a body's front (or back) face, to stud it

// the walrus, of the cold: big and slow, fat on a short pair of legs, two tusks, a violet woollen cap; a harpoon tipped with ice
const MORSE = (() => {
  const skin = paint("#9A7262"), dark = paint("#6E4E44"), pad = paint("#C49A86"), ivory = paint("#F2EAD6"), cap = paint(VIOLET), brim = paint(CREAM), strap = paint("#4A3428"), wood = paint(WOOD), ice = paint("#9ADCF0", { emissive: 0x2a6a80, emissiveIntensity: 0.5 });
  return {
    at: { scale: 1.3, hip: 0.4, leg: [0.18, 0], head: [0, 0.8, 0.06], arm: [0.4, 0.58, 0.02], weapon: [0.06, -0.5, 0.12, 0.45, 0, 0], held: 1.2 },
    card: { name: "Morse", nick: "Moumoute", hue: "#3E8BFF", home: "Froid", body: "Graisse : gros et lent, encaisse le froid et les coups", weapon: "Harpon (glaçant) : le tireur d'élite, lent mais un membre touché se brise net (il faut deux harpons pour un bras ou une jambe de grand gabarit, un seul pour la tête) ; clic droit pour viser", action: "La Danse : ceux qui sont tout près dansent 3 s, sans bouger ni tirer", pouvoir: "Dentier à remontoir : un dentier claque des dents, saute sur l'ennemi visé et le mord pièce après pièce 5 s ; il saute pour s'en débarrasser", tip: "le bonnet" },
    torso: [[rough(ball(0.42, 1), 0.03, 71).scale(1, 1.1, 0.85).translate(0, 0.4, 0), skin], [rough(ball(0.3, 1), 0.02, 72).scale(1, 1.1, 0.55).translate(0, 0.36, 0.22), pad], [C(0.43, 0.43, 0.07, 10).scale(1, 1, 0.86).rotateZ(0.6).translate(0, 0.45, 0), strap]],
    head: [[rough(ball(0.25, 1), 0.02, 73).scale(1.05, 0.95, 1).translate(0, 0.14, 0), skin], [merge([-1, 1].map((s) => ball(0.11, 1).scale(1, 0.85, 0.9).translate(s * 0.075, 0.06, 0.2))), pad],
      [merge([new THREE.ConeGeometry(0.03, 0.28, 5).rotateX(Math.PI).translate(-0.07, -0.1, 0.25), new THREE.ConeGeometry(0.03, 0.28, 5).rotateX(Math.PI).translate(0.07, -0.1, 0.25)]), ivory],
      [merge([ball(0.04).translate(0, 0.13, 0.27), ...[-1, 1].map((s) => ball(0.032, 1).scale(0.9, 1.2, 0.6).translate(s * 0.12, 0.22, 0.2))]), BLACK], glints(0.01, 0.11, 0.235, 0.22),
      [merge([C(0.21, 0.25, 0.16, 8).translate(0, 0.36, -0.01), ball(0.07, 1).translate(0, 0.48, -0.01)]), cap], [C(0.255, 0.26, 0.05, 8).translate(0, 0.29, -0.01), brim]],
    arm: [-1, 1].map((s) => { const [, tips, dirs] = digits([s * 0.06, -0.62, 0.13], 4, 0.04, [0.004, -0.06, 0.02], 0.02); return [[bone([[0, 0, 0], [s * 0.06, -0.22, 0.03], [s * 0.06, -0.42, 0.1]], 0.12, 0.085), skin], [rough(ball(0.1, 2), 0.01, 76).scale(1.15, 1.5, 0.5).translate(s * 0.06, -0.56, 0.12), dark], [merge(tips.map((t, k) => nail(t, dirs[k], 0.014, 0.04))), ivory]]; }), // a flipper, four nails at its edge
    leg: [-1, 1].map((s) => [[rough(ball(0.16, 1), 0.02, 74).scale(1, 1.2, 1.1).translate(0, -0.16, 0), skin], [B(0.24, 0.08, 0.34, 0.03).translate(s * 0.03, -0.36, 0.07), dark]]),
    weapon: [[C(0.025, 0.025, 1.7, 6).translate(0, 0.45, 0), wood], [C(0.035, 0.035, 0.08, 6).translate(0, 1.28, 0), strap], [merge([new THREE.ConeGeometry(0.06, 0.24, 4).translate(0, 1.44, 0), ...[-1, 1].map((s) => B(0.14, 0.03, 0.03, 0.01).rotateZ(-s * 0.6).translate(s * 0.05, 1.36, 0))]), ice]],
    shot: { kind: "freeze", damage: 40, speed: 130, fall: 1, every: 0.9, sever: true, along: true, stick: true, trail: 0xbfefff, burst: 0xdff8ff }, // the harpoon itself, point first, fast and slow to come back (the sniper, zoom on the right button): a limb it hits breaks off at once; it stays where it struck
    resist: { freeze: 0.5, blunt: 0.8 }, // fat: the cold and the blows
  };
})();
// the penguin, of the cold: a small black and white egg on two orange feet, flippers for arms, a violet scarf; a shard of ice in the right flipper
const MANCHOT = (() => {
  const black = paint("#1E1A2A"), white = paint("#F4F2EE"), orange = paint("#E8863A"), scarf = paint(VIOLET), ice = paint("#B8ECF8", { emissive: 0x3a8aa0, emissiveIntensity: 0.5, roughness: 0.2 });
  return {
    at: { scale: 0.7, hip: 0.12, leg: [0.1, 0.02], head: [0, 0.8, 0], arm: [0.27, 0.62, 0], weapon: [0.07, -0.4, 0.05, 0.4, 0, 0] },
    card: { name: "Manchot", nick: "Glagla", hue: "#B07CFF", home: "Froid", body: "Plumes serrées : petit et rond, glisse vite sur la glace, craint le feu", weapon: "Éclats de glace (perçant) : un flot rapide et précis qui traverse les corps, bonus à la tête", action: "Le Glaçon : change l'ennemi visé en bloc de glace 4 s ; poussé, il glisse loin ; pris, tape Espace pour la casser", pouvoir: "Bébés manchots : six bébés en file vont serrer l'ennemi visé, chacun gèle la pièce qu'il serre, et le coup suivant la brise" },
    torso: [[rough(ball(0.28, 1), 0.02, 81).scale(1, 1.55, 0.9).translate(0, 0.4, 0), black], [rough(ball(0.24, 1), 0.015, 82).scale(0.92, 1.4, 0.7).translate(0, 0.36, 0.09), white], [C(0.15, 0.19, 0.07, 8).translate(0, 0.78, 0), scarf], [B(0.14, 0.04, 0.16, 0.02).rotateX(0.5).translate(0, 0.08, -0.26), black]],
    head: [[rough(ball(0.19, 1), 0.015, 83).translate(0, 0.12, 0), black], [merge([-1, 1].map((s) => ball(0.06, 1).scale(1, 1, 0.4).translate(s * 0.08, 0.15, 0.155))), white],
      [merge([-1, 1].map((s) => ball(0.03, 1).translate(s * 0.08, 0.15, 0.18))), BLACK], glints(0.009, 0.072, 0.16, 0.205), [new THREE.ConeGeometry(0.05, 0.16, 5).rotateX(Math.PI / 2).translate(0, 0.08, 0.24), orange]],
    arm: [-1, 1].map((s) => [[rough(ball(0.1, 2), 0.006, 41).scale(0.32, 2.1, 0.85).translate(0, -0.2, 0).rotateZ(s * 0.18), black], [ball(0.1, 2).scale(0.2, 1.85, 0.62).translate(-s * 0.014, -0.21, -0.02).rotateZ(s * 0.18), white]]), // flippers, white beneath
    leg: [-1, 1].map(() => [[C(0.04, 0.05, 0.1, 6).translate(0, -0.04, 0), orange], [B(0.13, 0.04, 0.2, 0.015).translate(0, -0.1, 0.06), orange]]),
    weapon: [[new THREE.OctahedronGeometry(0.07).scale(0.8, 2.2, 0.8), ice]],
    shot: { kind: "pierce", damage: 14, size: 1.6, speed: 45, fall: 0, every: 0.17, along: true, stick: true, through: true, trail: 0xd8f6ff, burst: 0xe8fbff }, // a stream of shards, one at a time
    resist: { melt: 1.25, freeze: 0.6 }, // tight feathers: burn (1.5 → 1.25 on 05/12: the weakest in duels, 35 %)
  };
})();
// the fennec, of the desert: quick and light; sand fur, cream chest, muzzle and paws, huge ears, a bushy tail tipped black; a violet scarf, a belt, a wooden boomerang striped violet in the right hand
const FENNEC = (() => {
  const fur = paint("#DDAA66"), cream = paint("#F6E6C8"), ear = paint("#E8A890"), black = paint("#2A1E3A"), white = paint("#FFFFFF"), scarf = paint(VIOLET), belt = paint("#6A4028"), gold = paint("#E8C050"), wood = paint(WOOD);
  return {
    at: { scale: 0.86, hip: 0.56, leg: [0.1, 0], head: [0, 0.44, 0], ear: [0.1, 0.28, -0.02, 0.35], arm: [0.19, 0.33, 0], tail: [0, 0.08, -0.15], weapon: [0.05, -0.36, 0.08, -1.2, 0, 0.3] },
    card: { name: "Fennec", nick: "Fenfen", hue: "#FFB13C", home: "Désert", body: "Fourrure : petit, rapide, résiste au froid, se coupe bien", weapon: "Boomerang (tranchant) : revient à la main, coupe membres et tête", action: "Le Mirage : deux Fenfen identiques apparaissent et copient chacun de tes pas ; tu prends une des trois places au hasard", pouvoir: "Cactus câlin : un cactus fait un gros câlin à l'ennemi visé, six serrées, piquants plantés partout", tip: "les oreilles" },
    torso: [[rough(ball(0.2, 1), 0.02, 51).scale(1, 1.1, 0.85).translate(0, 0.21, 0), fur], [rough(ball(0.13, 1), 0.01, 52).scale(1, 1.25, 0.6).translate(0, 0.21, 0.1), cream],
      [C(0.205, 0.2, 0.06, 8).scale(1, 1, 0.86).translate(0, 0.05, 0), belt], [B(0.08, 0.07, 0.03, 0.01).translate(0, 0.05, 0.17), gold],
      [merge([C(0.13, 0.17, 0.08, 8).translate(0, 0.4, 0), B(0.07, 0.2, 0.03, 0.01).rotateZ(0.15).translate(0.05, 0.31, -0.15), B(0.07, 0.16, 0.03, 0.01).rotateZ(-0.2).translate(-0.02, 0.32, -0.15)]), scarf]],
    head: [[rough(ball(0.19, 1), 0.015, 53).scale(1.1, 0.95, 1).translate(0, 0.16, 0), fur], [merge([new THREE.ConeGeometry(0.1, 0.24, 6).rotateX(Math.PI / 2).translate(0, 0.1, 0.24), ball(0.1, 1).scale(1.3, 0.8, 0.9).translate(0, 0.09, 0.11)]), cream],
      [merge([ball(0.034).translate(0, 0.115, 0.35), ...[-1, 1].map((s) => ball(0.045, 1).scale(0.9, 1.3, 0.6).translate(s * 0.085, 0.2, 0.15))]), black], [merge([-1, 1].map((s) => ball(0.014).translate(s * 0.075, 0.225, 0.175))), white]],
    ear: [-1, 1].map((s) => [[new THREE.ConeGeometry(0.11, 0.38, 4).rotateY(Math.PI / 4).scale(1, 1, 0.4).translate(0, 0.19, 0), fur], [new THREE.ConeGeometry(0.07, 0.28, 4).rotateY(Math.PI / 4).scale(1, 1, 0.2).translate(0, 0.15, 0.025), ear]]),
    arm: [-1, 1].map((s) => { const h = [s * 0.05, -0.355, 0.065], [toes, tips, dirs] = digits([h[0], h[1] - 0.025, h[2] + 0.03], 4, 0.022, [0.004, -0.025, 0.02], 0.017); return [[merge([bone([[0, 0, 0], [s * 0.04, -0.17, 0.01], [s * 0.05, -0.32, 0.05]], 0.065, 0.045), ...tips.map((t, k) => nail(t, dirs[k], 0.006, 0.025))]), fur], [merge([ball(0.05, 2).scale(1, 0.8, 1.1).translate(...h), ...toes]), cream], [C(0.054, 0.054, 0.028, 10).rotateX(-0.25).translate(s * 0.047, -0.29, 0.042), gold]]; }), // a padded paw, a gold bracelet
    leg: [-1, 1].map(() => [[rough(ball(0.1, 1), 0.01, 54).scale(1, 1.5, 1.1).translate(0, -0.1, 0), fur], [merge(chain([[0, -0.18, 0], [0, -0.49, -0.02]], 0.055, 0.04)), fur], [B(0.12, 0.07, 0.22, 0.03).translate(0, -0.525, 0.05), cream]]),
    tail: [[merge([rough(ball(0.07, 1), 0.01, 55), rough(ball(0.12, 1), 0.02, 56).scale(0.95, 0.95, 2).rotateX(-0.25).translate(0, 0, -0.27)]), fur], [rough(ball(0.08, 1), 0.01, 59).scale(1, 1, 1.3).translate(0, 0.08, -0.5), black]],
    weapon: [[merge([-1, 1].map((s) => B(0.3, 0.03, 0.07, 0.01).translate(0.13, 0, 0).rotateY(s * 0.6))), wood], [merge([-1, 1].map((s) => B(0.06, 0.035, 0.072, 0.005).translate(0.2, 0, 0).rotateY(s * 0.6))), paint(VIOLET)]],
    shot: { kind: "cut", damage: 16, size: 1.3, speed: 22, fall: 0, every: 0.25, spin: [0, 22, 0], back: true, cuts: true, burst: 0xe0c090 }, // spinning flat, out on a curve and back to the hand
    resist: { freeze: 0.6, cut: 1.4 }, // fur: warm, but cuts well
  };
})();
// the monitor lizard, of the desert: hunched, scaled, a ridge of plates down its back, a long tail dragging, a forked tongue, a violet sash; a ball of fire in its claws
const VARAN = (() => {
  const scale = paint("#7E8A5A"), band = paint("#4E5A3A"), belly = paint("#D0C894"), claw = paint(CREAM), sash = paint(VIOLET), eye = paint("#E8C040", { emissive: 0x403000 }), tongue = paint("#D86078"), fire = paint("#FF8A30", { emissive: 0xff5010, emissiveIntensity: 1 }), flame = paint("#FFD050", { emissive: 0xffa020, emissiveIntensity: 1 });
  const lean = (g) => g.rotateX(0.35).translate(0, 0.28, 0.06); // the body tipped forward
  return {
    at: { hip: 0.5, leg: [0.15, -0.02], head: [0, 0.56, 0.2], arm: [0.22, 0.42, 0.14], tail: [0, 0.04, -0.12], weapon: [0.03, -0.38, 0.17, 0, 0, 0], lift: 0.9 }, // the fire held out before it
    card: { name: "Varan", nick: "Feufeu", hue: "#FF4A3C", home: "Désert", body: "Écailles : encaisse les piques et les coups, lent à se retourner", weapon: "Boule de feu (brûlant) : tir en cloche, brûle dans la durée ; en plein dessus, fait exploser", action: "Le Piment : l'ennemi visé court tout droit 3 s sans pouvoir s'arrêter ; l'eau l'éteint", pouvoir: "Broche à barbecue : l'ennemi visé tourne près de 3 s sur une broche au-dessus des braises, brûlé face après face" },
    torso: [[lean(rough(ball(0.22, 1), 0.02, 92).scale(1, 1.55, 0.9)), scale], [lean(rough(ball(0.17, 1), 0.01, 93).scale(0.9, 1.4, 0.6).translate(0, -0.02, 0.08)), belly],
      [merge([-0.2, -0.07, 0.06, 0.19].map((t) => lean(B(0.05, 0.07, 0.07, 0.01).translate(0, t, ellipsoidZ([0, 0, 0], [0.22, 0.34, 0.2], 0, t, -1))))), band],
      [merge([C(0.2, 0.21, 0.08, 8).scale(1, 1, 0.9).translate(0, 0.06, 0.03), B(0.1, 0.18, 0.02, 0.005).translate(0, -0.04, 0.22)]), sash]],
    head: [[merge([rough(ball(0.12, 1), 0.012, 94).scale(1, 0.95, 1.15).translate(0, 0.1, 0.06), C(0.05, 0.085, 0.24, 6).rotateX(Math.PI / 2).scale(1, 0.75, 1).translate(0, 0.07, 0.24)]), scale], [B(0.12, 0.04, 0.22, 0.015).translate(0, 0.025, 0.2), belly],
      [merge([-1, 1].map((s) => B(0.07, 0.03, 0.07, 0.01).rotateZ(-s * 0.25).translate(s * 0.07, 0.19, 0.11))), band], [merge([-1, 1].map((s) => ball(0.035, 1).translate(s * 0.1, 0.145, 0.1))), eye],
      [merge([...[-1, 1].map((s) => B(0.01, 0.045, 0.02, 0.003).translate(s * 0.134, 0.145, 0.11)), ...[-1, 1].map((s) => ball(0.012).translate(s * 0.025, 0.09, 0.355))]), BLACK], [merge([B(0.015, 0.008, 0.08, 0.003).translate(0, 0.03, 0.38), ...[-1, 1].map((s) => B(0.015, 0.008, 0.07, 0.003).rotateY(s * 0.35).translate(s * 0.015, 0.03, 0.44))]), tongue]],
    arm: [-1, 1].map((s) => { const h = [s * 0.03, -0.31, 0.13], [fingers, tips, dirs] = digits(h, 4, 0.022, [0.015, -0.06, 0.035], 0.013); return [[merge([bone([[0, 0, 0], [s * 0.03, -0.14, 0.06], [s * 0.03, -0.28, 0.12]], 0.06, 0.045), ball(0.042, 1).scale(1.25, 0.8, 1).translate(...h), ...fingers]), scale], [merge([C(0.064, 0.064, 0.024, 8).rotateX(0.4).translate(s * 0.015, -0.08, 0.03), C(0.053, 0.053, 0.022, 8).rotateX(0.4).translate(s * 0.03, -0.22, 0.095)]), band], [merge(tips.map((t, k) => nail(t, dirs[k], 0.009, 0.04))), claw]]; }), // a scaled arm banded dark, four long clawed fingers
    leg: [-1, 1].map(() => [[rough(ball(0.13, 1), 0.015, 91).scale(1, 1.3, 1.2).translate(0, -0.08, 0), scale], [merge(chain([[0, -0.18, 0.02], [0, -0.3, 0.1], [0, -0.47, 0.04]], 0.07, 0.05)), scale], [B(0.14, 0.06, 0.2, 0.02).translate(0, -0.47, 0.1), scale], [merge([-1, 0, 1].map((k) => new THREE.ConeGeometry(0.02, 0.08, 4).rotateX(Math.PI / 2).translate(k * 0.045, -0.48, 0.23))), claw]]),
    tail: [[merge(chain([[0, 0, 0], [0, -0.2, -0.3], [0.05, -0.42, -0.6], [0.15, -0.5, -0.95], [0.3, -0.52, -1.2]], 0.14, 0.03)), scale], [merge([[0, -0.2, -0.3], [0.05, -0.42, -0.6], [0.15, -0.5, -0.95]].map(([x, y, z], k) => B(0.04, 0.05, 0.05, 0.01).translate(x, y + 0.1 - k * 0.02, z))), band]],
    weapon: [[ball(0.09, 1), fire], [new THREE.ConeGeometry(0.06, 0.16, 5).translate(0, 0.12, 0), flame]],
    shot: { kind: "melt", damage: 10.5, size: 2.2, speed: 17, fall: 11, lob: 0.18, every: 0.3, area: 3.5, cuts: true, trail: 0xff8a30, burst: 0xffb040, splash: 0xff6a20, goo: 0x3a2418 }, // lobbed, it bursts and burns the ground a moment
    resist: { pierce: 0.8, blunt: 0.8 }, // scales (melt 0.4 → 0.8 → 1 on 05/12: the frog, all acid, lost 83–95 % of their duels)
  };
})();
// the ibex, of the mountain: tall and sturdy on hooves, great ridged horns swept back, a beard, a violet sash across the chest; a cut stone in the right hand
const BOUQUETIN = (() => {
  const fur = paint("#A08262"), dark = paint("#6E5440"), cream = paint("#EFE2C8"), horn = paint("#D8C8A0"), hoof = paint("#3A3030"), cloth = paint(VIOLET), leather = paint("#6A4028");
  return {
    at: { scale: 1.25, hip: 0.82, leg: [0.13, 0], head: [0, 0.6, 0.05], arm: [0.29, 0.52, 0], tail: [0, 0.1, -0.2], weapon: [0.05, -0.5, 0.08, 0, 0.3, 0] },
    card: { name: "Bouquetin", nick: "Boumboum", hue: "#A0703C", home: "Montagne", body: "Poil ras et corne : lourd, encaisse les coups, grimpe bien", weapon: "Pierre-tonnerre (contondant) : une grêle de pierres qui écrase et repousse ; ses éclats électrisent", action: "Le Ressort : fonce tête baissée, le premier touché part en boule et rebondit 3 fois", pouvoir: "Avalanche de fromages : un cor de guerre, puis dix-huit meules dévalent sur l'ennemi visé et l'écrasent", tip: "les cornes" },
    torso: [[rough(ball(0.26, 1), 0.025, 102).scale(1, 1.25, 0.85).translate(0, 0.3, 0), fur], [rough(ball(0.17, 1), 0.015, 103).scale(1, 1.3, 0.55).translate(0, 0.28, 0.13), cream],
      [C(0.27, 0.27, 0.07, 10).scale(1, 1, 0.86).rotateZ(-0.6).translate(0, 0.32, 0), cloth], [C(0.2, 0.2, 0.06, 8).scale(1, 1, 0.86).translate(0, 0.08, 0), leather]],
    head: [[C(0.09, 0.12, 0.16, 6).translate(0, 0.04, 0), fur], [rough(ball(0.15, 1), 0.015, 104).scale(0.9, 1, 1.15).translate(0, 0.16, 0.04), fur], [rough(ball(0.085, 1), 0.008, 107).scale(0.8, 0.75, 1.35).translate(0, 0.1, 0.17), cream],
      [merge([ball(0.03).translate(0, 0.12, 0.275), ...[-1, 1].map((s) => ball(0.028, 1).scale(0.9, 1.2, 0.6).translate(s * 0.085, 0.2, 0.15))]), BLACK], glints(0.009, 0.078, 0.21, 0.165),
      [merge([new THREE.ConeGeometry(0.04, 0.14, 4).rotateX(Math.PI).translate(0, 0, 0.19), ...[-1, 1].map((s) => new THREE.ConeGeometry(0.035, 0.12, 4).rotateZ(-s * 1.3).translate(s * 0.15, 0.22, 0))]), dark],
      [merge([-1, 1].flatMap((s) => chain([[s * 0.05, 0.27, 0.02], [s * 0.08, 0.42, -0.02], [s * 0.1, 0.53, -0.13], [s * 0.11, 0.55, -0.27], [s * 0.1, 0.48, -0.38]], 0.05, 0.02))), horn]],
    arm: [-1, 1].map((s, k) => [[bone([[0, 0, 0], [s * 0.04, -0.2, 0.01], [s * 0.05, -0.38, 0.06]], 0.08, 0.055), fur], [rough(ball(0.068, 1), 0.016, 107 + k).scale(1, 0.65, 1).translate(s * 0.05, -0.37, 0.065), cream], [merge([-1, 1].map((d) => rough(ball(0.042, 1), 0.006, 105 + k).scale(0.75, 1.15, 1.1).translate(s * 0.05 + d * 0.022, -0.43, 0.075))), hoof]]), // a tuft at the wrist, a cloven hoof
    leg: [-1, 1].map(() => [[rough(ball(0.13, 1), 0.015, 101).scale(1, 1.5, 1.15).translate(0, -0.14, 0), fur], [merge(chain([[0, -0.26, 0.02], [0, -0.5, -0.06], [0, -0.74, 0]], 0.07, 0.05)), dark], [C(0.065, 0.085, 0.09, 6).translate(0, -0.775, 0.02), hoof]]),
    tail: [[new THREE.ConeGeometry(0.06, 0.14, 5).rotateX(-2.2), dark]],
    weapon: [[rough(B(0.24, 0.2, 0.22, 0.04), 0.03, 106).translate(0, -0.06, 0), paint("#8A8270", { emissive: 0x5a4400 })]], // a dark stone lit yellow from within: the thunder, seen in the hoof
    shot: { kind: "blunt", damage: 6.3, size: 1.8, speed: 19, fall: 12, lob: 0.15, every: 0.4, area: 3, spin: [9, 0, 2], cuts: true, trail: 0x9a9080, burst: 0xb8ac94, zap: 0xffe14a }, // lobbed, tumbling, it shatters into dust and lightning-yellow sparks, no other weapon yellow (user 04/12: one must see who electrocutes; the blue read as the ice shards) (the thunder stone: its shards electrocute, morts.js)
    resist: { blunt: 0.6, freeze: 0.55 }, // short hair and horn: takes the blows; the summits' cold too (05/12: the walrus' harpoon won 100 %, then 74–88 % at 0.7, of their duels)
  };
})();
// the owl, of the mountain: a round head on an egg of feathers, a pale facial disc, great orange eyes, ear tufts, wings for arms, a violet mantle; a fan of steel-edged feathers in the right wing
const CHOUETTE = (() => {
  const feather = paint("#8A6A50"), dark = paint("#5E4636"), face = paint("#EADFC8"), chest = paint("#D8C6A6"), beak = paint("#D8A848"), iris = paint("#F2B030", { emissive: 0x3a2400 }), mantle = paint(VIOLET), feet = paint("#D8B060"), talon = paint("#3A3030"), blade = paint("#C8D0DA", { metalness: 0.6, roughness: 0.3 });
  const C0 = [0, 0.32, 0.14], R0 = [0.23, 0.3, 0.1265];
  return {
    at: { scale: 0.92, hip: 0.22, leg: [0.1, 0.02], head: [0, 0.7, 0], arm: [0.3, 0.58, 0], weapon: [0.06, -0.42, 0.1, 1.3, 1.57, 0] },
    card: { name: "Chouette", nick: "Houhou", hue: "#FF6FD0", home: "Montagne", body: "Plumes : légère, plane et retombe lentement", weapon: "Plumes-lames (tranchant) : en éventail, coupent membres et tête", action: "L'Hypnose : devant elle, la gauche et la droite s'inversent 4 s", pouvoir: "Art contemporain : une plume dessine un pictogramme dans chaque pièce de l'ennemi visé, la tête d'abord", tip: "les aigrettes" },
    torso: [[rough(ball(0.3, 1), 0.025, 112).scale(1, 1.3, 0.9).translate(0, 0.36, 0), feather], [rough(ball(0.23, 1), 0.015, 113).scale(1, 1.3, 0.55).translate(...C0), chest],
      [merge([[-0.08, 0.22], [0.06, 0.3], [-0.03, 0.4], [0.1, 0.18], [0, 0.14], [-0.11, 0.34], [0.12, 0.4]].map(([x, y]) => ball(0.022).scale(1.4, 0.7, 0.5).translate(x, y, ellipsoidZ(C0, R0, x, y)))), dark],
      [C(0.2, 0.33, 0.16, 8).scale(1, 1, 0.9).translate(0, 0.66, 0), mantle], [merge([-1, 0, 1].map((k) => B(0.07, 0.02, 0.24, 0.01).rotateY(k * 0.3).rotateX(-0.5).translate(k * 0.05, 0.08, -0.28))), dark]],
    head: [[rough(ball(0.25, 1), 0.02, 114).scale(1.1, 0.92, 0.95).translate(0, 0.18, 0), feather], [ball(0.2, 1).scale(1.15, 1, 0.35).translate(0, 0.17, 0.17), face],
      [merge([-1, 1].map((s) => C(0.07, 0.07, 0.03, 10).rotateX(Math.PI / 2).translate(s * 0.085, 0.2, 0.235))), iris], [merge([-1, 1].map((s) => ball(0.04, 1).scale(1, 1, 0.5).translate(s * 0.085, 0.2, 0.255))), BLACK], glints(0.012, 0.07, 0.22, 0.27),
      [new THREE.ConeGeometry(0.035, 0.1, 4).rotateX(Math.PI + 0.4).translate(0, 0.1, 0.25), beak], [merge([-1, 1].map((s) => new THREE.ConeGeometry(0.05, 0.16, 4).rotateZ(-s * 0.4).translate(s * 0.17, 0.4, 0))), dark]],
    arm: [-1, 1].map((s, k) => [[merge([rough(ball(0.14, 2), 0.012, 115 + k).scale(0.38, 1.9, 1), ...[0, 1, 2, 3].map((j) => ball(1, 1).scale(0.03, 0.07, 0.035).translate(s * 0.035, -0.3, -0.06 + j * 0.05))]).translate(s * 0.02, -0.2, -0.02).rotateZ(s * 0.12), feather], [merge([0, 1, 2, 3, 4].map((j) => ball(1, 1).scale(0.014, 0.11 - Math.abs(j - 1.5) * 0.012, 0.036).rotateX(0.18 * (j - 2)).translate(s * 0.03, -0.42 + j * 0.018, -0.08 + j * 0.042))).rotateZ(s * 0.12), dark]]), // a wing, its primaries fanned
    leg: [-1, 1].map(() => [[rough(ball(0.08, 1), 0.01, 111).scale(1, 1.3, 1).translate(0, -0.08, 0), chest], [merge([-1, 0, 1].map((k) => B(0.035, 0.035, 0.12, 0.01).rotateY(k * 0.4).translate(k * 0.04, -0.2, 0.06))), feet], [merge([-1, 0, 1].map((k) => new THREE.ConeGeometry(0.015, 0.05, 4).rotateX(Math.PI / 2 + 0.6).translate(k * 0.065, -0.21, 0.13))), talon]]),
    weapon: [[merge([-1, 0, 1].map((k) => ball(0.05, 1).scale(0.7, 3.6, 0.12).translate(0, 0.22, 0).rotateZ(k * 0.4))), blade], [merge([-1, 0, 1].map((k) => B(0.012, 0.3, 0.016, 0.003).translate(0, 0.2, 0.006).rotateZ(k * 0.4))), dark], [C(0.03, 0.03, 0.1, 6), mantle]],
    shot: { kind: "cut", damage: 10, size: 1.5, speed: 30, fall: 1, every: 0.25, count: 2, fan: 0.08, along: true, spin: [0, 14, 0], stick: true, cuts: true, trail: 0xe8eef4, burst: 0xc8d0da, pieces: [[ball(0.05, 1).scale(0.7, 3.6, 0.12), blade], [B(0.012, 0.3, 0.016, 0.003).translate(0, 0, 0.006), dark]] }, // two blades at a time, each rolling on itself
    resist: {}, // feathers (burnt 1.5 → 1.25 → 1 on 05/12: the frog's acid won 92–95 % of their duels)
  };
})();
// the frog, of the countryside: crouched on folded legs, a wide flat head, eyes on top, a mouth from ear to ear, a violet neckerchief; a gourd of glowing acid at the hip
const GRENOUILLE = (() => {
  const skin = paint("#6EA040"), dark = paint("#3E6A2A"), belly = paint("#E6DE9E"), eye = paint("#D8E060"), mouth = paint("#3A2A30"), kerchief = paint(VIOLET), gourd = paint("#B08048"), cork = paint(WOOD), acid = paint("#9AF060", { emissive: 0x40a020, emissiveIntensity: 0.8 });
  const C0 = [0, 0.22, 0], R0 = [0.31, 0.27, 0.2565];
  return {
    at: { scale: 0.8, hip: 0.32, leg: [0.17, -0.04], head: [0, 0.44, 0.06], arm: [0.28, 0.34, 0.06], weapon: [0.3, 0.12, 0.02, 0, 0, 0], weaponOn: "torso" },
    card: { name: "Grenouille", nick: "Croacroa", hue: "#5CE05C", home: "Campagne", body: "Peau nue : saute haut et loin, craint le froid", weapon: "Crachat d'acide (brûlant) : en cloche, fait fondre un membre ; à la tête, volatilise", action: "La Gonfle : l'ennemi visé gonfle 6 s, énorme, lent et facile à toucher ; chaque saut le dégonfle", pouvoir: "Écureuil enragé : un écureuil bondit sur l'ennemi visé et le mord de pièce en pièce 5 s ; il saute pour s'en débarrasser" },
    torso: [[rough(ball(0.27, 1), 0.02, 122).scale(1.15, 1, 0.95).translate(...C0), skin], [rough(ball(0.2, 1), 0.015, 123).scale(1.1, 1, 0.55).translate(0, 0.18, 0.12), belly],
      [merge([[-0.12, 0.3], [0.1, 0.36], [0.03, 0.2], [-0.06, 0.42], [0.18, 0.24]].map(([x, y]) => ball(0.045).scale(1, 1, 0.4).translate(x, y, ellipsoidZ(C0, R0, x, y, -1)))), dark],
      [merge([C(0.17, 0.2, 0.05, 8).translate(0, 0.45, 0), new THREE.ConeGeometry(0.12, 0.14, 4).rotateX(Math.PI).rotateY(Math.PI / 4).scale(1, 1, 0.4).translate(0, 0.38, 0.2)]), kerchief]],
    head: [[rough(ball(0.23, 1), 0.02, 124).scale(1.3, 0.6, 1).translate(0, 0.06, 0.02), skin], [ball(0.2, 1).scale(1.3, 0.4, 0.95).translate(0, 0, 0.04), belly],
      [new THREE.CylinderGeometry(0.3, 0.3, 0.014, 16, 1, true, -1.3, 2.6).scale(1, 1, 0.78).translate(0, 0.035, 0.02), mouth],
      [merge([-1, 1].map((s) => ball(0.085, 1).translate(s * 0.14, 0.17, 0.06))), skin], [merge([-1, 1].map((s) => ball(0.07, 1).translate(s * 0.15, 0.19, 0.1))), eye], [merge([-1, 1].map((s) => B(0.07, 0.025, 0.02, 0.005).translate(s * 0.155, 0.19, 0.17))), BLACK]],
    arm: [-1, 1].map((s) => { const h = [s * 0.04, -0.255, 0.11], [fingers, tips] = digits(h, 4, 0.024, [0.016, -0.05, 0.028], 0.009); return [[merge([bone([[0, 0, 0], [s * 0.05, -0.12, 0.06], [s * 0.04, -0.24, 0.1]], 0.05, 0.035), ball(0.03, 1).scale(1.25, 0.7, 1.1).translate(...h), ...fingers]), skin], [merge([...tips.map((t) => ball(0.016, 1).translate(...t)), ...[[0.02, -0.06, 0.045], [-0.015, -0.15, 0.08]].map(([x, y, z]) => ball(0.016, 1).scale(1, 1, 0.4).translate(s * 0.03 + x, y, z))]), dark]]; }), // long fingers with round sticky pads, dark spots
    leg: [-1, 1].map((s) => [[rough(ball(0.13, 1), 0.015, 121).scale(1.1, 0.9, 1.4).translate(s * 0.03, -0.08, 0.02), skin], [merge(chain([[s * 0.05, -0.12, 0.12], [s * 0.06, -0.26, -0.06]], 0.065, 0.045)), skin], [B(0.15, 0.04, 0.28, 0.015).translate(s * 0.06, -0.3, 0.06), skin], [merge([-1, 0, 1].map((k) => ball(0.025).translate(s * 0.06 + k * 0.05, -0.3, 0.21))), dark]]),
    weapon: [[merge([ball(0.08, 1).translate(0, -0.04, 0), ball(0.05, 1).translate(0, 0.06, 0)]), gourd], [C(0.02, 0.025, 0.04, 6).translate(0, 0.12, 0), cork], [C(0.082, 0.082, 0.03, 8).translate(0, -0.04, 0), acid]],
    shot: { kind: "melt", damage: 25, size: 2, speed: 15, fall: 12, lob: 0.2, every: 0.25, area: 3, mouth: true, keep: true, trail: 0x9af060, burst: 0xb8ff80, splash: 0x7ad040, pieces: [[rough(ball(0.09, 1), 0.015, 131), acid]] }, // spat from the mouth, the gourd stays in hand
    resist: { freeze: 1.6 }, // bare skin: dreads the cold
  };
})();
// the rabbit, of the countryside: cream fur, long ears, big feet, a violet waistcoat with gold buttons, a quiver of quills on its back; a fan of quills in the right hand
const LAPIN = (() => {
  const fur = paint("#E8E0D4"), back = paint("#A89888"), pink = paint("#E8A0A8"), vest = paint(VIOLET), button = paint("#E8C050"), quiver = paint("#6A4028"), quill = paint("#3A3040");
  const C0 = [0, 0.22, 0], R0 = [0.2, 0.24, 0.176], up = [-Math.sin(0.4), Math.cos(0.4)];
  return {
    at: { scale: 0.92, hip: 0.46, leg: [0.11, -0.03], head: [0, 0.46, 0.02], ear: [0.07, 0.29, -0.02, 0.15], arm: [0.19, 0.36, 0], tail: [0, 0.06, -0.19], weapon: [0.04, -0.34, 0.08, 0.7, 0, -0.25], held: 0.9 },
    card: { name: "Lapin", nick: "Pinpin", hue: "#F5F5F5", home: "Campagne", body: "Fourrure épaisse : rapide, de grands bonds, fragile", weapon: "Piquants (perçant) : une gerbe continue qui se plante dans le premier corps, bonus à la tête", action: "Le Chapeau : un pouf de fumée, et il échange sa place avec l'ennemi visé ; un mur entre les deux l'arrête", pouvoir: "Poupée vaudou : six épingles plantées dans une poupée, chacune pique l'ennemi visé au même endroit (la tête compte double)", tip: "les oreilles" },
    torso: [[rough(ball(0.2, 1), 0.02, 132).scale(1, 1.2, 0.88).translate(...C0), vest], [rough(ball(0.13, 1), 0.01, 133).scale(0.8, 1.4, 0.6).translate(0, 0.24, 0.1), fur],
      [merge([0.14, 0.24, 0.34].map((y) => ball(0.018).translate(0.09, y, ellipsoidZ(C0, R0, 0.09, y)))), button],
      [C(0.06, 0.05, 0.42, 6).rotateZ(0.4).translate(-0.04, 0.3, -0.2), quiver], [merge([-0.03, 0, 0.03].map((k) => new THREE.ConeGeometry(0.015, 0.16, 4).rotateZ(0.4).translate(-0.04 + up[0] * 0.29 + k, 0.3 + up[1] * 0.29, -0.2 + k))), quill]],
    head: [[rough(ball(0.17, 1), 0.015, 135).scale(1, 0.95, 1).translate(0, 0.15, 0), fur], [merge([-1, 1].map((s) => ball(0.065, 1).translate(s * 0.05, 0.08, 0.13))), WHITE], [ball(0.025).translate(0, 0.12, 0.19), pink],
      [B(0.05, 0.05, 0.015, 0.005).translate(0, 0.03, 0.17), WHITE], [merge([-1, 1].map((s) => ball(0.04, 1).scale(0.9, 1.3, 0.6).translate(s * 0.08, 0.19, 0.13))), BLACK], glints(0.011, 0.07, 0.205, 0.155)],
    ear: [-1, 1].map(() => [[rough(ball(0.07, 1), 0.008, 136).scale(0.9, 3.6, 0.45).translate(0, 0.24, 0), back], [ball(0.05, 1).scale(0.8, 3.2, 0.3).translate(0, 0.24, 0.02), pink]]),
    arm: [-1, 1].map((s) => { const h = [s * 0.04, -0.32, 0.07]; return [[bone([[0, 0, 0], [s * 0.03, -0.15, 0.02], [s * 0.04, -0.29, 0.06]], 0.055, 0.04), fur], [merge([rough(ball(0.048, 2), 0.008, 137).scale(1, 0.85, 1.15).translate(...h), ...[-1, 0, 1].map((o) => ball(0.019, 1).translate(h[0] + o * 0.022, h[1] - 0.03, h[2] + 0.035))]), WHITE]]; }), // a fluffy white paw, three toes
    leg: [-1, 1].map(() => [[rough(ball(0.12, 1), 0.015, 131).scale(1, 1.35, 1.25).translate(0, -0.12, 0), fur], [merge(chain([[0, -0.26, -0.02], [0, -0.42, -0.04]], 0.05, 0.04)), fur], [B(0.13, 0.07, 0.34, 0.03).translate(0, -0.425, 0.08), fur]]),
    tail: [[rough(ball(0.08, 1), 0.01, 134), WHITE]],
    weapon: [[merge([-1, 0, 1].map((k) => new THREE.ConeGeometry(0.018, 0.3, 4).translate(0, 0.15, 0).rotateZ(k * 0.3))), quill]],
    shot: { kind: "pierce", damage: 5, size: 1.8, speed: 38, fall: 3, every: 0.2, count: 2, fan: 0.07, along: true, stick: true, burst: 0xd8d0c8, pieces: [[new THREE.ConeGeometry(0.018, 0.3, 4), quill]] }, // a spray, two at a time
    resist: { freeze: 0.6, pierce: 1.3, cut: 1.3, blunt: 1.3 }, // thick fur, but frail
  };
})();
// the three builds, from the body's height: the big take more and hit harder but fire less often and make a bigger target, the small the other way round, and they slip under what stops the tall
// shortcut: numbers guessed, to tune once bots fight
const BUILDS = [{ name: "Petit", below: 1, life: 60, power: 0.6, rate: 1.4 }, { name: "Moyen", below: 2, life: 100, power: 1, rate: 1 }, { name: "Grand", below: Infinity, life: 180, power: 1.5, rate: 0.7 }];
const SPECIES = [MORSE, MANCHOT, FENNEC, VARAN, BOUQUETIN, CHOUETTE, GRENOUILLE, LAPIN];
const build = (f) => {
  const { g, add } = rig(), a = f.at;
  g.scale.setScalar(a.scale ?? 1);
  const torso = add(f.torso, 0, a.hip, 0), head = add(f.head, ...a.head, torso);
  const ears = (f.ear ?? []).map((e, k) => { const s = k ? 1 : -1, p = add(e, s * a.ear[0], a.ear[1], a.ear[2], head); p.rotation.z = -s * a.ear[3]; return p; });
  const arms = f.arm.map((e, k) => add(e, (k ? 1 : -1) * a.arm[0], a.arm[1], a.arm[2], torso));
  const legs = f.leg.map((e, k) => add(e, (k ? 1 : -1) * a.leg[0], a.hip, a.leg[1]));
  const tail = f.tail && add(f.tail, ...a.tail, torso);
  [torso, head, ...arms, ...legs].forEach((p, k) => (p.pc = k)); // each piece's number, as the smooth heroes have them (heros.js finds them by it, wherever they hang)
  const [wx, wy, wz, rx, ry, rz] = a.weapon, weapon = add(f.weapon, -wx, wy, wz, a.weaponOn === "torso" ? torso : arms[0]); // in the right hand, arms[0] (the character faces +z): the offsets are written for the left, mirrored
  weapon.rotation.set(rx, -ry, -rz);
  const hand = weapon.parent.remove(weapon), height = new THREE.Box3().setFromObject(g, true).max.y; // its height without what it holds
  hand.add(weapon);
  return { g, torso, head, ears, arms, legs, tail, weapon, hip: a.hip, eye: (a.hip + a.head[1] + 0.17) * (a.scale ?? 1), lift: a.weaponOn === "torso" ? 0 : a.lift ?? 0.15, card: f.card, resist: f.resist ?? {}, shot: { ...f.shot, pieces: f.shot.pieces ?? f.weapon }, height, build: BUILDS.find((b) => height < b.below), held: a.held };
};
// the pose at time u: gait 0 standing (breathing, looking round, ears turning, tail swaying), 1 walking
const pose = (who, u, gait = 0) => {
  const w = Math.sin(u * 9) * gait, breath = Math.sin(u * 2) * (1 - gait);
  who.legs.forEach((l, k) => (l.rotation.x = (k ? -w : w) * 0.6));
  who.arms.forEach((a, k) => (a.rotation.x = (k ? w : -w) * 0.5 - (k ? 0 : who.lift * (1 - gait))));
  who.torso.position.y = who.hip + Math.abs(Math.cos(u * 9)) * 0.035 * gait + breath * 0.006;
  who.torso.rotation.x = 0.12 * gait;
  const foot = who.legs.filter((l) => l.parent);
  if (foot.length === 1) { // one leg: hops, 70 % of a hop in the air and a squat to push off; leaning over the leg, the arms out
    const p = (u * 5) % 1, air = gait > 0.05 && p < 0.7 ? Math.sin((Math.PI * p) / 0.7) : 0, squat = gait > 0.05 && p >= 0.7 ? Math.sin((Math.PI * (p - 0.7)) / 0.3) : 0, side = who.legs.indexOf(foot[0]) ? -1 : 1;
    if (who.air > 0 && !air) who.landed = true; // the caller raises the dust
    Object.assign(who, { air, squat });
    foot[0].rotation.x = 0.5 * squat - 0.35 * air;
    who.torso.position.y -= 0.06 * squat;
    who.torso.rotation.z = side * 0.12;
    who.arms.forEach((a, k) => (a.rotation.z = (k ? -1 : 1) * (0.25 + 0.35 * air) * Math.min(1, gait * 3)));
  } else who.air = who.squat = 0;
  who.head.rotation.x = -0.1 * gait + breath * 0.03;
  who.head.rotation.y = Math.sin(u * 0.7) * 0.35 * (1 - gait);
  who.ears.forEach((e, k) => (e.rotation.x = Math.max(0, Math.sin(u * 1.3 + k * 2) - 0.85) * -2)); // now and then one turns back, listening
  if (who.tail) { who.tail.rotation.y = Math.sin(u * (gait > 0.5 ? 9 : 1.6)) * 0.3; who.tail.rotation.x = 0.25 * gait; }
};
export { SPECIES, build, pose };
