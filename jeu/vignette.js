// The world at the final level of detail: monde.html joins the centre and the four territories (its body's data-zone="centre,desert,froid,montagne,campagne").
// The grid stays carte.js's; the kit (kit.js) hides it; town.js lays the town out. Seen at eye height or from above at 3/4, with ambient occlusion baked once at load (?ao=0 without, ?ao=1 half as strong).
import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { musique } from "./musique.js";
import { sons } from "./sons.js";
import { echelle } from "./volumes.js";
import { EVENTS, HALF, PADS, PASSAGES, SOLID, STOREY, WADE, WADING, at, cellAt, cells, colourOf, groundOf, hash, mapPicture, MONUMENTS, nom, NOMS as REGIONS, shade, SPOT, startOf, walkable } from "./carte.js";
import { titrer, sens } from "./titres.js";
import { cine } from "./cine.js";
import * as kit from "./kit.js";
import { BOONS, token } from "./bonus.js";
import { MORTS, mortPar, DECOR, MONSTRE, PAR_TYPE } from "./morts.js";
import { town } from "./town.js";
import { desert } from "./desert.js";
import { froid } from "./froid.js";
import { montagne } from "./montagne.js";
import { campagne } from "./campagne.js";
import * as vx from "./voxelfx.js";
import { SPECIES, build, pose as stand } from "./especes.js";
import { MONSTERS, dieu as faireDieu, monstresPrets } from "./monstres.js";
import { portrait } from "./portraits.js";
import { heros, deathClock, smooth01 } from "./heros.js";
import { deathT, EDUR, MORT, HIT } from "../poc/corps.js";
import { perfPanel } from "./perf.js";
import { bancs, STUDIO } from "./bancs.js";
import { machine, consoleLue, lus, vider, copier, partiesLues, partiesVider, plante, contexte, plantagesLus, plantagesVider } from "./rapports.js";
import { NIVEAUX, NIVEAUX_CSS, niveauBoutons, niveauGarde, niveauLu } from "./niveaux.js";
import { coder, decoder, cap, CACHE, BOUCLIER, ETOURDI } from "../src/etat.js";

const [X0, Z0, X1, Z1] = (document.body.dataset.box ?? "-17,7,17,47").split(",").map(Number); // the box shown, in metres, on the cells' edges
let EYE = 1.6; // the eye: 1.6 m with no body, else the species' own (see embody)
const SPEED = 7, STEP = 1.3, { DIRS } = kit;
const asked = new URLSearchParams(location.search), ZONES = (document.body.dataset.zone ?? "centre").split(","), DESERT = ZONES.includes("desert"), FROID = ZONES.includes("froid"), MONTAGNE = ZONES.includes("montagne"), CAMPAGNE = ZONES.includes("campagne"), TOWN = ZONES.includes("centre");
const vers = (step) => window.chargement?.vers(step); // the loading screen's next step (monde.html), its text painted before the step holds the page
let NET = null, HUMAINS = new Set(), distant = 0; // a game with other humans (accueil.js' reseau): their bodies are puppets here; distant > 0 while a death or a limb told by the network is played
let ROOM = null, ME = null, BOTS = new Set(), CAST = null, NOMS = {}; // NOMS: species → the first name of the human playing it (« alias David », user 02/12) // the game the room launched (lancer, at the end): its players, my species, its bots; none before
let accueil = false, compte = 0, t0 = 0; // accueil: the room over the world, nobody in it, the camera flying round; compte: the 3 2 1 before a game, everyone still
const DEBUG = asked.has("debug"); // ?debug (user 01/12): the bots stand still in a row in the empty studio (03/12), no teams, a menu to take any blow
const [TX0, TZ0, TX1, TZ1] = [Math.max(X0, -55), Math.max(Z0, -55), Math.min(X1, 55), Math.min(Z1, 55)]; // the town's part of the box: the centre is 110 m a side

// ---- the game's light, the sun low for longer shadows, sharp
const renderer = new THREE.WebGLRenderer({ antialias: asked.get("aa") !== "0" }); // ?aa=0: no MSAA (measuring the weak GPUs, 06/12)
renderer.setPixelRatio(Math.min(devicePixelRatio, 2)); // the screen's own pixels: at 1.5 on a Retina screen the picture was blown up and looked smeared (user, 2026-11-30)
renderer.setSize(innerWidth, innerHeight);
renderer.shadowMap.enabled = true;
const souls = []; // the essences on the ground (see frame)
const heroes = (window.heroes = heros(renderer)); // the heroes in the new smooth look, drawn over the world (the old bodies unseen, still taking the shots)
renderer.shadowMap.type = THREE.PCFSoftShadowMap; // soft edges, as the reference (user, 2026-11-30)
renderer.toneMapping = THREE.AgXToneMapping; // a film curve: muted, harmonious colours instead of raw ones (user's reference, 2026-11-30)
renderer.shadowMap.autoUpdate = false; // drawn on demand, in frame()
const LEGER = { ombre: 2, loin: 1, vie: 1, hud: 1 }; let hudN = 0, hudDt = 0; // the light mode for a slow CPU, set by the calibration (calibrate): shadows every N frames, the fog (and what is drawn) nearer, the little life hidden sooner
window.leger = LEGER;
let shadowed = 0;
document.body.prepend(renderer.domElement);
const scene = new THREE.Scene();
const filed = (n0, cat) => { for (const o of scene.children.slice(n0)) if (!o.isLight) o.userData.cat ??= cat; }; // the debug's perf panel (perf.js): what was built since n0 is that part of the game
scene.fog = new THREE.Fog(0xbcd3e6, 60, 160); // its colour and reach set by the territory's weather, below
const FOV = Number(asked.get("fov") ?? 75), camera = new THREE.PerspectiveCamera(FOV, innerWidth / innerHeight, 0.05, 400);
camera.rotation.order = "YXZ";
const hemi = new THREE.HemisphereLight(0xbfd4ff, 0x8a6a4a, 1.5);
scene.add(hemi);
const sun = new THREE.DirectionalLight(0xffe2b8, 2.4), SUN = new THREE.Vector3(-50, 42, -35), SUNDIR = SUN.clone().normalize();
const follow = (x, z) => { sun.target.position.set(x, 0, z); sun.position.copy(SUN).add(sun.target.position); }; // the shadows' box goes along with the eye, so they hold on any size of map
follow(0, 28);
sun.castShadow = true;
sun.shadow.mapSize.setScalar(Number(asked.get("ombre") ?? 4096)); // ?ombre=2048: a smaller map (measuring the weak GPUs, 06/12)
Object.assign(sun.shadow.camera, { left: -34, right: 34, top: 34, bottom: -34, near: 1, far: 160 });
sun.shadow.camera.layers.enable(kit.SHADOW_ONLY); // the stones' plain boxes (kit.instances proxy) cast for them
sun.shadow.bias = -0.0004;
sun.shadow.normalBias = 0.03;
sun.target.userData.moves = true; // follow(): the frozen world (below) must not hold it
scene.add(sun, sun.target);
addEventListener("resize", () => {
  camera.aspect = innerWidth / innerHeight;
  camera.updateProjectionMatrix();
  renderer.setSize(innerWidth, innerHeight);
});

const kind = groundOf; // what the ground is at a point: carte.js's rule for the whole town
const inside = (c) => c.x > TX0 && c.x < TX1 && c.z > TZ0 && c.z < TZ1;
const FZ1 = Math.min(Z1, -55), MX1 = Math.min(X1, -55), CZ0 = Math.max(Z0, 55); // the cold's part of the box: all of it lies north of the centre; the mountain's, west of it; the countryside's, south
await vers("territoires");
const T = TOWN && town(scene, TX0, TZ0, TX1, TZ1), D = DESERT && desert(scene, X0, Z0, X1, Z1), F = FROID && froid(scene, X0, Z0, X1, FZ1), M = MONTAGNE && montagne(scene, X0, Z0, MX1, Z1), C = CAMPAGNE && campagne(scene, X0, CZ0, X1, Z1); // the territories keep to their own cells
const lands = [T, D, F, M, C].filter(Boolean), parts = Object.fromEntries(Object.keys(lands[0].parts).map((k) => [k, lands.flatMap((l) => l.parts[k])]));
if (T) parts.props = parts.props.filter(([, x, y, z]) => y > 0 || !lands.some((l) => l !== T && l.parts.keep.some((b) => x > b.x0 && x < b.x1 && z > b.z0 && z < b.z1))); // nothing of the town's at the foot of a territory's stairs
const RISK = { sunk: new Set(), lava: new Set(), water: new Set() }; // the danger zones' state (below): the fallen bridge's cells, the cells under the lava's or the river's flood
const decks = T?.decks, floor = (x, z) => RISK.sunk.has(cellAt(x, z)) ? -0.8 - WADING : ({ desert: D, froid: F, montagne: M, campagne: C })[cellAt(x, z)?.zone]?.floor?.(x, z) ?? (cellAt(x, z)?.type === "canal" ? -0.8 - WADING : 0); // floor: the ground's height under the feet, the town's all at 0 but in its canals, waded (user 2026-11-30)
heroes.ground = floor; // the blood pools lie on it (heros.js)

// the town's ground: one quad per cell, drawn by the kit's shader (the desert lays its own)
let solVille = null; // its material: the end ceremony repaints it with the winners' soil (cine.js)
if (TOWN) {
  const pos = [];
  for (const c of cells) if (inside(c) && c.type !== "canal" && c.type !== "bridge") for (const [dx, dz] of [[-1, -1], [-1, 1], [1, 1], [-1, -1], [1, 1], [1, -1]]) pos.push(c.x + dx, 0, c.z + dz);
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.computeVertexNormals();
  const ground = new THREE.Mesh(g, kit.groundMaterial(kind, TX0 - 1, TZ0 - 1, TX1 + 1, TZ1 + 1));
  ground.receiveShadow = true;
  scene.add(ground); solVille = ground.material;
}
{ // a plain plane beyond, under the desert too, not over the town's canals
  const frame = new THREE.Shape([[-400, -400], [400, -400], [400, 400], [-400, 400]].map(([x, z]) => new THREE.Vector2(x, z)));
  const sea = [[HALF, HALF], [395, HALF], [395, 395], [-395, 395], [-395, HALF], [-HALF, HALF]]; // the countryside's wedge opens onto the sea past the south rampart
  const hole = TOWN && FROID && MONTAGNE && CAMPAGNE ? [[X0, Z0], [X1, Z0], [X1, TZ0], [TX1, TZ0], [TX1, TZ1], ...sea] // the cold's strip, the town, the mountain's and the countryside's wedges, the sea
    : TOWN && FROID && MONTAGNE ? [[X0, Z0], [X1, Z0], [X1, TZ0], [TX1, TZ0], [TX1, TZ1], [TX0, TZ1], [X0, -X0]] // the cold's strip, the town and the mountain's wedge, one hole (the desert lays its own ground)
    : TOWN && FROID ? [[X0, Z0], [X0, TZ0], [TX0, TZ0], [TX0, TZ1], [TX1, TZ1], [TX1, TZ0], [X1, TZ0], [X1, Z0]] // the town's and the cold's side by side, one hole (they meet at TZ0 = FZ1 = -55)
    : TOWN ? [[TX0, TZ0], [TX0, TZ1], [TX1, TZ1], [TX1, TZ0]] : FROID ? [[X0, Z0], [X0, FZ1], [X1, FZ1], [X1, Z0]] : MONTAGNE ? [[X0, X0], [X0, -X0], [-55, 55], [-55, -55]] : CAMPAGNE && [[-55, 55], [55, 55], ...sea]; // the mountain's wedge, its neighbours' cells left on the plane // the crevasse and the gorge go down through it; froid.js lays the plane's part in its box
  if (hole) frame.holes.push(new THREE.Path(hole.map(([x, z]) => new THREE.Vector2(x, z))));
  const beyond = new THREE.Mesh(new THREE.ShapeGeometry(frame).rotateX(Math.PI / 2), kit.paint(DESERT ? "#D8B27A" : FROID ? "#E2E9F2" : MONTAGNE ? "#C8B060" : CAMPAGNE ? "#8EA040" : "#9A8A72", { side: THREE.DoubleSide }));
  beyond.position.y = -0.03;
  beyond.receiveShadow = true;
  scene.add(beyond);
}

// ---- the canals: stone walls down to the water, the wooden bridges (town.js puts the coping, the ropes and the parapets)
if (TOWN) {
  const pos = [], uv = [];
  for (const c of cells) if (inside(c) && c.type !== "canal") DIRS.forEach(([a, b], k) => {
    const n = at(c.i + a, c.j + b);
    if (n?.type !== "canal") return;
    const ex = c.x + a, ez = c.z + b, [px, pz] = [-b, a], p = [ex - px, ez - pz], q = [ex + px, ez + pz], u = (v) => (v[0] + v[1]) / 2;
    if (c.type === "bridge") return;
    pos.push(p[0], -2.6, p[1], q[0], -2.6, q[1], q[0], 0, q[1], p[0], -2.6, p[1], q[0], 0, q[1], p[0], 0, p[1]);
    uv.push(u(p) / 2, -1.3, u(q) / 2, -1.3, u(q) / 2, 0, u(p) / 2, -1.3, u(q) / 2, 0, u(p) / 2, 0);
  });
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  g.computeVertexNormals();
  const walls = new THREE.Mesh(g, kit.paint(0xffffff, { map: kit.stoneTexture, side: THREE.DoubleSide, flatShading: false }));
  walls.receiveShadow = true;
  scene.add(walls);
  const bed = new THREE.Mesh(new THREE.PlaneGeometry(TX1 - TX0, TZ1 - TZ0).rotateX(-Math.PI / 2), kit.paint("#2E5A5A"));
  bed.position.set((TX0 + TX1) / 2, -2.6, (TZ0 + TZ1) / 2);
  const water = new THREE.Mesh(new THREE.PlaneGeometry(TX1 - TX0, TZ1 - TZ0).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: "#5DBFB5", roughness: 0.15, transparent: true, opacity: 0.82 }));
  water.position.set((TX0 + TX1) / 2, -0.8, (TZ0 + TZ1) / 2);
  water.userData.cat = "eau";
  water.receiveShadow = true;
  scene.add(bed, water);
  for (const { x0, z0, x1, z1, cells: on, stones } of decks.values()) {
    const dg = new THREE.BoxGeometry(x1 - x0, 0.45, z1 - z0), duv = dg.attributes.uv;
    for (let k = 0; k < duv.count; k++) duv.setXY(k, duv.getX(k) * (x1 - x0) / 2, duv.getY(k) * (z1 - z0) / 2);
    const bridge = new THREE.Mesh(dg, kit.paint(0xffffff, { map: kit.plankTexture }));
    bridge.position.set((x0 + x1) / 2, -0.17, (z0 + z1) / 2);
    bridge.castShadow = bridge.receiveShadow = true;
    if (!stones) { scene.add(bridge); continue; }
    const g = new THREE.Group(); // the bridge that falls (the danger zones, below): its deck and parapets move as one
    g.userData.moves = true;
    g.add(bridge); kit.build(g, { props: [], stones, blocks: [] });
    const x = (x0 + x1) / 2, z = (z0 + z1) / 2;
    for (const c of g.children) { c.position.x -= x; c.position.z -= z; } // turns round its own middle as it falls
    g.position.set(x, 0, z); scene.add(g);
    g.traverse((o) => { o.name ||= "pont-faible"; }); // the Rust port finds it by name in the world it exports
    T.weak = { g, cells: on, x, z };
  }
}
// ---- a portcullis where a road leaves the centre, at the foot of its territory's stairs: two pillars in the stairs' stone, a lintel, an iron grille that H lowers or raises
const GATES = [T && D && { x: TX1, z: 0, out: [1, 0], stone: "#E0B888", zone: "desert" }, T && F && { x: 0, z: TZ0, out: [0, -1], stone: "#A8A4B4", zone: "froid" }, T && M && { x: TX0, z: 0, out: [-1, 0], stone: "#B8A888", zone: "montagne" }, T && C && { x: 0, z: TZ1, out: [0, 1], zone: "campagne", stone: "#C4C0A2" }].filter(Boolean), W = 3; // the stairs run 6 m wide from the cliff's foot
const across = ({ x, z, out: [ox, oz] }, a, b) => [x + a * ox - b * oz, z + a * oz + b * ox]; // a along the road, out of the centre; b across it
const block = (g, a, y, b, sa, sy, sb) => { const [x, z] = across(g, a, b); return g.out[0] ? kit.place(x, y, z, sa, sy, sb) : kit.place(x, y, z, sb, sy, sa); };
for (const g of GATES) { // each pillar a plinth, a shaft girt by two bands, a stepped capital under a violet cap; the lintel a cornice, a pediment and two merlons over it; the trim, violet and gold, in kit's gatework
  const dark = shade(g.stone, -0.15), light = shade(g.stone, 0.07);
  const gi = GATES.indexOf(g);
  for (const s of [-1, 1]) { // no two pillars alike (user 02/12: « des différences de partout comme la herse »): plinth, bands, capital and merlon each their own size and height; the faces the trim sits on stay put
    const b = s * (W + 0.45), j = (m) => hash(gi * 41 + s * 7 + 20, m + 400) - 0.5, v = (x, m, a) => x * (1 + j(m) * a);
    parts.blocks.push([block(g, j(1) * 0.12, v(0.3, 2, 0.5), b + j(3) * 0.12, v(2.0, 4, 0.16), v(0.6, 5, 0.5), v(1.25, 6, 0.16)), shade(dark, j(20) * 0.1)], [block(g, 0, 3.6, b, 1.5, 6.0, v(0.85, 7, 0.2)), g.stone],
      [block(g, j(8) * 0.04, 1.6 + j(9) * 0.6, b, v(1.62, 10, 0.06), v(0.24, 11, 0.6), v(0.97, 12, 0.12)), dark], [block(g, j(13) * 0.04, 5.3 + j(14) * 0.5, b, v(1.62, 15, 0.06), v(0.24, 16, 0.6), v(0.97, 17, 0.12)), dark],
      [block(g, 0, 6.75, b + j(18) * 0.06, v(1.75, 19, 0.08), 0.3, v(1.0, 21, 0.14)), light], [block(g, 0, 7.05, b + j(22) * 0.08, v(1.95, 23, 0.08), 0.3, v(1.15, 24, 0.14)), g.stone], [block(g, 0, 7.3, b + j(25) * 0.08, v(2.05, 26, 0.06), 0.2, v(1.25, 27, 0.12)), kit.VIOLET],
      [block(g, j(28) * 0.1, 7.6 + j(29) * 0.1, s * 2.3 + j(30) * 0.4, v(1.0, 31, 0.25), v(0.4, 32, 0.5), v(0.6, 33, 0.4)), shade(g.stone, j(34) * 0.1)]);
    const [ax, az] = across(g, -0.8, s * W), [bx, bz] = across(g, 0.8, s * (W + 0.9));
    parts.solids.push({ x0: Math.min(ax, bx), z0: Math.min(az, bz), x1: Math.max(ax, bx), z1: Math.max(az, bz), y: 7.4 });
  }
  const lj = (m) => hash(gi * 43 + 9, m + 450) - 0.5, cuts = [-W, -W + 2 * W * (0.25 + 0.2 * (lj(1) + 0.5)), W - 2 * W * (0.2 + 0.25 * (lj(2) + 0.5)), W]; // the lintel in three stones of their own lengths, each a little proud or sunk
  for (let q = 0; q < 3; q++) parts.blocks.push([block(g, lj(3 + q) * 0.06, 6.8 + lj(6 + q) * 0.06, (cuts[q] + cuts[q + 1]) / 2, 1.4 + lj(9 + q) * 0.08, 0.8, cuts[q + 1] - cuts[q] - 0.03), shade(g.stone, lj(12 + q) * 0.12)]);
  const pc = lj(15) * 0.5; // the pediment off the middle
  parts.blocks.push([block(g, 0, 6.35, 0, 1.5, 0.1, 2 * W), kit.VIOLET], [block(g, 0, 7.3, 0, 1.6, 0.2, 2 * W + 0.2), light], [block(g, 0, 7.75, pc, 1.2, 0.7 + lj(16) * 0.2, 2.6 + lj(17) * 0.4), g.stone], [block(g, 0, 8.17 + lj(16) * 0.1, pc, 1.35, 0.14, 2.9 + lj(17) * 0.4), kit.VIOLET]);
  parts.props.push(["gatework", g.x, 0, g.z, 1, Math.atan2(-g.out[1], g.out[0])]);
}
// the jump pads of the territories built, the game's only spots drawn; nothing of the decor on them nor at their edge
const pads = PADS.filter(([x, z]) => x > X0 && x < X1 && z > Z0 && z < Z1 && ({ centre: T, desert: D, froid: F, montagne: M, campagne: C })[cellAt(x, z)?.zone]).map(([x, z, tx, tz]) => ({ x, z, y: floor(x, z), tx, tz }));
parts.props = parts.props.filter(([, x, , z]) => pads.every((p) => Math.hypot(x - p.x, z - p.z) > 2.2 && Math.hypot(x - p.tx, z - p.tz) > 1.8));
parts.props.push(...pads.map(({ x, y, z, tx, tz }) => ["pad", x, y, z, 1, Math.atan2(x - tx, z - tz)])); // its chevron pointing where it throws
parts.props.push(...pads.map(({ x, z, tx, tz }) => ["landing", tx, Math.max(floor(tx, tz), ...parts.solids.filter((b) => tx > b.x0 && tx < b.x1 && tz > b.z0 && tz < b.z1).map((b) => b.y)), tz, 1, Math.atan2(x - tx, z - tz)])); // and where it lands, a rune on the ground (a roof's top, a mesa's)
// where two worlds meet, ruins at each mouth of a defile: stubs of pillars and a fallen lintel, half in the one world's stone, half in the other's; cover on the way in
const RUINSTONE = { froid: "#A8A4B4", desert: "#E0B888", montagne: "#B8A888", campagne: "#C4C0A2" }, ruins = [];
for (const sx of [-1, 1]) for (const sz of [-1, 1]) {
  const row = cells.filter((c) => c.type === "passage" && Math.sign(c.x) === sx && Math.sign(c.z) === sz).sort((a, b) => a.x - b.x);
  if (!row.length || !row.every((c) => ({ desert: D, froid: F, montagne: M, campagne: C })[c.zone])) continue;
  const worlds = [...new Set(row.map((c) => c.zone))];
  for (const [m, o] of [[row[0], -1], [row.at(-1), 1]]) {
    const y = floor(m.x, m.z), ok = (x, z) => walkable(cellAt(x, z)) && !["passage", "path", "stairs"].includes(cellAt(x, z).type) && Math.abs(floor(x, z) - y) < 0.1;
    for (let k = 0; k < 6; k++) {
      const x = m.x + o * (3 + hash(m.i + k, 160) * 6), z = m.z + (k % 2 ? 1 : -1) * (2.6 + hash(m.j, k + 160) * 3), h = k === 5 ? 0.6 : 0.8 + hash(k, m.i + 161) * 2.4, [w, d] = k === 5 ? [k % 2 ? 0.8 : 3, k % 2 ? 3 : 0.8] : [0.9, 0.9]; // the last one a fallen lintel
      if (!ok(x, z) || !ok(x - w / 2, z - d / 2) || !ok(x + w / 2, z + d / 2)) continue;
      parts.blocks.push([kit.place(x, y + h / 2, z, w, h, d), RUINSTONE[worlds[(k + (o > 0)) % worlds.length]]]);
      parts.solids.push({ x0: x - w / 2, z0: z - d / 2, x1: x + w / 2, z1: z + d / 2, y: y + h });
      ruins.push({ x0: x - w / 2 - 1, z0: z - d / 2 - 1, x1: x + w / 2 + 1, z1: z + d / 2 + 1 });
    }
  }
}
parts.props = parts.props.filter(([, x, , z]) => ruins.every((r) => x < r.x0 || x > r.x1 || z < r.z0 || z > r.z1));
kit.build(scene, parts);
// the countryside's rope bridges, each built apart: a disc through its rails cuts it down into the torrent; it is back 15 s later
const ropes = (C?.bridges ?? []).map((b) => {
  const g = new THREE.Group();
  g.userData.moves = true; // kit.batch: it falls when cut
  kit.build(g, b);
  scene.add(g);
  const xs = b.cells.map((c) => c.x), zs = b.cells.map((c) => c.z);
  return { ...b, g, cut: 0, x0: Math.min(...xs) - 1, x1: Math.max(...xs) + 1, z0: Math.min(...zs) - 1, z1: Math.max(...zs) + 1 };
});
await vers("lissage");
if (asked.get("lisse") !== "0") kit.smoothWorld(scene); // ?lisse=0: the old facets, to compare
if (asked.get("batch") !== "0") kit.batch(scene); // the still decor in few draws; ?batch=0 to compare
if (asked.get("ao") !== "0") { const t0 = performance.now(); kit.bakeAO(renderer, scene, X0 - 1, Z0 - 1, X1 + 1, Z1 + 1, { strength: Number(asked.get("ao") ?? 2), cold: FROID && 0x34406e }); console.log(`ambient occlusion baked in ${Math.round(performance.now() - t0)} ms`); }

const grilles = GATES.map((g, gi) => { // the grille and the wall it makes while down
  // forged by hand, not ruled (user 02/12: « trop régulier / symétrique »): eleven round bars of their own thickness, spaced unevenly, each bent and of its own length; straps at their own heights that sag and tilt; lozenges in some gaps only; bosses, lozenges and spikes each their own size
  const bars = [], tips = [], r = (k, a) => (hash(gi * 37 + k, 211) - 0.5) * a, Z = (k) => -W + 0.15 + (k * (2 * W - 0.3)) / 10 + (k % 10 ? r(k, 0.5) : 0), foot = (k) => r(k + 50, 0.5);
  const bow = (k) => r(k + 80, 0.26), tilt = (y) => r(y * 10 + 90, 0.36), sag = (y) => 0.04 + Math.abs(r(y * 10 + 95, 0.18)), HS = [0.5, 1.4, 2.3, 3.1].map((y, i) => y + r(i + 120, 0.3)); // a bar's bend across the road, a strap's slope and droop
  const strapY = (y, z) => y + tilt(y) * (z / W) - sag(y) * (1 - (z / W) ** 2);
  for (let k = 0; k < 11; k++) {
    const z = Z(k), f = foot(k), b = bow(k), tw = r(k + 60, 0.05);
    const th = 0.045 + Math.abs(r(k + 65, 0.06)), shaft = new THREE.CylinderGeometry(th, th + 0.015, 3.3 - f, 7, 6).translate(0, 1.65 + f / 2, 0), pos = shaft.attributes.position;
    for (let v = 0; v < pos.count; v++) { const t = (pos.getY(v) - f) / (3.3 - f); pos.setZ(v, pos.getZ(v) + b * Math.sin(Math.PI * t) + tw * t); } // bent a little, leaning a little
    bars.push(shaft.translate(0, 0, z));
    const sp = 0.15 + Math.abs(r(k + 70, 0.4)), sw = 0.08 + Math.abs(r(k + 71, 0.03));
    tips.push(new THREE.ConeGeometry(sw, sp, 5).rotateX(Math.PI).rotateY(r(k + 72, 1)).translate(0, f - sp / 2, z), new THREE.CylinderGeometry(0.095, 0.1, 0.08, 8).translate(0, f + 0.08, z));
    for (const y of HS) if (y > f + 0.15) { const t = (y - f) / (3.3 - f), bz = z + b * Math.sin(Math.PI * t) + tw * t; tips.push(new THREE.IcosahedronGeometry(0.075 + Math.abs(r(k * 7 + y * 10, 0.05)), 0).scale(1.3, 1, 1).translate(0, strapY(y, bz), bz)); }
    if (k < 10 && hash(gi * 37 + k, 212) > 0.35) { const m = (z + Z(k + 1)) / 2, q = 0.24 + Math.abs(r(k + 75, 0.12)); bars.push(new THREE.BoxGeometry(0.05, q, q).rotateX(Math.PI / 4 + r(k + 76, 0.5)).translate(0, 2.7 + r(k + 77, 0.4), m)); }
  }
  for (const y of HS) { // a strap: a slightly twisted flat bar, along a sagging, tilted line
    const strap = new THREE.BoxGeometry(0.15, 0.15, 2 * W, 1, 1, 16), pos = strap.attributes.position;
    for (let v = 0; v < pos.count; v++) { const z = pos.getZ(v); pos.setY(v, pos.getY(v) + strapY(y, z)); pos.setX(v, pos.getX(v) + r(y * 10 + 97, 0.04) * (z / W)); }
    bars.push(strap);
  }
  const grille = new THREE.Group().add(new THREE.Mesh(mergeGeometries(bars), kit.paint("#3B3540")), new THREE.Mesh(mergeGeometries(tips.map((t) => (t.index ? t.toNonIndexed() : t))), kit.paint("#E0B050", { metalness: 0.3, roughness: 0.5 })));
  grille.children.forEach((m) => (m.castShadow = true));
  grille.position.set(...across(g, -0.15, 0).toSpliced(1, 0, 3.3)); // up, just before the first step
  grille.rotation.y = g.out[0] ? 0 : Math.PI / 2; // its bars across the road
  grille.userData.moves = true; // G in ?debug lowers it (frame())
  scene.add(grille);
  const [ax, az] = across(g, -0.5, -W), [bx, bz] = across(g, 0.2, W);
  grille.wall = { x0: Math.min(ax, bx), z0: Math.min(az, bz), x1: Math.max(ax, bx), z1: Math.max(az, bz), y: 6.4, y0: 3.3 }; // y0 follows the grille's foot: no way under it below the head
  parts.solids.push(grille.wall);
  return grille;
});
const open = (zone) => grilles.some((g, k) => GATES[k].zone === zone && !g.down); // a territory whose grille is up
// a rockfall in the defile between two built territories, on their border: the way closed with its territory
const built = { centre: T, desert: D, froid: F, montagne: M, campagne: C }, heaps = [];
for (const sx of [-1, 1]) for (const sz of [-1, 1]) {
  const row = cells.filter((c) => c.type === "passage" && Math.sign(c.x) === sx && Math.sign(c.z) === sz);
  if (!row.length || !row.every((c) => built[c.zone])) continue;
  const x = sx * Math.abs(row[0].z), z = row[0].z, base = floor(row[0].x, z), stones = [[], []];
  for (let k = 0; k < 18; k++) { const r = 0.45 + hash(k, 71) * 0.65; stones[k % 2].push(kit.rough(new THREE.IcosahedronGeometry(r, 0), 0.25, k).translate((hash(k, 72) - 0.5) * 3, r * 0.5 + Math.floor(k / 6) * 0.85, (hash(k, 73) - 0.5) * 1.6)); }
  const heap = new THREE.Group().add(...stones.map((g, k) => new THREE.Mesh(mergeGeometries(g), kit.paint(k ? "#C89870" : "#6E5A58")))); // the two worlds' rock, brown-violet and sandstone
  heap.children.forEach((m) => (m.castShadow = m.receiveShadow = true));
  heap.position.set(x, base, z);
  heap.visible = false;
  heap.wall = { x0: x - 1.8, z0: z - 1, x1: x + 1.8, z1: z + 1, y: -1e3, base };
  parts.solids.push(heap.wall);
  heap.userData.moves = true; // G in ?debug drops it
  scene.add(heap);
  heaps.push(heap);
}
// the two defiles the map calls tunnels: roofed over in rock 3.4 m up, from one mouth to the other, glowing crystals along their walls
for (const [, px, pz] of PASSAGES.filter(([name]) => name === "Tunnel")) {
  const row = cells.filter((c) => c.type === "passage" && Math.sign(c.x) === Math.sign(px) && Math.sign(c.z) === Math.sign(pz));
  if (!row.length || !row.every((c) => built[c.zone])) continue;
  const roof = [], glow = [];
  for (const c of row) {
    const y = floor(c.x, c.z) + 3.4;
    roof.push(kit.rough(new THREE.BoxGeometry(2.3, 2.6, 2.6, 2, 1, 2), 0.18, c.i * 7 + c.j).translate(c.x, y + 1.3, c.z));
    parts.solids.push({ x0: c.x - 1, z0: c.z - 1.3, x1: c.x + 1, z1: c.z + 1.3, y: y + 2.6, y0: y });
    if (hash(c.i, c.j + 150) < 0.4) for (const side of [-1, 1]) glow.push(new THREE.ConeGeometry(0.12, 0.7, 5).rotateX(side * 1.9).translate(c.x + (hash(c.j, side) - 0.5), y - 1.2 - hash(c.i, side) * 0.8, c.z + side * 0.92));
  }
  const tunnel = new THREE.Group().add(new THREE.Mesh(mergeGeometries(roof), kit.paint("#6E5A58")), ...(glow.length ? [new THREE.Mesh(mergeGeometries(glow), kit.paint("#7FE0D0", { emissive: 0x3fb0a0 }))] : []));
  tunnel.children.forEach((m) => (m.castShadow = m.receiveShadow = true));
  scene.add(tunnel);
}
addEventListener("keydown", (e) => {
  if (!DEBUG || e.code !== "KeyG") return; // the portcullises and rubble, for the mock-up's checks (H is the help now)
  grilles.forEach((g) => (g.down = !g.down));
  for (const h of heaps) {
    h.down = !h.down;
    Object.assign(h, { visible: h.down, v: 0 }).position.y = h.wall.base + 14; // it comes down from the walls
    const w = h.wall; if (h.down && me.x > w.x0 && me.x < w.x1 && me.z > w.z0 && me.z < w.z1) me.x = me.x < h.position.x ? w.x0 - 0.1 : w.x1 + 0.1; // out of its way
  }
});

// ---- the fire walls: along every border, the centre's square and the diagonals from its corners out, giant fire halos as tall as the wall (jeu/voxelfx.js HALO, the user's pick 2026-12-01), in the colour of the territory beyond (green the campagne, orange the desert, gold the mountain, glacier blue the cold); 20 m high at most and half see-through (user 2026-12-01), a big one every 2.4 m, overlapping, smaller ones rising off the ground; a diagonal has two rows, one per side's colour, each seen only from the other side: whichever side you stand, a border burns in the colour beyond it; seen through, the next world; not a wall to the feet (after the bake: it is no ground)
const FIRE = { campagne: "#5CFF5A", desert: "#FF7418", montagne: "#FFC21E", froid: "#38A8FF" }; // the cold's glacier blue: a white one melted into the snow (user 2026-12-01)
const veil = new THREE.Mesh(new THREE.BufferGeometry(), vx.haloMaterial({ time: { value: 0 }, dens: { value: 0.5 }, size: { value: 1 } }));
{
  const C = 55, pos = [], halo = [], meta = [], tint = [], away = [], fade = [], clip = ([ax, az], [bx, bz]) => { // the part of a border inside the box
    let t0 = 0, t1 = 1;
    for (const [p, d, lo, hi] of [[ax, bx - ax, X0, X1], [az, bz - az, Z0, Z1]]) {
      if (!d) { if (p < lo || p > hi) return null; continue; }
      const [u, v] = [(lo - p) / d, (hi - p) / d].sort((m, n) => m - n);
      t0 = Math.max(t0, u); t1 = Math.min(t1, v);
    }
    return t1 > t0 && [[ax + (bx - ax) * t0, az + (bz - az) * t0], [ax + (bx - ax) * t1, az + (bz - az) * t1]];
  };
  const beyond = (x, z) => Math.abs(x) > Math.abs(z) ? (x > 0 ? "desert" : "montagne") : (z > 0 ? "campagne" : "froid"); // the territory a point outside the centre's square lies in
  const quad = [[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]];
  const rnd = (n) => hash(Math.round(n), 41), K = 0.095, KH = 0.0615; // carte.js's hash takes integers; K, KH: the POC's halos scaled down to a wall 20 m high at most, half see-through (user 2026-12-01: « 20 m de haut grand max », « faut pouvoir voir à travers »)
  const corners = [[1, 1], [1, -1], [-1, -1], [-1, 1]];
  corners.forEach(([sx, sz], k) => [[[sx * C, sz * C], corners[(k + 1) % 4].map((v) => v * C)], [[sx * C, sz * C], [sx * HALF, sz * HALF]]].forEach((seg, diag) => { // from each corner, a side of the square to the next corner and a diagonal out
    const part = clip(...seg);
    if (!part) return;
    const [[ax, az], [bx, bz]] = part, len = Math.hypot(bx - ax, bz - az), dx = (bx - ax) / len, dz = (bz - az) / len, nx = dz, nz = -dx, mx = (ax + bx) / 2, mz = (az + bz) / 2, heading = Math.atan2(dz, dx);
    const add = (s, w, h, seed, rising, side, hex) => { // a halo at s metres along the border, its foot on the highest ground at the line (the diagonals run on a ridge 15 to 24 m high: the flames burn on its top, not hidden behind it)
      const x = ax + dx * s + nx * side * 0.5, z = az + dz * s + nz * side * 0.5, foot = Math.max(...[-2, 0, 2].map((v) => floor(x + nx * v, z + nz * v))) - 0.5, c = new THREE.Color().setStyle(hex, THREE.LinearSRGBColorSpace); // display colours as they are
      const f = Math.min(1, 0.15 + Math.min(s, len - s) / 7); // dimmed over its last 6 m, so a wall's end melts away rather than stops (user 2026-12-01)
      w = Math.min(w, 2 * (Math.min(s, len - s) + 4)); // its flame's foot stays on its border, at most a few metres past a corner
      for (const [px, py] of quad) { pos.push(px, py, 0); halo.push(x, z, w, h); meta.push(seed, rising, foot, heading); tint.push(c.r, c.g, c.b); away.push(diag ? nx * side : 0, diag ? nz * side : 0); fade.push(f); }
    };
    for (const side of diag ? [1, -1] : [1]) {
      const hex = FIRE[diag ? beyond(mx + nx * side * 10, mz + nz * side * 10) : beyond(mx * 2, mz * 2)], o = side > 0 ? 0 : 10, key = k * 97 + diag * 31 + side * 7; // the second row shifted half a step
      for (let i = 0; 1 + K * (25 * (i - 1) + o) < len - 1; i++) { const s = Math.min(1 + K * (25 * i + o), len - 1); add(s, K * (75 + rnd(key + i) * 25), KH * (260 + rnd(key + i + 7) * 90), rnd(key + i + 3), 0, side, hex); } // the big ones, the wall's height, overlapping
      for (let q = 0; q < len / 3; q++) add(1 + rnd(key + q + 70) * (len - 2), K * (30 + rnd(key + q + 90) * 25), KH * (60 + rnd(key + q + 110) * 50), rnd(key + q + 130), 1, side, hex); // the rising ones
    }
  }));
  const g = veil.geometry;
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("halo", new THREE.Float32BufferAttribute(halo, 4));
  g.setAttribute("meta", new THREE.Float32BufferAttribute(meta, 4));
  g.setAttribute("tint", new THREE.Float32BufferAttribute(tint, 3));
  g.setAttribute("away", new THREE.Float32BufferAttribute(away, 2));
  g.setAttribute("fade", new THREE.Float32BufferAttribute(fade, 1));
  const n = pos.length / 18, order = new Uint32Array(n), d = new Float32Array(n), index = new THREE.BufferAttribute(new Uint32Array(n * 6), 1);
  g.setIndex(index);
  let sx = Infinity, sz = 0;
  veil.onBeforeRender = (r, sc, cam) => { // laid over, the halos must be drawn far to near: sorted by their distance to the eye, again once it moved a metre
    if ((cam.position.x - sx) ** 2 + (cam.position.z - sz) ** 2 < 1) return;
    sx = cam.position.x; sz = cam.position.z;
    for (let q = 0; q < n; q++) { order[q] = q; d[q] = (halo[q * 24] - cam.position.x) ** 2 + (halo[q * 24 + 1] - cam.position.z) ** 2; }
    order.sort((i, j) => d[j] - d[i]);
    for (let q = 0; q < n; q++) for (let v = 0; v < 6; v++) index.array[q * 6 + v] = order[q] * 6 + v;
    index.needsUpdate = true;
  };
  veil.frustumCulled = false;
  veil.renderOrder = 1; // after the clouds, which write their depth: a cloud behind the flames no longer paints over them (user 2026-12-01), one in front still hides them
  // the halos no longer shown (user 02/12: « les halos de flammes enlève-les, c'est moche »): built still, for the borders' data, never added
}

const N_SKY = scene.children.length;
// ---- the weather of the territory the eye stands in: its sky, its sun, its clouds; crossing into another, they turn in a couple of seconds (after the AO's bake: the sky and the clouds are no ground)
const WEATHER = { // zenith, horizon (the fog's colour too), fog's reach, sun, its strength, the hemisphere's sky and ground, its strength, the clouds' cover, how much sun their shadows take, their colour and glow (where they show), the snow, the high streaks of cloud (the aurora removed 04/12, user: « c'est moche »)
  centre: { zenith: "#4F86C6", vx: 0, horizon: "#D4DEE6", reach: 150, sun: "#FFF0D4", power: 2.9, sky: "#C2D6EA", ground: "#7A6A56", fill: 1.9, clouds: 0.75, shade: 0.5, cloud: "#F4F5F6", glow: "#C2CAD2", snow: 0, streaks: 0 }, // a spring day up north: blue between big white clouds drifting east, their shadows sweeping the streets, the sun warm in the gaps (the grey low sky was gloomy, user 02/12)
  desert: { zenith: "#E9A95E", vx: 0, horizon: "#FBE2AE", reach: 175, sun: "#FFD8A0", power: 3.4, sky: "#FFE4B4", ground: "#B07444", fill: 1.2, clouds: 0, shade: 0, snow: 0, streaks: 0 }, // bright, a yellow-orange sky, a sun that beats down
  froid: { zenith: "#2F6F8F", vx: 0, horizon: "#F0C6CF", reach: 150, sun: "#FFC2A0", power: 2.8, sky: "#9EC4E8", ground: "#7C8ED4", fill: 1.9, clouds: 0, shade: 0, snow: 1, streaks: 1 }, // a polar day that never ends: a teal sky going rose at the horizon, a rose sun, blue shadows, high streaks of cloud, snow blown by the wind
  campagne: { vx: 0, zenith: "#2F8FE8", horizon: "#E4F2DC", reach: 170, sun: "#FFF6DC", power: 3.3, sky: "#CFE8FF", ground: "#86B040", fill: 2.0, clouds: 0.8, shade: 0.45, cloud: "#A4AAB0", glow: "#E4EAF0", snow: 0, streaks: 0 }, // after the shower: a washed deep blue sky, a bright sun, big white clouds whose shadows sweep the meadows, green light thrown back up, a rainbow in the gorge's spray
  montagne: { zenith: "#3A74B8", vx: 0, horizon: "#E8D8B2", reach: 175, sun: "#FFE6B0", power: 3.0, sky: "#BCD6F0", ground: "#8A7A40", fill: 1.6, clouds: 0, shade: 0, snow: 0, streaks: 0 }, // high and clear: a deep blue sky going beige at the horizon, a warm sun
};
const sky = new THREE.Mesh(new THREE.SphereGeometry(380, 32, 16), new THREE.ShaderMaterial({
  side: THREE.BackSide, depthWrite: false, fog: false, uniforms: { zenith: { value: new THREE.Color() }, horizon: { value: new THREE.Color() }, vx: { value: 0 }, ...vx.U },
  vertexShader: "varying vec3 vW; void main() { vW = (modelMatrix * vec4(position, 1.0)).xyz; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
  fragmentShader: `uniform vec3 zenith, horizon; uniform float vx; varying vec3 vW;\n${vx.SKY}\nvoid main() { vec3 d = normalize(vW - cameraPosition), c = mix(horizon, zenith, pow(max(d.y, 0.0), 0.5)); if (vx > 0.001) c = mix(c, vxLin(vxSky(d, cameraPosition)), vx); gl_FragColor = vec4(c, 1.0);\n#include <colorspace_fragment>\n}`, // the voxel page's sky where the weather says (the campagne), the plain gradient elsewhere
}));
sky.frustumCulled = false;
sky.renderOrder = -1;
const puffs = []; // the clouds: smooth round puffs (user 02/12, all smooth), five a cloud, a low heavy layer over the whole map
for (let k = 0; k < 185; k++) {
  const cx = (hash(k, 1) - 0.5) * 640, cz = (hash(k, 2) - 0.5) * 640, cy = 40 + hash(k, 3) * 14, s = 9 + hash(k, 4) * 12;
  for (let p = 0; p < 5; p++) puffs.push(new THREE.IcosahedronGeometry(s * (0.55 + hash(k, p + 10) * 0.45), 1).scale(1, 0.45, 1).translate(cx + (p - 2) * s * 0.75, cy + hash(k, p + 20) * s * 0.25, cz + (hash(k, p + 30) - 0.5) * s));
}
const cloudShape = kit.weld(mergeGeometries(puffs)), // welded; 80 faces a puff, not 180: −55 % for the same soft lumps once smooth-shaded (07/12, laptop)
  cloudPaint = new THREE.MeshLambertMaterial({ color: "#DADDE0", emissive: "#6E747B", flatShading: false, transparent: true, fog: false }), clouds = new THREE.Group();
for (const dx of [-640, 0, 640]) clouds.add(Object.assign(new THREE.Mesh(cloudShape, cloudPaint), { dx })); // three fields side by side: the wind carries them, the sky wraps every 640 m
scene.add(sky, clouds);
const bands = []; // the cold's clouds: long thin streaks high up, drawn out by the wind, the sky seen between them
for (let k = 0; k < 45; k++) {
  const cx = (hash(k, 41) - 0.5) * 640, cz = (hash(k, 42) - 0.5) * 640, cy = 75 + hash(k, 43) * 15, l = 50 + hash(k, 44) * 90;
  bands.push(new THREE.IcosahedronGeometry(1, 1).scale(l, 0.6 + hash(k, 45) * 0.6, 2.5 + hash(k, 46) * 4).rotateY((hash(k, 47) - 0.5) * 0.25).translate(cx, cy, cz));
}
const bandShape = mergeGeometries(bands), bandPaint = new THREE.MeshLambertMaterial({ color: "#FFF2F6", emissive: "#D2C2D6", flatShading: false, transparent: true, depthWrite: false, fog: false }), streaks = new THREE.Group();
for (const dx of [-640, 0, 640]) streaks.add(Object.assign(new THREE.Mesh(bandShape, bandPaint), { dx }));
scene.add(streaks);
// the snow falling round the eye, where the weather has some: flakes in a 50 m box that follows it, each falling and swaying on its own, small white diamonds
const flakes = new THREE.Points(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(Array.from({ length: 12000 * 3 }, (_, k) => hash(k, 90) * 50), 3)), new THREE.ShaderMaterial({
  transparent: true, depthWrite: false, uniforms: { time: { value: 0 }, eye: { value: new THREE.Vector3() }, amount: { value: 0 }, feet: { value: 0 } },
  vertexShader: `uniform float time, amount, feet; uniform vec3 eye; varying float vOn;
void main() {
  vec3 p = position;
  float low = step(fract(p.x * 5.3), 0.12); // some blow along the ground instead of falling
  p.y -= time * (1.1 + fract(p.x * 7.13) * 0.7) * (1.0 - low);
  p.x += time * (2.5 + low * 6.0) + 4.0 * sin(time * 0.35); // the wind, eastward, in gusts
  p.xz += vec2(sin(time * 0.9 + p.z), cos(time * 0.7 + p.x)) * 0.5;
  p = mod(p - eye + 25.0, 50.0) - 25.0 + eye;
  if (low > 0.5) p.y = feet + fract(position.y * 1.7) * 0.7 + 0.2 * sin(time * 2.0 + position.z); // the ground's height under the eye: shortcut, it floats off a cliff's edge
  vec4 mv = modelViewMatrix * vec4(p, 1.0);
  gl_Position = projectionMatrix * mv;
  gl_PointSize = min(70.0 / -mv.z, 7.0);
  vOn = step(fract(position.y * 3.7), amount);
}`,
  fragmentShader: "varying float vOn; void main() { vec2 d = gl_PointCoord - 0.5; if (dot(d, d) > 0.25 || vOn < 0.5) discard; gl_FragColor = vec4(1.0, 1.0, 1.0, 0.9);\n#include <colorspace_fragment>\n}",
}));
flakes.frustumCulled = false;
scene.add(flakes);
filed(N_SKY, "ciel");
// their shadows: the layer seen from above once, white on black, read by every lit material along the sun's ray from the point lit; the wind slides it
const cloudMap = new THREE.WebGLRenderTarget(256, 256, { wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping }), above = new THREE.OrthographicCamera(-320, 320, 320, -320, 1, 500);
above.position.set(0, 300, 0);
above.up.set(0, 0, -1);
above.lookAt(0, 0, 0);
{
  const was = [renderer.getClearColor(new THREE.Color()), renderer.getClearAlpha()], white = new THREE.MeshBasicMaterial();
  clouds.children.forEach((m) => Object.assign(m, { material: white }).position.setX(m.dx));
  renderer.setClearColor(0x000000, 1);
  renderer.setRenderTarget(cloudMap);
  renderer.render(clouds, above);
  renderer.setRenderTarget(null);
  renderer.setClearColor(...was);
  clouds.children.forEach((m) => (m.material = cloudPaint));
  white.dispose();
}
// the world in grey, what plays in colour (user 03/12: « mettre tout le jeu en gris … sauf les personnages qui sont en couleurs / les projectiles etc »): grisK fades the décor's,
// the sky's, the water's and the world's life's own shaders (no pass more, patched at the end of the loading); gris.base = the chosen strength (?gris=0–100 or the
// Visuel bench, debug only), at 1 while the walker lies dead (user 03/12: « rester en gris tant qu'on ne réapparaît pas »), a moment on a spell it takes, ½ through the sudden death
const grisK = { value: 0 }, gris = { base: Math.min(100, Math.max(0, +asked.get("gris") || 0)) / 100, t: 9, hold: 0, mort: false }; // the N key and its saved choice gone (user 03/12)
try { localStorage.removeItem("tohu-gris"); } catch {}
const grisFlash = (hold) => { gris.t = 0; gris.hold = hold; };
// each one sees in colour where its team is at home, the rest grey (user 03/12: « être clair de l'effet pour soi / pour les autres »): the same ground as the ×1,25 bonus, its home
// unless an enemy took its monument, and the territories its team took; Tohubourg always in colour; local only, each machine paints its own walker's view.
// One byte a cell, linearly filtered (the borders soft), read where each fragment stands; the shaders that know no place (the sky) take the eye's territory
const NEUTRE = 0.85, grisZ = { froid: 0, desert: 0, montagne: 0, campagne: 0 }, NC = Math.round(Math.sqrt(cells.length)), grisData = new Uint8Array(NC * NC);
const grisMap = Object.assign(new THREE.DataTexture(grisData, NC, NC, THREE.RedFormat, THREE.UnsignedByteType), { magFilter: THREE.LinearFilter, minFilter: THREE.LinearFilter, unpackAlignment: 1, needsUpdate: true });
const grisU = { grisK, grisEye: { value: 0 }, grisMap: { value: grisMap }, grisBox: { value: new THREE.Vector4(-HALF, -HALF, 1 / (2 * HALF), 1 / (2 * HALF)) } };
const grisZones = (dt) => {
  const on = !accueil && !document.body.classList.contains("banc-visuel"); // the room's flight and the Visuel bench in colour
  let moved = false;
  for (const z in grisZ) {
    const h = body?.card.home, ours = !!h && (owners[z] ? owners[z].home === h : HOMES[h][0] === z);
    const want = on && h && RINGS.some((m) => m.zone === z) && !ours ? NEUTRE : 0, v = grisZ[z] + Math.sign(want - grisZ[z]) * Math.min(Math.abs(want - grisZ[z]), dt / 1.2); // 1.2 s to turn
    if (v !== grisZ[z]) { grisZ[z] = v; moved = true; }
  }
  if (moved) { for (let k = 0; k < grisData.length; k++) grisData[k] = 255 * (grisZ[cells[k].zone] ?? 0); grisMap.needsUpdate = true; }
  const eye = grisZ[cellAt(me.x, me.z)?.zone] ?? 0;
  grisU.grisEye.value += (eye - grisU.grisEye.value) * Math.min(1, dt * 2);
};
const cloudU = { cloudMap: { value: cloudMap.texture }, cloudSun: { value: SUN.clone().normalize() }, cloudWind: { value: 0 }, cloudK: { value: 0 } }, patched = new Set();
const LIT = THREE.ShaderChunk.lights_fragment_begin.replace("getDirectionalLightInfo( directionalLight, directLight );", "$&\n\t\tdirectLight.color *= cloudLit();");
console.assert(LIT !== THREE.ShaderChunk.lights_fragment_begin, "the clouds' shadows found no sun to dim");
const campfire = null; // no campfire any more (user 02/12: « le feu dans la campagne », enlevé); no water mirror either (user 02/12: it drew the whole décor again, 6–7 ms): the water shows the sky
scene.traverse((o) => [o.material].flat().forEach((m) => {
  if (!m?.isMeshStandardMaterial || patched.has(m)) return;
  patched.add(m);
  const before = m.onBeforeCompile, key = m.customProgramCacheKey();
  m.onBeforeCompile = (s, r) => {
    before.call(m, s, r);
    Object.assign(s.uniforms, cloudU, { fireAt: vx.U.fireAt, fireGain: vx.U.fireGain });
    s.vertexShader = "varying vec3 vCloudW;\n" + s.vertexShader.replace("#include <project_vertex>", `#include <project_vertex>
  vec4 cloudW = vec4(transformed, 1.0);
  #ifdef USE_INSTANCING
  cloudW = instanceMatrix * cloudW;
  #endif
  vCloudW = (modelMatrix * cloudW).xyz;`);
    s.fragmentShader = `uniform sampler2D cloudMap; uniform vec3 cloudSun, fireAt; uniform float cloudWind, cloudK, fireGain; varying vec3 vCloudW;
float cloudLit() { vec2 q = vCloudW.xz + cloudSun.xz * (47.0 - vCloudW.y) / cloudSun.y; return 1.0 - cloudK * texture2D(cloudMap, vec2(q.x - cloudWind + 320.0, 320.0 - q.y) / 640.0).r; }
` + s.fragmentShader.replace("#include <lights_fragment_begin>", LIT).replace("#include <fog_fragment>", `${vx.FIRELIT}\n#include <fog_fragment>`);
  };
  m.customProgramCacheKey = () => key + "+clouds";
  m.needsUpdate = true;
}));
const now = Object.fromEntries(Object.entries(WEATHER.centre).map(([k, v]) => [k, typeof v === "string" ? new THREE.Color(v) : v]));
let snap = true; // a jump of the eye (view()) takes the new weather at once
const weather = (dt) => {
  const w = WEATHER[cellAt(me.x, me.z)?.zone] ?? weather.last ?? WEATHER[DESERT ? "desert" : FROID ? "froid" : MONTAGNE ? "montagne" : CAMPAGNE ? "campagne" : "centre"], k = snap ? 1 : 1 - Math.exp(-dt * 1.5);
  weather.last = w;
  snap = false;
  for (const [key, v] of Object.entries(w)) if (typeof v === "string") now[key].lerp(new THREE.Color(v), k); else now[key] += (v - now[key]) * k;
  sky.material.uniforms.zenith.value.copy(now.zenith);
  sky.material.uniforms.horizon.value.copy(now.horizon);
  sky.material.uniforms.vx.value = now.vx;
  vx.U.vxTop.value.copy(now.zenith); vx.U.vxHor.value.copy(now.horizon); vx.U.vxSun.value.copy(now.sun);
  sky.position.copy(camera.position);
  scene.fog.color.copy(now.horizon);
  scene.fog.far = now.reach * LEGER.loin;
  sun.color.copy(now.sun);
  sun.intensity = now.power;
  hemi.color.copy(now.sky);
  hemi.groundColor.copy(now.ground);
  hemi.intensity = now.fill;
  cloudPaint.opacity = now.clouds * 0.92;
  cloudPaint.color.copy(now.cloud);
  cloudPaint.emissive.copy(now.glow);
  bandPaint.opacity = now.streaks * 0.45;
  streaks.visible = now.streaks > 0.02;
  clouds.visible = now.clouds > 0.02;
  weather.wind = ((weather.wind ?? 0) + dt * 2.5) % 640; // 2.5 m/s eastward
  [...clouds.children, ...streaks.children].forEach((m) => (m.position.x = m.dx + weather.wind));
  cloudU.cloudWind.value = weather.wind;
  cloudU.cloudK.value = now.shade;
  flakes.visible = now.snow > 0.02;
  flakes.material.uniforms.amount.value = now.snow;
  flakes.material.uniforms.eye.value.copy(camera.position);
  flakes.material.uniforms.feet.value = me.y;
  flakes.material.uniforms.time.value += dt;
};

// ---- the walk, kept inside the corner; view(x, z, yaw°, pitch°, height) for the screenshots, yaw 0 looks north
const GRID = new Map(), slot = (x, z) => Math.floor(x / 4) * 65536 + Math.floor(z / 4); // the solids binned by 4 m squares: the walker and every beast ask several times a frame
for (const b of parts.solids) for (let x = Math.floor(b.x0 / 4) * 4; x < b.x1; x += 4) for (let z = Math.floor(b.z0 / 4) * 4; z < b.z1; z += 4) (GRID.get(slot(x, z)) ?? GRID.set(slot(x, z), []).get(slot(x, z))).push(b);
const under = (x, z) => (GRID.get(slot(x, z)) ?? []).filter((b) => x > b.x0 && x < b.x1 && z > b.z0 && z < b.z1);
const LIP = 1, FOOT = 0.8, around = (x, z, r) => [[r, 0], [-r, 0], [0, r], [0, -r]].map(([a, b]) => floor(x + a, z + b)); // the body's reach at a cliff: off a ledge one drops a metre past its edge, clear of its bulge, its snow and the stones at its foot; from below one stops short of them
const RIM = 0.5, rims = (x, z) => [[RIM, 0], [-RIM, 0], [0, RIM], [0, -RIM]].flatMap(([a, b]) => under(x + a, z + b).map((s) => s.y)); // and at a roof's edge: over the crack between two houses, still on the roof
const groundAt = (x, z, from = Infinity) => { const y = under(x, z).reduce((y, b) => (b.y > y && b.y - from <= STEP ? b.y : y), floor(x, z)); return Math.max(y, ...[...around(x, z, LIP), ...rims(x, z)].filter((h) => from - y > STEP && Math.abs(h - from) <= STEP)); }; // the highest thing within a step of the feet: steps, terraces, parapets, bridges; dropping, still the ledge while it is within reach
const me = { x: -1, z: 19, y: 0, yaw: Math.PI, pitch: 0, eye: EYE, fly: false, vx: 0, vz: 0, vy: 0 };
const view = (x, z, yawDeg = 0, pitchDeg = 0, height) => (snap = true) && Object.assign(me, { x, z, y: groundAt(x, z), yaw: (yawDeg * Math.PI) / 180, pitch: (pitchDeg * Math.PI) / 180, fly: height !== undefined, eye: height ?? groundAt(x, z) + EYE, vx: 0, vz: 0 }); // a height given: a fixed camera
const start = asked.get("at") ?? document.body.dataset.at;
if (start) view(...start.split(",").map(Number));
// the walker's body: none (the eye at 1.6 m, as before) or one of the species, 1 to 8, its eye at its own height; V: seen from behind it
// in the first person its weapon shows at the bottom right of the view; its life and limbs at the bottom left (the HUD, by the frame)
let body = null, behind = false; // two views only, the eye or over the shoulder (user 03/12: « pas moyen de dézoomer plus »)
const HOMES = { Froid: ["froid", ["ground", "snowhigh"]], Désert: ["desert", ["ground", "earth"]], Montagne: ["montagne", ["ground", "rockm"]], Campagne: ["campagne", ["ground", "path"]] }; // each home's zone, and the grounds its folk walk
const mates = (a, b) => !DEBUG && !!a?.card && !!b?.card && a !== b && a.card.home === b.card.home; // same home, same team (user 2026-11-30): no harm, no push, no target between them
const held = new THREE.Group(), PAW = [-2.2, 0.15, 0.3, -0.26, -0.8, 0.42, 0.2, 0.12]; // how the paw reaches (raised, turned in), where the hand lands in the eye's frame, the arm's length to it, the weapon's thickness at most, its thinnest side at most (a block, a ball: 03/12)
window.PAW = PAW;
// the smooth fist in the eye (heros.js): the forearm up from the bottom of the view, twisted half round, so the weapon through the fist points ahead (user 01/12: « on serre la lance »); the other paw the same, level with it (else it reached up like a salute)
const GRIP = { Morse: [-2.95, Math.PI], Lapin: [-2.95, Math.PI], Fennec: [-2.95, Math.PI] }; window.GRIP = GRIP;
const fp = { slots: [], sway: [0, 0], look: [null, null], deed: 9, was: 0, flinch: 0, left: [0.1, 0.13, 0] }; window.fp = fp; // the paws in the eye: each a live copy of a body arm; how they lag the look; seconds since the last action, a flinch on a blow
scene.add(camera.add(held));
// the paws in the eye: a copy of each arm made again whenever the arm changes (a mark, its own material at the first wound, lost or hanging), its scale followed every frame (melting, crushed);
// holes and colours (ice, burns) come through the shared materials. The right paw holds the weapon, the left one once the right is gone; the frog's gourd goes in its paw
const gone = (p) => !!p.userData.gone || !body.arms.includes(p) && !p.userData.limp;
const copy = (sl) => {
  const { part, i } = sl, rz = PAW[1], paw = part.clone(), frog = body.weapon.parent === body.torso;
  paw.position.set(0, 0, 0);
  paw.traverse((m) => { m.castShadow = m.receiveShadow = false; if (m.geometry === RING) m.visible = false; }); // up close the hole itself shows, no rim
  let grip = body.weapon.parent === part ? paw.children[part.children.indexOf(body.weapon)] : null;
  const holds = !gone(part) && (i === 0 || gone(fp.slots[0].part) || !!fp.slots[0].part.userData.limp);
  if (!grip && holds) { // the frog's gourd, or the weapon passed to the left paw
    grip = body.weapon.clone();
    const { x, y, z } = body.weapon.position, r = body.weapon.rotation;
    grip.position.set(frog ? 0 : -x, frog ? fp.hand : y, frog ? 0.06 : z); // mirrored from the right hand
    grip.rotation.set(frog ? 0 : r.x, frog ? 0 : -r.y, frog ? 0 : -r.z);
    paw.add(grip);
  } else if (grip && !holds) grip.visible = false;
  if (grip) { grip.scale.multiplyScalar(fp.wk); if (body.held) grip.rotation.x += body.held; } // a block shrunk in the paw, the walrus's harpoon turned ahead
  sl.g.clear();
  sl.g.add(paw);
  sl.g.rotation.set(0, Math.PI, 0);
  sl.g.scale.setScalar(fp.k);
  Object.assign(sl, { paw, grip, holds, rz: i ? -rz : rz });
};
const back = new THREE.Vector3();
const paws = (dt, gait) => {
  const t = clock, step = Math.sin(body.u * 9) * gait, w = 1 - Math.exp(-12 * dt), { thrust = 0, rise = 0, out = false } = fp;
  fp.deed += dt;
  if (body.life < fp.was) fp.flinch = 1;
  fp.was = body.life;
  fp.flinch = Math.max(0, fp.flinch - dt * 4);
  const dy = me.yaw - (fp.look[0] ?? me.yaw), dp = me.pitch - (fp.look[1] ?? me.pitch); // they lag the look a little
  fp.look = [me.yaw, me.pitch];
  fp.sway[0] += (Math.max(-0.06, Math.min(0.06, (dy / Math.max(dt, 1e-3)) * 0.01)) - fp.sway[0]) * w;
  fp.sway[1] += (Math.max(-0.05, Math.min(0.05, (-dp / Math.max(dt, 1e-3)) * 0.01)) - fp.sway[1]) * w;
  for (const sl of fp.slots) {
    const { part, i } = sl, lost = gone(part), limp = !!part.userData.limp, sig = `${part.children.length}|${part.children.map((c) => c.material?.id).join()}|${lost}|${limp}|${gone(fp.slots[0].part) || fp.slots[0].part.userData.limp}`;
    if (sig !== sl.sig) { sl.sig = sig; copy(sl); }
    sl.lost = lost; // lost: its stump in the eye (corps.js moignon)
    if (lost) sl.paw.scale.setScalar(1); else sl.paw.scale.copy(part.scale); // melting, crushed: the paw shrinks too
    pose(sl, { sx: fp.sway[0], sy: fp.sway[1], bob: Math.abs(Math.cos(body.u * 9 + i * Math.PI)) * 0.02 * gait, breath: Math.sin(t * 2 + i) * 0.006, step, flinch: fp.flinch, thrust, rise, deed: fp.deed < 0.45 ? Math.sin((Math.PI * fp.deed) / 0.45) : 0, limp, t });
    if (sl.grip && sl.holds) sl.grip.visible = !out; // empty-handed while it flies
  }
};
// ---- the paws in the eye baked (06/12): raymarched every frame they cost the laptop 8–11 ms. Each paw is drawn once a pose into its own picture (the throw in NT steps,
// with the weapon or after it left, the left paw's deed in ND), then shown flat, moved on the screen by what only shifts it (sway, bob, breath, the rise after a throw).
// A wound, a stump, another size of screen: baked again, a few pictures a frame, the raymarched paws in the meantime. Lit as facing north: the light on them no longer turns with the look.
// shortcut: a lost, hanging, melted or crushed arm and the scope's zoom stay raymarched; a wound is baked as it is when it lands. ?cuit=0: always raymarched
const NT = 10, ND = 6, CUIT = asked.get("cuit") !== "0";
const cuit = { on: false, sig: "", pics: new Map(), todo: [], scene: new THREE.Scene(), cam: new THREE.OrthographicCamera(0, 1, 1, 0, -1, 1), quads: [] };
window.cuit = cuit; // for the checks
const quadGeo = new THREE.PlaneGeometry(1, 1).translate(0.5, 0.5, 0);
const quadMat = () => new THREE.ShaderMaterial({ uniforms: { map: { value: null } }, transparent: true, premultipliedAlpha: true, depthTest: false, depthWrite: false,
  vertexShader: "varying vec2 vUv; void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
  fragmentShader: "uniform sampler2D map; varying vec2 vUv; void main() { gl_FragColor = texture2D(map, vUv); }" }); // as the heroes' shader wrote it, already toned for the screen
for (let i = 0; i < 2; i++) { const q = new THREE.Mesh(quadGeo, quadMat()); q.frustumCulled = false; cuit.quads.push(q); cuit.scene.add(q); }
const cuitSun = new THREE.Vector3(), cuitQ = new THREE.Quaternion();
const cuitPc = (sl, kind) => (sl.holds && kind === "t" ? 2 : 3); // the arm with the weapon in its fist, or an empty paw
const cuitKey = (sl, kind, l) => `${sl.i}${kind}${l}`;
const bakePaw = ({ sl, kind, l }) => {
  const p0 = sl.g.position.clone(), r0 = sl.paw.rotation.clone(), pc = cuitPc(sl, kind), W = renderer.domElement.width, H = renderer.domElement.height;
  pose(sl, { thrust: kind === "d" ? 0 : l / (NT - 1), deed: kind === "d" ? l / ND : 0 });
  sl.g.updateMatrixWorld(true);
  const f = { b: body, k: fp.k, wk: fp.wk, paws: [{ o: sl.paw, pc, mirror: (sl.i === 0) !== (pc === 2), stump: false }] };
  camera.getWorldQuaternion(cuitQ); cuitSun.copy(SUNDIR).applyQuaternion(cuitQ); // the sun as seen facing north, whichever way the eye looks
  const bx = heroes.draw([], camera, scene, cuitSun, clock, f, [], { box: true });
  let pic = null;
  if (bx) {
    const [x, y, w, h] = bx, rt = new THREE.WebGLRenderTarget(w, h, { depthBuffer: true }), cc = renderer.getClearColor(new THREE.Color()), ca = renderer.getClearAlpha();
    renderer.setRenderTarget(rt); renderer.setClearColor(0x000000, 0); renderer.clear(true, true, false);
    heroes.draw([], camera, scene, cuitSun, clock, f, [], { rt, R: [W, H], at: [x, y] });
    renderer.setRenderTarget(null); renderer.setClearColor(cc, ca);
    pic = { rt, x, y, w, h, p: sl.g.position.clone() };
  }
  cuit.pics.set(cuitKey(sl, kind, l), pic);
  sl.g.position.copy(p0); sl.paw.rotation.copy(r0); sl.g.updateMatrixWorld(true);
};
// the baked paws this frame, or false: raymarch them (not baked yet, or a case left raymarched)
const cuire = () => {
  if (!CUIT || camera.fov !== FOV) return false;
  const slots = fp.slots.filter((sl) => sl.g.visible && sl.paw);
  if (slots.some((sl) => sl.lost || sl.part.userData.limp || sl.part.scale.x !== 1 || sl.part.scale.y !== 1)) return false;
  const W = renderer.domElement.width, H = renderer.domElement.height, sig = `${body.card.name}|${W}x${H}|${slots.map((sl) => `${sl.i}${sl.holds}${sl.sig}`).join("/")}|${body.hits?.filter((h) => h.pc === 2 || h.pc === 3).length ?? 0}`;
  if (sig !== cuit.sig) {
    cuit.sig = sig; for (const p of cuit.pics.values()) p?.rt.dispose(); cuit.pics.clear(); cuit.todo = [];
    for (const sl of slots) for (let l = 0; l < NT; l++) { cuit.todo.push({ sl, kind: "t", l }); if (sl.holds) cuit.todo.push({ sl, kind: "o", l }); else if (sl.i === 1 && l >= 1 && l <= ND) cuit.todo.push({ sl, kind: "d", l }); }
  }
  for (let n = 0; n < 3 && cuit.todo.length; n++) bakePaw(cuit.todo.shift());
  if (cuit.todo.length) return false;
  cuit.cam.right = W; cuit.cam.top = H; cuit.cam.updateProjectionMatrix();
  const ty = Math.tan((FOV * Math.PI) / 360), tx = ty * camera.aspect, d = Math.sin((Math.PI * Math.min(fp.deed, 0.45)) / 0.45);
  cuit.quads.forEach((q) => (q.visible = false));
  slots.forEach((sl, j) => {
    const kind = sl.holds ? (fp.out ? "o" : "t") : sl.i === 1 && fp.deed < 0.45 && Math.round(d * ND) >= 1 ? "d" : "t";
    const pic = cuit.pics.get(cuitKey(sl, kind, kind === "d" ? Math.round(d * ND) : Math.round((fp.thrust ?? 0) * (NT - 1))));
    if (!pic) return;
    const c = sl.g.position, b = pic.p, q = cuit.quads[j]; // what only moves the paw, as a shift of its picture
    q.position.set(pic.x + (c.x / -c.z - b.x / -b.z) / tx * W / 2, pic.y + (c.y / -c.z - b.y / -b.z) / ty * H / 2, 0); q.scale.set(pic.w, pic.h, 1);
    q.material.uniforms.map.value = pic.rt.texture; q.visible = true;
  });
  return (cuit.on = true);
};
// one paw's pose: what shapes it (the throw, the left paw's deed: baked, cuit below) and what only moves it on the screen (sway, bob, breath, step, flinch, the rise after a throw)
const pose = (sl, { sx = 0, sy = 0, bob = 0, breath = 0, step = 0, flinch = 0, thrust = 0, rise = 0, deed = 0, limp = false, t = 0 }) => {
  const { part, i } = sl, side = i ? -1 : 1, gp = heroes.ready ? fp.grip : null, [hx, hy, hz] = gp ? fp.homeH : fp.home, throws = sl.holds, th = throws ? thrust : -0.4 * thrust, dd = i === 1 ? deed : 0;
  const [lx, ly, lz] = i ? (gp ? [0.03, 0, 0] : fp.left) : [0, 0, 0], x = side * hx + sx + lx;
  const y = hy + ly + bob + breath + sy + 0.08 * th - (throws ? 0.3 * rise : 0) - 0.06 * flinch - (limp ? 0.07 : 0) + 0.07 * dd;
  const z = hz + lz - 0.25 * th - 0.22 * dd + 0.05 * flinch;
  sl.paw.rotation.set((gp ? gp[0] : PAW[0]) + 0.14 * step * side - 0.5 * th + 0.25 * flinch + (limp ? 0.7 + Math.sin(t * 3) * 0.08 : 0) - 0.4 * dd, gp ? gp[1] : 0, (gp ? -sl.rz : sl.rz) + side * 0.25 * dd + (limp ? side * 0.3 : 0)); // a hanging arm sags and dangles
  back.set(0, 0.6 * fp.hand * (1 - part.scale.y), 0).applyEuler(sl.paw.rotation).multiplyScalar(fp.k); // shrunk, the hand comes most of the way back into the view
  sl.g.position.set(x - back.x, y + back.y, z - back.z); // the slot turned half round: x and z flip
};
const embody = (k) => {
  if (body) { scene.remove(body.g); sore.delete(body); }
  body = k ? Object.assign(build(SPECIES[k - 1]), { u: 0 }) : null;
  held.clear();
  fp.slots = [];
  if (body) {
    scene.add(body.g);
    body.life = body.build.life;
    body.limbs = [body.head, body.torso, body.arms[0], body.arms[1], body.legs[0], body.legs[1]]; // the parts as built: body.arms swaps a lost one for a stub
  }
  if (body) { // first person: both paws, fitted so the hand lands at the same spot for every species (the right one's reach measured once)
    const [rx, rz, gx, gy, gz, reach, most, bulk] = PAW, t = new THREE.Group(), arm = body.arms[0].clone(), w = body.weapon.clone();
    arm.position.set(0, 0, 0);
    arm.rotation.set(0, 0, 0);
    if (body.weapon.parent === body.arms[0]) arm.children[body.arms[0].children.indexOf(body.weapon)].removeFromParent();
    const hand = new THREE.Box3().setFromObject(arm).min.y; // shortcut: the arm's lowest point taken as the hand
    arm.position.set(0, 0, 0);
    arm.rotation.set(rx, 0, rz);
    t.add(arm).rotation.set(0, Math.PI, 0); // the character faces +z, the eye -z
    t.updateMatrixWorld(true);
    const g = arm.localToWorld(new THREE.Vector3(0, hand, 0)), k = reach / g.length(), gp = GRIP[body.card.name];
    if (gp) arm.rotation.set(gp[0], gp[1], -rz), t.updateMatrixWorld(true); // turned half round, the lean flips back: elbows out, hands in (user 01/12: « les coudes sont inversés »)
    const g2 = gp ? arm.localToWorld(new THREE.Vector3(0, hand, 0)) : g;
    w.position.set(0, 0, 0);
    w.rotation.set(0, 0, 0);
    const [short, mid, long] = new THREE.Box3().setFromObject(w).getSize(new THREE.Vector3()).toArray().sort((p, q) => p - q);
    Object.assign(fp, { k, hand, wk: Math.min(1, most / k / mid, (2.2 * most) / k / long, bulk / k / short), home: [gx - g.x * k, gy - g.y * k, gz - g.z * k], homeH: [gx - g2.x * k, gy - g2.y * k, gz - g2.z * k], grip: gp, slots: body.arms.map((part, i) => ({ part, i, sig: "", g: held.add(new THREE.Group()).children.at(-1) })) });
    body.model = model(body.shot, body.g.scale.x * (body.shot.size ?? 1));
  }
  for (const b of folk) { const mine = body?.card === b.card; if (mine && b.g.parent) b.g.removeFromParent(); else if (!mine && !b.g.parent) scene.add(b.g); } // one of each species in the world: the walker's own leaves it
  ready = away = acted = arme2T = 0;
  rush = null;
  EYE = body?.eye ?? 1.6;
  behind &&= !!body;
};
addEventListener("keydown", (e) => { if (DEBUG && /^Digit[0-8]$/.test(e.code)) embody(Number(e.code[5])); if (e.code === "KeyV" && body) behind = !behind; });
const grisPose = (k) => (gris.base = k);
const keys = new Set();
addEventListener("keydown", (e) => keys.add(e.code));
addEventListener("keyup", (e) => keys.delete(e.code));
renderer.domElement.addEventListener("click", () => renderer.domElement.requestPointerLock());
addEventListener("mousemove", (e) => {
  if (document.pointerLockElement !== renderer.domElement) return;
  const k = 0.0025 * camera.fov / FOV; // slower through the walrus' scope
  me.yaw -= e.movementX * k * (body?.sort?.k === "hypnose" ? -1 : 1); // hypnotised: left is right
  me.pitch = Math.max(-1.4, Math.min(1.4, me.pitch - e.movementY * k));
});
// the duels' 4 small arenas (6 Équilibre), north of the studio, each its own wavering rim
const ARENES = [[-17, -14, 0.4], [16, -15, 2.1], [-15, 15, 4.3], [17, 16, 5.6]].map(([dx, dz, ph]) => ({ x: STUDIO.x + dx, z: STUDIO.z + 60 + dz, ph }));
const bord = (a, t) => 10.5 + Math.sin(t * 3 + a.ph) * 0.6 + Math.sin(t * 7 + a.ph * 2) * 0.3;
const enArene = (x, z) => ARENES.some((a) => Math.hypot(x - a.x, z - a.z) < bord(a, Math.atan2(x - a.x, z - a.z)) - 0.5);
const can = (x, z, from, w = me) => (DEBUG && (Math.hypot(x - STUDIO.x, z - STUDIO.z) < 14 || enArene(x, z))) || x > X0 && x < X1 && z > Z0 && z < Z1 && (walkable(cellAt(x, z)) || cellAt(x, z).type === "house" || cellAt(x, z).type === "mesa" || F?.floe?.(x, z) || (cellAt(x, z).zone === "montagne" && cellAt(x, z).type === "void" && M.shore(x, z) > 0.15) || under(x, z).some((b) => b.y > floor(x, z) && b.y - from <= STEP))
  && groundAt(x, z, from) - from <= STEP && !around(x, z, FOOT).some((h) => h - from > STEP) // no climbing a cliff, nor walking into its foot (a mesa's top is reached by its pad only)
  && !under(x, z).some((b) => b.y - from > STEP && (b.y0 ?? 0) < from + ((w === me ? body?.height : w.height) ?? 1.8)) // nothing too high in the way, unless it passes over the head: the small ones slip under what stops the tall
  && !ropes.some((r) => r.cut && r.cells.includes(cellAt(x, z))) // a cut bridge is gone
  && !RISK.lava.has(cellAt(x, z)) // the lava's flood
  && (cellAt(x, z)?.zone === cellAt(w.x, w.z)?.zone || [cellAt(x, z), cellAt(w.x, w.z)].some((c) => c?.type === "stairs") || (cellAt(x, z)?.type === "passage" && built[cellAt(x, z).zone])
    || (w === me && cellAt(x, z)?.zone === "centre" && open(cellAt(w.x, w.z)?.zone))); // the walker drops off an open territory's cliff into the centre (user 2026-11-30); up again only by the grille's stairs, the cliff being too high; shortcut: the bots keep to the stairs // one way from a territory to the next, its road's stairs or the defile to a neighbour that stands: no stepping over from a roof nor dropping off the cliff
Object.assign(window, { view, me, groundAt, can, parts, renderer, pads, embody, under, veil, souls, scene, camera, THREE }); // for the screenshots and the checks
Object.defineProperty(window, "walker", { get: () => body }); // the body walked, for the checks
// a pad throws the walker onto its landing, whichever way they come at it; once left, it throws again
let flight = null, onPad = null;
const fly = (dt) => {
  if (!flight) {
    const p = !me.fly && pads.find((p) => Math.hypot(me.x - p.x, me.z - p.z) < 1.1 && Math.abs(me.y - p.y) < 0.3);
    if (p && p !== onPad) { const to = { x: p.tx, z: p.tz, y: groundAt(p.tx, p.tz) }; flight = { x: me.x, z: me.z, y: me.y, to, t: 0, h: Math.max(0, to.y - me.y) + 3 }; sons.joue("tremplin"); }
    onPad = p || null;
    return false;
  }
  me.vy = 0; // a pad or a blow takes over a jump
  const t = Math.min(1, (flight.t += dt / (flight.dur ?? 1.1))), { to } = flight;
  me.x = flight.x + (to.x - flight.x) * t;
  me.z = flight.z + (to.z - flight.z) * t;
  me.y = flight.y + (to.y - flight.y) * t + flight.h * 4 * t * (1 - t);
  if (t === 1 && flight.fatal) { const how = flight.fatal; flight = null; if (body && !body.dead) { body.life = 0; die(body, how, { vx: 0, vz: 0 }); } return true; }
  if (t === 1) { me.y = groundAt(me.x, me.z, to.y); flight = null; sons.joue("atterrit"); }
  return true;
};
const N_FX = scene.children.length;
// ---- the territories' dangers, each with its warning: a hurt flashes red at the screen's edge and throws the body back a few metres
const flash = Object.assign(document.createElement("div"), { style: "position:fixed;inset:0;pointer-events:none;opacity:0;background:radial-gradient(ellipse at center,transparent 45%,rgba(210,30,30,0.75))" });
document.body.append(flash);
let red = 0;
const hurt = (sx, sz, zone) => {
  if (body && HOMES[body.card.home][0] === zone) return; // a territory's own are immune to its dangers
  red = 1;
  if (body?.life > 0 && !body.dead) { body.life = Math.max(0, body.life - 25); if (!body.life) { body.byT = -99; die(body, "icicle", { vx: 0, vz: 0 }); } } // down for real: in the kills' list, nobody's point
  const d = Math.hypot(me.x - sx, me.z - sz), ux = d > 0.1 ? (me.x - sx) / d : Math.sin(me.yaw), uz = d > 0.1 ? (me.z - sz) / d : Math.cos(me.yaw);
  for (let k = 4; k > 0.5; k -= 0.5) { const x = me.x + ux * k, z = me.z + uz * k; if (can(x, z, me.y)) { flight = { x: me.x, z: me.z, y: me.y, to: { x, z, y: groundAt(x, z, me.y) }, t: 0, h: 1, dur: 0.45 }; break; } }
};
// the ground that kills whoever goes in, thrown or walking: lava, the void (not the mountain's walkable rim), the falls, the cold's holes in the ice
const deep = (x, z) => { const c = cellAt(x, z); return !!c && (RISK.lava.has(c) || (["lava", "void", "falls"].includes(c.type) && !(c.zone === "montagne" && c.type === "void" && M.shore(x, z) > 0.15)) || !!F?.open?.(x, z)); };
const fate = (x, z) => (cellAt(x, z).type === "lava" || RISK.lava.has(cellAt(x, z)) ? "lava" : F?.open?.(x, z) ? "water" : "fall");
let fell = null; // where the walker stood before being thrown into it, to come back there
window.deep = deep;
const tumble = (x, z, ux, uz, h, dur) => { fell = { x: me.x, z: me.z, y: me.y }; flight = { x: me.x, z: me.z, y: me.y, to: { x: x + ux, z: z + uz, y: floor(x, z) - 1 }, t: 0, h, dur, fatal: fate(x, z) }; }; // into it: dead on arrival
const knock = (vx, vz) => { const l = Math.hypot(vx, vz) || 1; for (let k = 0.5; k <= l * 0.3; k += 0.5) { const x = me.x + (vx / l) * k, z = me.z + (vz / l) * k; if (deep(x, z)) return tumble(x, z, vx / l, vz / l, 0.6, 0.45); if (!can(x, z, me.y)) break; } // thrown over the edge before any wall: in it
  for (let k = l * 0.3; k > 0.5; k -= 0.5) { const x = me.x + (vx / l) * k, z = me.z + (vz / l) * k; if (can(x, z, me.y)) { flight = { x: me.x, z: me.z, y: me.y, to: { x, z, y: groundAt(x, z, me.y) }, t: 0, h: 0.6, dur: 0.4 }; break; } } }; // a blunt blow: thrown back, 1.8 m at 6 m/s
// the walker's own wounds at the screen's edge: rime while a limb is frozen, a pulsing glow of the fire or the acid while one burns
const edge = (color) => Object.assign(document.createElement("div"), { style: `position:fixed;inset:0;pointer-events:none;opacity:0;background:radial-gradient(ellipse at center,transparent 40%,${color})` });
const frost = edge("rgba(225,246,255,0.95)"), scald = edge("rgba(0,0,0,0)");
document.body.append(frost, scald);
kit.ticks.push((dt) => (flash.style.opacity = red = Math.max(0, red - dt * 1.5)));
// the mountain's gusts: every 9 s, a second of white wind streaks rising, then a blast eastward, off the world's edge, that pushes the walker 4.5 m/s
const GUST = 9, gust = { t: 0, on: 0 };
const streak = { base: [], off: [], u: [] }; // each a ribbon, crossed flat and upright, its origin wrapped round the eye and its corners added after
for (let k = 0; k < 260; k++) {
  const b = [hash(k, 120) * 60, hash(k, 121) * 14, hash(k, 122) * 60], l = 2 + hash(k, 123) * 3, w = 0.07;
  for (const [x, y, z, u] of [[0, -w, 0, 0], [l, -w, 0, 1], [l, w, 0, 1], [0, -w, 0, 0], [l, w, 0, 1], [0, w, 0, 0], [0, 0, -w, 0], [l, 0, -w, 1], [l, 0, w, 1], [0, 0, -w, 0], [l, 0, w, 1], [0, 0, w, 0]]) { streak.base.push(...b); streak.off.push(x, y, z); streak.u.push(u); }
}
const wind = new THREE.Mesh(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(streak.off, 3)).setAttribute("base", new THREE.Float32BufferAttribute(streak.base, 3)).setAttribute("u", new THREE.Float32BufferAttribute(streak.u, 1)), new THREE.ShaderMaterial({
  transparent: true, depthWrite: false, side: THREE.DoubleSide, uniforms: { time: { value: 0 }, eye: { value: new THREE.Vector3() }, amount: { value: 0 } },
  vertexShader: `uniform float time; uniform vec3 eye; attribute vec3 base; attribute float u; varying float vU;
void main() {
  vec3 b = base; b.x += time * 26.0; b.y += sin(time * 3.0 + base.z) * 0.4;
  b = mod(b - eye + vec3(30.0, 4.0, 30.0), vec3(60.0, 14.0, 60.0)) - vec3(30.0, 4.0, 30.0) + eye;
  vU = u;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(b + position, 1.0);
}`,
  fragmentShader: "uniform float amount; varying float vU; void main() { gl_FragColor = vec4(1.0, 1.0, 1.0, 0.75 * amount * vU * (1.0 - vU) * 4.0);\n#include <colorspace_fragment>\n}", // a dash bright in its middle, faded at its ends
}));
wind.frustumCulled = false;
if (M) scene.add(wind);
const windy = () => M && cellAt(me.x, me.z)?.zone === "montagne";
kit.ticks.push((dt) => {
  gust.t = (gust.t + dt) % GUST;
  const want = gust.t < 1 ? 0.3 * gust.t : gust.t < 2.8 ? 1 : 0; // the warning, then the blast
  gust.on += (want - gust.on) * Math.min(1, dt * 4);
  wind.material.uniforms.amount.value = windy() ? gust.on : 0;
  wind.material.uniforms.time.value += dt;
  wind.material.uniforms.eye.value.copy(camera.position);
  gust.push = windy() && gust.t >= 1 && gust.t < 2.8 ? 4.5 : 0;
  if (gust.push && !flight && !me.fly && can(me.x + gust.push * dt, me.z, me.y)) { me.x += gust.push * dt; me.y = groundAt(me.x, me.z, me.y); }
});
// the cold's icicles: big ones hang from the cliffs' lips over the ground below; one walked under shakes half a second, falls, and shatters, hurting who stays under it; it grows back in 12 s
const icicles = [];
if (F) {
  const ice = mergeGeometries([new THREE.ConeGeometry(0.45, 2.4, 6).rotateX(Math.PI).translate(0, -1.2, 0), new THREE.ConeGeometry(0.24, 1.3, 5).rotateX(Math.PI).translate(0.45, -0.65, 0.05), new THREE.ConeGeometry(0.2, 1, 5).rotateX(Math.PI).translate(-0.42, -0.5, -0.04)]), glass = kit.paint("#8FD6FF", { emissive: 0x3a7ab0 }); // bigger and bluer than the cliffs' own icicles: the ones that fall
  for (const c of cells) {
    if (c.zone !== "froid" || !walkable(c) || ["stairs", "passage", "bridge", "path"].includes(c.type) || c.x < X0 || c.x > X1 || c.z < Z0 || c.z > Z1 || hash(c.i, c.j + 130) > 0.35) continue;
    for (const [a, b] of DIRS) {
      const n = at(c.i + a, c.j + b), y1 = floor(c.x, c.z), y0 = n && floor(n.x, n.z);
      if (!n || n.zone !== "froid" || !walkable(n) || F.floe(n.x, n.z) || y1 - y0 < 2.5 || icicles.some((i) => Math.hypot(i.x - c.x, i.z - c.z) < 12)) continue;
      const m = new THREE.Mesh(ice, glass);
      m.position.set(c.x + a * 1.45, y1 + 0.05, c.z + b * 1.45);
      m.castShadow = true;
      scene.add(m);
      icicles.push({ m, x: c.x + a * 1.9, z: c.z + b * 1.9, y0, y1, state: "hang", t: 0, home: m.position.clone() });
      break;
    }
  }
  kit.ticks.push((dt) => {
    for (const i of icicles) {
      const below = Math.hypot(me.x - i.x, me.z - i.z) < 1.6 && Math.abs(me.y - i.y0) < 1;
      i.t += dt;
      if (i.state === "hang" && below) Object.assign(i, { state: "shake", t: 0 });
      else if (i.state === "shake") { i.m.position.x = i.home.x + Math.sin(i.t * 70) * 0.05; if (i.t > 0.5) Object.assign(i, { state: "fall", t: 0, v: 0 }); }
      else if (i.state === "fall") {
        i.m.position.y -= (i.v += 25 * dt) * dt;
        if (i.m.position.y - 2.4 <= i.y0) { if (Math.hypot(me.x - i.x, me.z - i.z) < 1.3 && Math.abs(me.y - i.y0) < 1) hurt(i.x, i.z, "froid"); Object.assign(i, { state: "gone", t: 0 }); i.m.visible = false; }
      } else if (i.state === "gone" && i.t > 12) { Object.assign(i, { state: "grow", t: 0 }); i.m.position.copy(i.home); i.m.visible = true; }
      if (i.state === "grow") { i.m.scale.setScalar(Math.min(1, i.t / 2)); if (i.t > 2) i.state = "hang"; }
    }
  });
}
// the countryside's waves: a burst falling on the coastal path pushes the walker inland, up to 7 m/s
const surf = { pushed: 0 };
if (C?.waves) kit.ticks.push((dt) => {
  const p = !flight && !me.fly && C.waves(me.x, me.z);
  if (p && can(me.x + p[0] * dt, me.z + p[1] * dt, me.y)) { me.x += p[0] * dt; me.z += p[1] * dt; me.y = groundAt(me.x, me.z, me.y); surf.pushed += Math.hypot(p[0], p[1]) * dt; }
});
window.hazards = { icicles, gust, surf, waves: C?.waves }; // waves: its spots and meshes, for the Rust exporter
// ---- the map's danger zones (user 02/12: « ok on les fait »): the host calls one every RISQUE.every s, never the same twice running, told RISQUE.warn s ahead to all (event Z).
// Each machine plays the same show from that word and a seed, and deals it to the bodies it owns (its walker; the host its bots), as the monster does; a territory's own know its
// dangers and are spared, as under the icicles. shortcut: the bots don't flee a warning, nor go round a flood, they learn by dying
const RISQUE = { first: 120, every: 150, warn: 10, rocks: 14, slide: 10, hold: 30, gone: 60, damage: 30 };
const ZR = EVENTS.map(([name, x, z, r]) => ({ name, x, z, r, zone: cellAt(x, z)?.zone }));
const zr = (name) => ZR.find((e) => e.name === name);
const spread = (e, src, ok, most) => { // the cells a flood reaches, breadth first from its source, as deep as most cells: cell → its step
  const d = new Map(), q = e ? cells.filter((c) => Math.hypot(c.x - e.x, c.z - e.z) < e.r && src(c)) : [];
  for (const c of q) d.set(c, 0);
  for (let k = 0; k < q.length; k++) for (const [a, b] of DIRS) { const c = q[k], m = at(c.i + a, c.j + b); if (m && !d.has(m) && d.get(c) < most && Math.hypot(m.x - e.x, m.z - e.z) < e.r && ok(m, c)) { d.set(m, d.get(c) + 1); q.push(m); } }
  for (const [c, k] of d) if (!k) d.delete(c);
  return d;
};
const tops = (c) => Math.max(floor(c.x, c.z), ...[[-0.9, -0.9], [0.9, -0.9], [0.9, 0.9], [-0.9, 0.9]].map(([a, b]) => floor(c.x + a, c.z + b))); // a sheet over the whole cell
const flood = (e, d, mat) => { // a sheet per cell, rising from under the ground step after step, holding, then sinking
  const list = [...d].map(([c, k]) => ({ c, k, y: tops(c), r: 1.45 + hash(c.i, c.j + 41) * 0.5, a: hash(c.j, c.i + 43) * 6.3, jx: (hash(c.i + 47, c.j) - 0.5) * 0.6, jz: (hash(c.i, c.j + 53) - 0.5) * 0.6 })), m = new THREE.InstancedMesh(new THREE.SphereGeometry(1, 14, 7), mat, Math.max(1, list.length)); // round pools, one a cell, overlapping: no square edge
  m.count = 0; m.frustumCulled = false; m.receiveShadow = true; scene.add(m);
  return { e, list, m, h: new Map() };
};
const LAVE = flood(D && zr("Crue de lave"), D ? spread(zr("Crue de lave"), (c) => c.type === "lava", (m, c) => ["ground", "earth", "path"].includes(m.type) && m.level <= c.level, 3) : new Map(), D?.glow ?? kit.paint("#ff7a2a"));
const RIVER = flood(C && zr("Crue du fleuve"), C ? spread(zr("Crue du fleuve"), (c) => c.type === "torrent", (m, c) => ["ground", "wood", "path"].includes(m.type) && m.level <= c.level, 3) : new Map(), C?.flood ?? kit.paint("#4f9fb0"));
const drain = new Map(); // the river's pull: steps to the falls or the void, through the torrent and the flooded banks
if (RIVER.e) {
  const q = cells.filter((c) => Math.hypot(c.x - RIVER.e.x, c.z - RIVER.e.z) < RIVER.e.r + 6 && (c.type === "falls" || c.type === "void"));
  for (const c of q) drain.set(c, 0);
  for (let k = 0; k < q.length; k++) for (const [a, b] of DIRS) { const c = q[k], m = at(c.i + a, c.j + b); if (m && !drain.has(m) && (m.type === "torrent" || m.type === "bridge" || RIVER.list.some((f) => f.c === m))) { drain.set(m, drain.get(c) + 1); q.push(m); } }
}
const pull = (x, z) => { // the way the flood drags whoever stands at x, z: to the neighbour nearer the falls
  const c = cellAt(x, z), n = drain.get(c);
  if (n === undefined) return null;
  const to = DIRS.map(([a, b]) => at(c.i + a, c.j + b)).filter((m) => drain.get(m) < n)[0];
  if (!to) return null;
  const l = Math.hypot(to.x - x, to.z - z) || 1;
  return [((to.x - x) / l) * 4, ((to.z - z) / l) * 4]; // 4 m/s, less than a walk: one fights it upstream
};
const BOULDER = [0, 1, 2].map((k) => kit.rough(new THREE.IcosahedronGeometry(0.9 + k * 0.25, 1), 0.22, 300 + k)), STONE = kit.paint("#9a8468"), SHADE = new THREE.MeshBasicMaterial({ color: 0x000000, transparent: true, opacity: 0.35, depthWrite: false });
const PIEDS = (() => { const e = M && zr("Éboulement"); return e ? cells.filter((c) => Math.hypot(c.x - e.x, c.z - e.z) < e.r && walkable(c) && c.type !== "stairs" && [[1, 0], [-1, 0], [0, 1], [0, -1], [2, 0], [-2, 0], [0, 2], [0, -2]].some(([a, b]) => { const m = at(c.i + a, c.j + b); return m && SOLID.has(m.type) && m.level > c.level; })) : []; })(); // at a cliff's foot
const SNOW = kit.paint("#f4f8ff"), PUFF = new THREE.IcosahedronGeometry(1, 2);
const risks = []; // those under way
const NATURE = { x: 0, z: 0, build: { power: 1 } }; // the world strikes: no card, nobody's point (slain), the red wedge points at it
const frappe = (p, x, z, dmg, v, stun, dx = p.x - x, dz = p.z - z) => { Object.assign(NATURE, { x, z }); blow(p.b, "blunt", dmg, dx, dz, NATURE); if (v) shove(p.b, v, stun, dx, dz, NATURE); };
let riskT = RISQUE.first, riskLast = -1;
const spared = (b, e) => !!b.card && HOMES[b.card.home]?.[0] === e.zone;
const mine = () => alive().filter((p) => !p.b.net); // the bodies this machine deals to
const HUMEUR = { "Éboulement": ["roule", "se roule par terre"], "Avalanche": ["gratte", "se gratte le bonnet"], "Crue de lave": ["rote", "rote"], "Crue du fleuve": ["eternue", "éternue"], "Pont qui s'effondre": ["tape", "tape du poing"] };
const lanceRisque = (i, s) => {
  const e = ZR[i];
  if (!e || !e.zone || ({ desert: D, froid: F, montagne: M, campagne: C, centre: T })[e.zone] === undefined) return;
  if (risks.some((r) => r.i === i)) return;
  const where = ZONE[e.zone] ? `${ZONE[e.zone][0].toUpperCase()}${ZONE[e.zone].slice(1)}` : "";
  const HINT = ["des rochers tombent au pied des falaises : regarde les ombres au sol", "la neige dévale du massif vers le sud", "la lave déborde sur les berges", "le fleuve déborde et entraîne vers la cascade", "le pont du canal tombe à l'eau"];
  const [acte, humeur] = HUMEUR[e.name] ?? [];
  carteMonde("⚠", humeur ? `Tohu-Bohu ${humeur} : ${e.name.toLowerCase()} !` : e.name, `${where} dans ${RISQUE.warn} s : ${HINT[i]}${e.zone === "centre" ? "" : " (ceux de chez eux ne craignent rien)"}`, "#ff9a5a");
  if (acte) dieu?.joue(acte); // his moods are the dangers (09/12)
  const r = { i, e, s, t: -RISQUE.warn, done: false, hit: new Set(), bits: [] };
  sons.joue("danger");
  if (e.name === "Éboulement") r.rocks = Array.from({ length: RISQUE.rocks * 3 }, (_, k) => { const c = PIEDS[Math.floor(hash(k, s) * PIEDS.length)]; return c && { at: k / 3 + hash(k, s + 1) * 0.3, x: c.x + (hash(k, s + 2) - 0.5) * 1.6, z: c.z + (hash(k, s + 3) - 0.5) * 1.6, y: tops(c), g: BOULDER[k % 3] }; }).filter(Boolean);
  risks.push(r);
};
const flooding = (f, set, t, rise) => { // the sheets' heights at t: up one step every rise s, held, then down together in 6 s
  const end = 3 * rise + RISQUE.hold, mat = new THREE.Matrix4(), q = new THREE.Quaternion(), s = new THREE.Vector3(), o = new THREE.Vector3();
  set.clear(); f.m.count = 0;
  for (const { c, k, y, r, a, jx, jz } of f.list) {
    const h = Math.min(1, Math.max(0, (t - (k - 1) * rise) / rise)) * Math.min(1, Math.max(0, (end + 6 - t) / 6));
    if (h <= 0) continue;
    if (h > 0.6) set.add(c);
    mat.compose(o.set(c.x + jx, y - 0.3 + h * 0.42, c.z + jz), q.setFromAxisAngle(UP, a), s.set(r, 0.35, r)); f.m.setMatrixAt(f.m.count++, mat);
  }
  f.m.instanceMatrix.needsUpdate = true;
  return t > end + 6;
};
kit.ticks.push((dt) => {
  if (!DEBUG && !accueil && compte <= 0 && !over && (!NET || NET.hote) && (riskT -= dt) <= 0) { // the host's call
    const can = ZR.map((e, i) => i).filter((i) => i !== riskLast && ZR[i].zone && !risks.some((r) => r.i === i)), i = can[Math.floor(Math.random() * can.length)], s = Math.floor(Math.random() * 1e6);
    riskT = RISQUE.every;
    if (i !== undefined) { riskLast = i; lanceRisque(i, s); envoie({ t: "Z", k: 0, i, s }); }
  }
  for (const r of [...risks]) {
    if (r.t < 0 && r.t + dt >= 0) sons.joue(["eboulement", "avalanche", "lave", "crue", "pont"][r.i] ?? "eboulement", { x: r.e.x, y: floor(r.e.x, r.e.z), z: r.e.z }, { ref: 25 });
    r.t += dt;
    const { e, t } = r;
    if (e.name === "Crue de lave") {
      r.done = flooding(LAVE, RISK.lava, t, 1.5);
      for (const p of mine()) if (!spared(p.b, e) && RISK.lava.has(cellAt(p.x, p.z)) && Math.abs(p.y - floor(p.x, p.z)) < 1.5) { if (p.b === body) body.life = 0; p.b.byT = -99; die(p.b, "lava", { vx: 0, vz: 0 }); } // caught standing in it
      if (RISK.lava.size && Math.random() < dt * 25) { const f = LAVE.list[Math.floor(Math.random() * LAVE.list.length)]; if (RISK.lava.has(f.c)) spark(f.c.x + (Math.random() - 0.5) * 1.6, f.y + 0.15, f.c.z + (Math.random() - 0.5) * 1.6, 0xff7a1a, 1, 1); }
    }
    if (e.name === "Crue du fleuve") {
      r.done = flooding(RIVER, RISK.water, t, 1.2);
      if (RISK.water.size) for (const p of mine()) {
        const c = cellAt(p.x, p.z);
        if (spared(p.b, e) || !(RISK.water.has(c) || (c?.type === "torrent" && drain.has(c))) || Math.abs(p.y - floor(p.x, p.z)) > 1.5) continue;
        const v = pull(p.x, p.z);
        if (!v) continue;
        p.b.by = NATURE; p.b.byT = clock; // into the falls: nobody's point
        if (p.b === body) { if (!flight && !me.fly) { const x = me.x + v[0] * dt, z = me.z + v[1] * dt; if (deep(x, z)) tumble(x, z, v[0] / 4, v[1] / 4, 0.4, 0.5); else if (can(x, z, me.y)) { me.x = x; me.z = z; me.y = groundAt(x, z, me.y); } } }
        else p.b.push = { x: v[0], z: v[1] }; // a bot dragged as a shove drags it, into the falls if it goes that far
      }
    }
    if (e.name === "Éboulement") for (const k of r.rocks) {
      const u = t - k.at;
      if (u > -1.5 && !k.shade) { k.shade = new THREE.Mesh(new THREE.CircleGeometry(1.1, 16).rotateX(-Math.PI / 2), SHADE); k.shade.position.set(k.x, k.y + 0.06, k.z); scene.add(k.shade); }
      if (k.shade && !k.m) k.shade.scale.setScalar(Math.min(1, Math.max(0.2, 1 + u / 1.5)));
      if (u > -0.9 && !k.m) { k.m = kit.soften(new THREE.Mesh(k.g, STONE)) /* smooth, as the world */; k.m.castShadow = true; scene.add(k.m); }
      if (k.m && !k.down) { k.m.position.set(k.x, k.y + 0.8 + 14 * Math.min(1, Math.max(0, -u / 0.9)) ** 2, k.z); k.m.rotation.x += dt * 4; }
      if (u >= 0 && !k.down) { // the blow
        k.down = true; k.shade.removeFromParent(); dust(k.x, k.z, 0x8a6a40, 14, 4);
        if (Math.hypot(me.x - k.x, me.z - k.z) < 12) shake = Math.max(shake, 0.3);
        for (const p of mine()) if (Math.hypot(p.x - k.x, p.z - k.z) < 1.9 && Math.abs(p.y - k.y) < 2.5 && !spared(p.b, e)) frappe(p, k.x, k.z, RISQUE.damage, 6, 0.6);
      }
      if (k.down && u > 15) k.m.position.y = k.y + 0.8 - (u - 15) * 1.2; // sinking back into the scree
    }
    if (e.name === "Éboulement") r.done = t > RISQUE.rocks + 18 && !!r.rocks.every((k) => k.m?.removeFromParent());
    if (e.name === "Avalanche") {
      const z0 = e.z - e.r, z1 = e.z + e.r, zf = z0 + Math.max(0, t / RISQUE.slide) * (z1 - z0);
      if (t >= 0 && !r.puffs) r.puffs = Array.from({ length: 22 }, (_, k) => { const m = kit.soften(new THREE.Mesh(PUFF, SNOW)); m.scale.setScalar(1.8 + hash(k, r.s) * 1.8); m.castShadow = true; scene.add(m); return { m, x: e.x - e.r + ((k + hash(k, r.s + 1)) / 22) * 2 * e.r, lag: hash(k, r.s + 2) * 2.5 }; });
      if (r.puffs) {
        for (const q of r.puffs) { const z = zf - q.lag; q.m.position.set(q.x, groundAt(q.x, z) + q.m.scale.x * 0.55 + Math.sin(t * 5 + q.lag * 3) * 0.3, z); q.m.rotation.x += dt * 3; q.m.visible = t < RISQUE.slide; }
        if (t < RISQUE.slide && Math.random() < dt * 40) { const q = r.puffs[Math.floor(Math.random() * r.puffs.length)]; spark(q.m.position.x, q.m.position.y + 1, q.m.position.z, 0xffffff, 2, 3); }
        if (t < RISQUE.slide) for (const p of mine()) if (!r.hit.has(p.b) && !spared(p.b, e) && Math.abs(p.x - e.x) < e.r && p.z > zf - 3.5 && p.z < zf + 1.2) { r.hit.add(p.b); frappe(p, p.x, zf - 4, RISQUE.damage, 9, 1.5, 0, 1); } // swept along, stunned
        if (Math.abs(me.z - zf) < 15 && Math.abs(me.x - e.x) < e.r + 10 && t < RISQUE.slide) shake = Math.max(shake, 0.15);
      }
      r.done = t > RISQUE.slide && !!r.puffs?.every((q) => q.m.removeFromParent());
    }
    if (e.name === "Pont qui s'effondre" && T?.weak) {
      const w = T.weak, g = w.g;
      if (t > -5 && t < 0) g.position.set(w.x + Math.sin(t * 60) * 0.04, Math.sin(t * 47) * 0.03, w.z); // it creaks
      if (t >= 0 && !r.fell) { // down
        r.fell = true;
        for (const c of w.cells) RISK.sunk.add(c);
        for (const p of mine()) if (w.cells.includes(cellAt(p.x, p.z))) frappe(p, w.x, w.z, RISQUE.damage * 0.7);
        for (let k = 0; k < 6; k++) spark(w.x + (Math.random() - 0.5) * 4, -0.6, w.z + (Math.random() - 0.5) * 4, 0xd8f4ff, 6, 3);
      }
      if (r.fell && t < 1.5) { g.position.y = -Math.min(2.4, 4.9 * t * t); g.rotation.z = Math.min(0.25, t * 0.3); }
      if (t > RISQUE.gone && t < RISQUE.gone + 2) { g.position.y = -2.4 * (1 - (t - RISQUE.gone) / 2); g.rotation.z = 0.25 * (1 - (t - RISQUE.gone) / 2); } // built again, out of the water
      if (t >= RISQUE.gone + 2) { g.position.set(w.x, 0, w.z); g.rotation.z = 0; for (const c of w.cells) RISK.sunk.delete(c); r.done = true; }
    }
    if (!e.zone || r.done) risks.splice(risks.indexOf(r), 1);
  }
});
window.risques = { ZR, risks, LAVE, RIVER, drain, RISK, mine, PIEDS, tops, BOULDER, STONE, SNOW, SHADE, PUFF, weak: T?.weak, me: () => ({ ...me, body: !!body, dead: !!body?.dead }) }; // for the tests
const finRisques = () => { // a fresh game: every zone at rest
  for (const r of risks) { r.rocks?.forEach((k) => { k.m?.removeFromParent(); k.shade?.removeFromParent(); }); r.puffs?.forEach((q) => q.m.removeFromParent()); }
  risks.length = 0; riskT = RISQUE.first; riskLast = -1;
  for (const s of Object.values(RISK)) s.clear();
  LAVE.m.count = RIVER.m.count = 0;
  if (T?.weak) { T.weak.g.position.set(T.weak.x, 0, T.weak.z); T.weak.g.rotation.z = 0; }
};
const risqueDe = (e) => { if (Number.isInteger(e.i) && e.i >= 0 && e.i < ZR.length && Number.isInteger(e.s)) lanceRisque(e.i, e.s); }; // the host's call, on a guest
// ---- throwing, with a click (the pointer locked) or F: with no body a test disc, 24 m/s straight for 3 s; embodied, the species' own shot (especes.js), as often as its build allows
// anything it meets stops it (a character too: what sticks stays in it); the mountain's gusts bend it; one that cuts brings a rope bridge down
const DISC = { kind: "cut", damage: 20, speed: 24, fall: 0, every: 0.2, spin: [0, 25, 0], cuts: true, life: 3 };
const disc = new THREE.Mesh(new THREE.CylinderGeometry(0.32, 0.32, 0.06, 20), kit.paint("#7FFFE0", { emissive: 0x3fbfa0 }));
const shots = [], UP = new THREE.Vector3(0, 1, 0), aim = new THREE.Vector3();
let ready = 0, away = 0, swing = 9, since = 9; // seconds to the next throw, boomerangs still out, seconds since the last throw, since the weapon was back in hand
const model = (s, scale) => { // one per body, cloned at each throw: held by its middle, or by its point when it flies point first
  const { g, add } = kit.rig(), p = add(s.pieces, 0, 0, 0), box = new THREE.Box3().setFromObject(p), c = box.getCenter(new THREE.Vector3());
  p.position.set(-c.x, s.along ? -box.max.y : -c.y, -c.z);
  if (s.zap) { // user 04/12 « c'est pas clair visuellement qui fait de l'électricité »: the thunder stone glows yellow from within, cracked with lightning
    p.traverse((m) => { if (m.isMesh) m.material = Object.assign(m.material.clone(), { emissive: new THREE.Color(s.zap).multiplyScalar(0.35) }); });
    const vein = new THREE.MeshBasicMaterial({ color: s.zap }), sz = box.getSize(new THREE.Vector3()).multiplyScalar(0.5);
    for (let k = 0; k < 6; k++) { // a zigzag on each face, a little off true
      const ax = k >> 1, sg = k & 1 ? 1 : -1, z = new THREE.Group();
      for (let j = 0; j < 3; j++) { const l = new THREE.Mesh(new THREE.BoxGeometry(0.11, 0.014, 0.014), vein); l.position.set((j - 1) * 0.08, (j % 2 ? 0.025 : -0.025) + (k % 3 - 1) * 0.02, 0); l.rotation.z = j % 2 ? -0.6 : 0.6; z.add(l); }
      z.position.setComponent(ax, sg * (sz.getComponent(ax) + 0.012));
      if (ax === 0) z.rotation.y = Math.PI / 2; else if (ax === 1) z.rotation.x = Math.PI / 2;
      z.rotateZ(k * 1.1);
      g.add(z);
    }
  }
  g.scale.setScalar(scale);
  return g;
};
const depart = new THREE.Vector3(), cam0 = new THREE.Vector3();
// where a throw leaves (user 02/12: « ça part du début de l'écran, on dirait même que les projectiles viennent de derrière soi »): the weapon as seen. In the eye, the one in the paw,
// where heros.js draws it (k× as big, k× as far); seen from behind, the body's own; null: no weapon in hand
const hand = () => {
  if (behind) return body.weapon.parent && body.arms.includes(body.weapon.parent) ? body.weapon.getWorldPosition(depart) : null;
  const sl = fp.slots.find((q) => q.holds && q.grip && q.g.visible);
  if (!sl) return null;
  sl.grip.getWorldPosition(depart);
  if (heroes.ready) camera.getWorldPosition(cam0), depart.sub(cam0).multiplyScalar(body.g.scale.x / fp.k).add(cam0);
  return depart;
};
// the aim (user 03/12: « le réticule est censé correspondre à là où les projectiles touchent … c'est le cœur du jeu »): the crosshair stays at the screen's centre, in the eye and
// seen from behind; the camera's centre ray finds what it points at (a foe's limb, else the first solid, 80 m at most) and each throw flies from the hand to that very point,
// raised for its fall. It used to fly to the cross's point 30 m out, whatever the distance: 20–90 cm off at 3–10 m (audit 03/12)
const aimO = new THREE.Vector3(), aimDir = new THREE.Vector3(), aimT = new THREE.Vector3(), aimRay = new THREE.Raycaster(), aimTo = new THREE.Vector3(), aimSide = new THREE.Vector3();
const target = () => {
  camera.updateMatrixWorld(); camera.getWorldPosition(aimO); camera.getWorldDirection(aimDir);
  const t0 = Math.max(0, aimT.set(me.x, me.eye, me.z).sub(aimO).dot(aimDir)); // from the eye on: seen from behind, nothing between the camera and the walker counts
  let far = 80, on = null;
  for (let t = t0 + 0.2; t < far; t += 0.2) if (blocked(aimO.x + aimDir.x * t, aimO.y + aimDir.y * t, aimO.z + aimDir.z * t)) { far = t; break; }
  aimRay.set(aimT.copy(aimO).addScaledVector(aimDir, t0), aimDir); aimRay.far = far - t0;
  for (const b of folk) {
    if (!b?.g.parent || b.dead || b === body || mates(body, b) || aimRay.ray.distanceSqToPoint(aimTo.set(b.x, b.g.position.y + b.height / 2, b.z)) > (b.height + 0.5) ** 2) continue;
    const limbs = limbsOf(b); b.g.updateMatrixWorld(true);
    const i = aimRay.intersectObject(b.g, true).find((i) => limbs.includes(i.object.parent));
    if (i && i.distance < aimRay.far) { aimRay.far = i.distance; on = { b, part: i.object.parent }; } // the nearest foe's limb on the ray
  }
  return { t0, on, t: t0 + aimRay.far, point: aimT.copy(aimO).addScaledVector(aimDir, t0 + aimRay.far) };
};
// the throws fire() makes, also flown ahead by the lob's landing ring: where they leave, their speeds
const throws = () => {
  const s = body?.shot ?? DISC, hands = body ? body.arms.filter((a) => a.parent).length : 2, n = hands < 2 && !s.mouth ? Math.ceil((s.count ?? 1) / 2) : s.count ?? 1, reach = Math.min(1, (body?.height ?? 1.5) / 1.5); // one arm left, half the volley
  const eye = zoom > 0.5, P = body && !s.mouth && !eye ? hand() : null, side = body && !s.mouth && !eye ? 0.25 * reach * (body.arms[0].parent ? 1 : -1) : 0;
  let x = P ? P.x : me.x + Math.cos(me.yaw) * side, z = P ? P.z : me.z - Math.sin(me.yaw) * side, y = P ? P.y : me.eye - (eye ? 0 : !body ? 0.35 : s.mouth ? 0.1 : 0.3 * reach); // from the weapon in hand, or the mouth
  const v = [];
  const T = target();
  if (s.lob) { // a lob falls on what the cross is on (its low arc), else, out of reach or on the sky, the cross's way raised; the ring on the ground shows where.
    // It flew parallel to the cross from the right paw, raised a fixed 0.15 rad: always right of the cross, over a head aimed at (user 03/12: « ça tire à droite »)
    const dx = T.point.x - x, dy = T.point.y - y, dz = T.point.z - z, dh = Math.hypot(dx, dz) || 1e-3, sp = s.speed, g = s.fall, disc = sp ** 4 - g * (g * dh * dh + 2 * dy * sp * sp);
    const pitch = T.t < 79 && disc >= 0 ? Math.atan((sp * sp - Math.sqrt(disc)) / (g * dh)) : Math.asin(aimDir.y) + s.lob, c = Math.cos(pitch), yaw0 = Math.atan2(-dx, -dz);
    for (let k = 0; k < n; k++) { const yaw = yaw0 + (k - (n - 1) / 2) * (s.fan ?? 0); v.push([-Math.sin(yaw) * c * sp, Math.sin(pitch) * sp, -Math.cos(yaw) * c * sp]); }
    return { s, n, x, y, z, v };
  }
  if (aimTo.set(x, y, z).sub(aimO).dot(aimDir) > T.t - 0.3) ({ x, y, z } = aimTo.copy(aimO).addScaledVector(aimDir, T.t0)); // the foe nearer than the hand: from the eye, so it cannot start past it
  aimSide.crossVectors(aimDir, UP).normalize();
  for (let k = 0; k < n; k++) { // a pair (blades, quills): the first right on the cross, the next 12 cm beside it (±7.5 cm round it missed thin limbs both, shot test 03/12)
    aimTo.copy(T.point).addScaledVector(aimSide, k * 0.12);
    const dx = aimTo.x - x, dy = aimTo.y - y, dz = aimTo.z - z, dh = Math.hypot(dx, dz), g = s.fall ?? 0, sp = s.speed;
    let pitch = Math.atan2(dy, dh);
    for (let i = 0; i < 3 && g && dh > 0.1; i++) { const t = dh / (sp * Math.cos(pitch)), miss = sp * Math.sin(pitch) * t - (g * t * t) / 2 - dy; pitch -= Math.atan2(miss, dh); } // raised for the fall, to the point
    const c = Math.cos(pitch);
    v.push([(dx / (dh || 1)) * c * sp, Math.sin(pitch) * sp, (dz / (dh || 1)) * c * sp]);
  }
  return { s, n, x, y, z, v };
};
const fire = () => {
  const s = body?.shot ?? DISC, hands = body ? body.arms.filter((a) => a.parent).length : 2;
  if (ready > 0 || away >= 3 || body?.dead || shield.on || CALE.has(body?.sort?.k) || (!hands && !s.mouth)) return; // no arm, no throw: the frog still spits
  ready = s.every / (body?.build.rate ?? 1) / (boon(body, "rafale") ? POWER.rafale : 1); swing = 0;
  const { n, x, y, z, v } = throws();
  for (const [vx, vy, vz] of v) {
    const m = (body?.model ?? disc).clone();
    scene.add(m);
    shots.push({ s, m, x, y, z, vx, vy, vz, t: 0, stuck: 0, roll: 0, power: body?.build.power ?? 1 });
  }
  if (NET && body) tirs(body, n);
  feinte(body, n);
  sons.joue(body ? `tir.${body.card.name}` : "tir");
  if (s.back) away += n;
};
const volley = (b, t = { x: me.x, z: me.z, y: me.eye - EYE, height: body.height }, off = 0.08) => { // a character throws at the chest of t (the walker by default), raised for the fall, a little off
  const s = b.shot, n = s.count ?? 1, w = !s.mouth && b.weapon?.parent && b.arms.includes(b.weapon.parent) ? b.weapon.getWorldPosition(depart) : null; // from its weapon, as the walker's
  const x = w ? w.x : b.x, y = w ? w.y : b.g.position.y + b.height * 0.7, z = w ? w.z : b.z, ty = t.y + t.height * 0.55, d = Math.hypot(t.x - x, t.z - z);
  const yaw = Math.atan2(t.x - x, t.z - z) + (Math.random() - 0.5) * off, pitch = Math.atan2(ty - y, d) + (s.fall * d) / (2 * s.speed * s.speed), c = Math.cos(pitch); 
  b.model ??= model(s, b.g.scale.x * (s.size ?? 1));
  for (let k = 0; k < n; k++) { const a = yaw + (k - (n - 1) / 2) * (s.fan ?? 0), m = b.model.clone(); scene.add(m); shots.push({ s, m, x, y, z, vx: Math.sin(a) * c * s.speed, vy: Math.sin(pitch) * s.speed, vz: Math.cos(a) * c * s.speed, t: 0, stuck: 0, roll: 0, power: b.build.power, from: b }); }
  if (NET && !b.net) tirs(b, n); // a bot of the host's: the others see its throw
  feinte(b, n);
  sons.joue(`tir.${b.card?.name}`, oreille(b));
};
// held down, F or the left button throws as fast as the weapon comes back: a flow, not one shot a press (user, 2026-11-30: « l'impression de tabasser »)
// the right button: the species' action, or for the walrus (a sniper) the zoom while held
const trig = { F: false, M: false }, sniper = () => body?.card.name === "Morse";
let zoom = 0, zoomed = false;
addEventListener("keydown", (e) => e.code === "KeyF" && (trig.F = true));
addEventListener("keyup", (e) => e.code === "KeyF" && (trig.F = false));
renderer.domElement.addEventListener("mousedown", (e) => document.pointerLockElement === renderer.domElement && (e.button === 2 ? (sniper() ? ((zoomed = true), sons.joue("zoom")) : act()) : (trig.M = true)));
addEventListener("mouseup", (e) => (e.button === 2 ? (zoomed = false) : (trig.M = false)));
const letGo = () => { trig.F = trig.M = zoomed = false; };
addEventListener("blur", letGo);
document.addEventListener("pointerlockchange", () => document.pointerLockElement !== renderer.domElement && letGo());
renderer.domElement.addEventListener("contextmenu", (e) => e.preventDefault());
// the dust, sparks and drops: one cloud of round points (a white disc as the sprite: square ones looked like Lego bits), recycled in turn
const dotSprite = Object.assign(document.createElement("canvas"), { width: 32, height: 32 }), dotPen = dotSprite.getContext("2d");
dotPen.fillStyle = "#fff"; dotPen.arc(16, 16, 15, 0, 7); dotPen.fill();
const SPARKS = 600, sparks = new THREE.Points(new THREE.BufferGeometry(), new THREE.PointsMaterial({ size: 0.15, vertexColors: true, map: new THREE.CanvasTexture(dotSprite), alphaTest: 0.5 }));
sparks.geometry.setAttribute("position", new THREE.Float32BufferAttribute(new Float32Array(SPARKS * 3).fill(-1e4), 3)).setAttribute("color", new THREE.Float32BufferAttribute(new Float32Array(SPARKS * 3), 3));
sparks.frustumCulled = false;
scene.add(sparks);
const drift = new Float32Array(SPARKS * 3), left = new Float32Array(SPARKS), tint = new THREE.Color();
let next = 0;
const eyeClose = new THREE.Vector3(), atEye = (x, y, z) => camera.position.distanceToSquared(eyeClose.set(x, y, z)) < 1; // one's own wounds: no splinters in the lens
const spark = (x, y, z, hex, n, spread) => {
  if (atEye(x, y, z)) return;
  tint.setHex(hex);
  for (let k = 0; k < n; k++, next = (next + 1) % SPARKS) {
    sparks.geometry.attributes.position.setXYZ(next, x, y, z);
    sparks.geometry.attributes.color.setXYZ(next, tint.r, tint.g, tint.b);
    drift.set([(Math.random() - 0.5) * spread, Math.random() * spread * 0.8, (Math.random() - 0.5) * spread], next * 3);
    left[next] = 0.3 + Math.random() * 0.4;
  }
  sparks.geometry.attributes.color.needsUpdate = true;
};
// blood, as the POC's drops: a spurt where a blade, a point or a stone goes in (user 03/12: the pool must come from the blood seen, not out of a hat)
const BLEED = { pierce: 6, cut: 8, blunt: 5 }, gicle = (p, n, spread = 2.4) => spark(p.x, p.y, p.z, 0x8a1424, n, spread);
const pools = [], poolGeo = new THREE.CircleGeometry(0.6, 10).rotateX(-Math.PI / 2); // where fire or acid splashed the ground: a flat stain spreading and fading over 3 s
const puddle = (x, z, color, r = 0.6) => { const m = new THREE.Mesh(poolGeo, new THREE.MeshBasicMaterial({ color, transparent: true, depthWrite: false })); m.position.set(x, floor(x, z) + 0.03, z); scene.add(m); pools.push({ m, t: 0, k: r / 0.6 }); };
// the lobbed ones burst over a zone (s.area m): everyone in it but the thrower and the one struck straight takes half the blow on its limb nearest the burst (the legs, mostly), less toward the edge: a zone needs no aim, so it hurts less
const nigh = new THREE.Vector3(), blast = new THREE.Vector3();
const splash = (d, w) => {
  const s = d.s, R = s.area, by = d.from ?? body;
  blast.set(d.x, d.y, d.z);
  for (const b of [body, ...folk]) {
    if (!b || b === by || b === w?.b || b.dead || (b === body ? me.fly : !b.g.parent) || (by?.duel && b !== by.duel.foe)) continue;
    const at = b === body ? me : b;
    if ((at.x - d.x) ** 2 + (at.z - d.z) ** 2 > (R + 1) ** 2) continue;
    let part = null, best = R;
    for (const p of limbsOf(b)) { const e = p.getWorldPosition(from).distanceTo(blast); if (e < best) { best = e; part = p; nigh.copy(from); } }
    if (!part) continue;
    wound({ b, part, point: nigh.clone(), normal: UP }, { ...d, zone: true, s: { ...s, damage: (s.damage ?? 20) * 0.5 * (1 - (0.6 * best) / R) }, vx: 0, vy: 0, vz: 0 }); // no push from the zone: a pushed bot cannot throw, and a hail of them pinned every foe down (duels 2026-11-30)
  }
};
// the blow heard where it lands: in a body by its kind (the head a cartoon bonk), on the ground, the thunder stone's crackle
const bruitCoup = (d, w) => { const at = w ? w.point : { x: d.x, y: d.y, z: d.z }, k = d.s.kind; sons.joue(w ? `touche.${k}` : `sol.${k}`, at); if (w && w.part === w.b.head) sons.joue("tete", at); if (d.s.zap) sons.joue("zap", at); };
const hit = (d, w) => {
  const s = d.s;
  if (d.leurre) w = null; // a fake's throw: it bursts, harmless
  bruitCoup(d, w);
  if (w) { Object.assign(d, { x: w.point.x, y: w.point.y, z: w.point.z }); wound(w, d); }
  if (w && s.through) { d.past = w.b; return; } // the penguin's shards go through, the hole left open, and fly on to the next foe; the rabbit's quills stick in the first (user 03/12: « visuellement c'est bien les épingles qui restent collées au corps »)
  if (s.back) { d.home = true; return; } // a boomerang turns back
  d.stuck = d.t;
  spark(d.x, d.y, d.z, s.burst ?? 0xffffff, 14, 3);
  if (!s.stick) d.m.visible = false; // it bursts
  else if (w) { d.m.position.set(d.x, d.y, d.z); w.part.attach(d.m); } // it stays in the limb it struck
  if (s.splash && d.y - floor(d.x, d.z) < 0.6) puddle(d.x, d.z, s.splash, s.area);
  if (s.area) { if (!d.leurre) splash(d, w); if (!s.splash) dust(d.x, d.z, s.burst, 40, s.area * 1.6); }
  if (s.zap && w) for (let k = 0; k < 4; k++) spark(w.b.x, w.b.g.position.y + w.b.height * (0.15 + 0.25 * k), w.b.z, s.zap, 6, 1.6); // the one struck crackles head to foot
  if (s.zap) for (let k = 0; k < 6; k++) { const a = Math.random() * 6.28, r = Math.random() * s.area * 0.7; spark(d.x + Math.sin(a) * r, d.y + 0.2, d.z + Math.cos(a) * r, s.zap, 5, 3); } // the thunder stone crackles over its zone
};
// how far its limbs reach from its middle, in its own frame (once a body): the walrus' arm sits 1.6 m out, the old 0.15 + height × 0.15 (0.49 m) let shots at it fly through (user 03/12)
const reachC = new THREE.Vector3(), reachS = new THREE.Vector3();
const reachOf = (b) => { b.g.updateMatrixWorld(true); let m = 0; for (const p of limbsOf(b)) p.traverse((o) => { if (!o.isMesh) return; o.geometry.boundingSphere ?? o.geometry.computeBoundingSphere(); const s = o.geometry.boundingSphere; b.g.worldToLocal(reachC.copy(s.center).applyMatrix4(o.matrixWorld)); m = Math.max(m, Math.hypot(reachC.x, reachC.z) + (s.radius * o.getWorldScale(reachS).x) / b.g.scale.x); }); return m; };
const struck = (x, y, z, by, past) => [by && body, ...folk].filter((b) => b && b !== by && b !== past && !mates(by ?? body, b) && (!by?.duel || b === by.duel.foe) && (b === body || b.g.parent) && !b.dead && y > b.g.position.y && y < b.g.position.y + b.height && (b.x - x) ** 2 + (b.z - z) ** 2 < ((b.reach ??= reachOf(b)) * b.g.scale.x + 0.15) ** 2); // all near enough: an upright cylinder round all its limbs, then a ray finds the limb (all of them: the walrus' wide cylinder took the penguin's shots 1.3 m away, shot test 03/12)
// ---- wounds: a character has its build's life and each limb a share of it (torso all, head 0.7, the others 0.35; the head takes double); the limb under the shot found by a ray, the weapon's kind saying what it does:
// pierce leaves holes (a limb at 0 hangs limp), cut leaves gashes and severs a limb at 0 (half on the torso), melt burns or eats it down over 3 s, freeze ices it 4 s (slower) and the next blow shatters it, blunt stuns, dents and pushes back.
// One leg lost hobbles, both crawl. Down (no life left, or no head), the body goes the way of the last blow (over backwards, melted down, frozen then shattered, flung) and is back whole 4 s later.
const ray = new THREE.Raycaster(), from = new THREE.Vector3(), GORE = 0x8a1a24, HOLE = 0x2a0c10, ICE = new THREE.Color("#d6f2ff"), bits = [], sore = new Set();
const STUMP = new THREE.SphereGeometry(0.06, 6, 4), CHUNK = new THREE.IcosahedronGeometry(0.07, 0), ICY = kit.paint("#d6f2ff", { transparent: true, opacity: 0.85 }), RING = new THREE.RingGeometry(1, 1.3, 10), inks = new Map();
const LENS = [[-1, 0], [-0.4, 0.5], [0.4, 0.5], [1, 0], [0.4, -0.5], [-0.4, -0.5]].map(([x, y]) => new THREE.Vector2(x, y)), SLIT = new THREE.ShapeGeometry(new THREE.Shape(LENS)), SLIT_IN = SLIT.clone().scale(0.8, 0.4, 1).translate(0, 0, 0.003); // a gash: a red lens, its dark lips inside
const ink = (c) => inks.get(c) ?? inks.set(c, new THREE.MeshBasicMaterial({ color: c })).get(c);
const limbsOf = (b) => [b.torso, b.head, ...b.arms, ...b.legs, b.tail, ...(b.limp ?? [])].filter((p) => p?.parent && !p.userData.gone); // what can still be hit
const touch = (b, x, y, z, d) => { // shortcut: one ray down the shot's middle, so a big stone can slip between thin limbs; cast a sphere if it shows
  const r = 0.3 + b.height * 0.3, limbs = limbsOf(b);
  aim.set(d.vx, d.vy, d.vz).normalize();
  ray.set(from.set(x, y, z).addScaledVector(aim, -r), aim);
  ray.far = 2 * r;
  b.g.updateMatrixWorld(true);
  const i = ray.intersectObject(b.g, true).find((i) => limbs.includes(i.object.parent));
  return i && { b, part: i.object.parent, point: i.point, normal: i.face.normal.clone().transformDirection(i.object.matrixWorld) };
};
const own = (m) => { if (!m.userData.base) { m.material = m.material.clone(); m.userData.base = m.material.color.clone(); } return m.material; }; // a limb's mesh gets its own material at its first wound
const flesh = (part) => part.children.filter((m) => m.isMesh && !m.userData.mark);
const stain = (part, to, k) => { // its own colours, lerped toward `to` (null: back to its own)
  for (const m of flesh(part)) own(m);
  for (const m of part.children) if (m.userData.base) { m.material.color.lerp(to ?? m.userData.base, k); m.material.emissive?.lerp(glow.copy(to ?? BLACK).multiplyScalar(0.45), k); } // vertex colours: the colour can only darken, the glow lightens to ice
};
const glow = new THREE.Color(), BLACK = new THREE.Color(0);
const basis = new THREE.Matrix4(), level = new THREE.Vector3(), skew = new THREE.Matrix4(), size = new THREE.Vector3();
const mark = (part, point, normal, geo, color, sx, sy = sx) => { // flat on the face it struck, lying level (a blade swings flat)
  const m = new THREE.Mesh(geo, ink(color));
  m.position.copy(point).addScaledVector(normal, 0.006);
  if (level.crossVectors(UP, normal).lengthSq() < 0.01) level.set(1, 0, 0);
  m.quaternion.setFromRotationMatrix(basis.makeBasis(level.normalize(), from.crossVectors(normal, level), normal));
  m.scale.set(sx, sy, 1);
  m.userData.mark = true;
  part.attach(m);
};
const girth = (part) => Math.min(...flesh(part).map((m) => { m.geometry.boundingSphere ?? m.geometry.computeBoundingSphere(); return m.geometry.boundingSphere.radius * m.getWorldScale(size).x; })); // how big the limb is, for marks that stay on it
// a hole goes through: each mesh of the limb drops what lies within the hole's radius of its line (in the mesh's own frame, so it follows the limb), the inside seen through it red
const HOLES = 8, BORE = `varying vec3 vBore;\nuniform vec3 boreP[${HOLES}], boreD[${HOLES}];\nuniform float boreR[${HOLES}];\nuniform int boreN;`;
const bore = (part, point, dir, r) => {
  for (const m of flesh(part)) {
    const mat = own(m);
    if (!mat.userData.bore?.P[0]?.isVector3) { // none yet, or a clone's: material.clone() JSON-copies userData (plain objects) and drops the hole shader
      const h = (mat.userData.bore = { P: [...Array(HOLES)].map(() => new THREE.Vector3()), D: [...Array(HOLES)].map(() => new THREE.Vector3(0, 0, 1)), R: Array(HOLES).fill(0), n: { value: 0 }, k: 0 });
      mat.side = THREE.DoubleSide;
      mat.customProgramCacheKey = () => "bored";
      mat.onBeforeCompile = (sh) => {
        Object.assign(sh.uniforms, { boreP: { value: h.P }, boreD: { value: h.D }, boreR: { value: h.R }, boreN: h.n });
        sh.vertexShader = sh.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vBore;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvBore = transformed;");
        sh.fragmentShader = sh.fragmentShader.replace("#include <common>", `#include <common>\n${BORE}`)
          .replace("#include <clipping_planes_fragment>", `#include <clipping_planes_fragment>\nfor (int i = 0; i < ${HOLES}; i++) { if (i >= boreN) break; vec3 q = vBore - boreP[i]; q -= dot(q, boreD[i]) * boreD[i]; if (dot(q, q) < boreR[i] * boreR[i]) discard; }`)
          .replace("#include <color_fragment>", "#include <color_fragment>\nif (!gl_FrontFacing) diffuseColor.rgb = vec3(0.42, 0.05, 0.08);");
      };
      mat.needsUpdate = true;
    }
    const h = mat.userData.bore, i = h.k++ % HOLES; // past eight, the oldest closes
    h.n.value = Math.min(HOLES, h.k);
    m.worldToLocal(h.P[i].copy(point));
    h.D[i].copy(dir).transformDirection(skew.copy(m.matrixWorld).invert());
    h.R[i] = r / m.getWorldScale(size).x;
  }
};
const fling = (o, vx, vy, vz) => bits.push({ o, vx, vy, vz, spin: (Math.random() - 0.5) * 12, t: 0 });
const shards = (at, n) => { if (atEye(at.x, at.y, at.z)) return; spark(at.x, at.y, at.z, 0xdff8ff, n * 4, 4); for (let k = 0; k < n; k++) { const m = new THREE.Mesh(CHUNK, ICY); m.position.copy(at); scene.add(m); fling(m, (Math.random() - 0.5) * 5, 2 + Math.random() * 3, (Math.random() - 0.5) * 5); } };
const lose = (b, part, how, d) => {
  if (b.net && !distant) return;
  const w = part === b.head ? "head" : b.arms.includes(part) ? `arm${b.arms.indexOf(part)}` : b.legs.includes(part) ? `leg${b.legs.indexOf(part)}` : part === b.tail ? "tail" : null;
  if (NET && !b.net && w) envoie({ t: "L", k: idx(b.card), w, how, by: clock - (b.byT ?? -99) < 6 && b.by?.card ? idx(b.by.card) : -1 }); // who took it, as for a death: the taker's machine scores it
  const u = part.userData, at = part.getWorldPosition(new THREE.Vector3()), leg = b.legs.includes(part), what = part === b.head ? "head" : leg ? "leg" : b.arms.includes(part) ? "arm" : "tail";
  sons.joue("membre", at);
  b.arms = b.arms.map((p) => (p === part ? new THREE.Object3D() : p)); // out of the pose: a stub in its place
  b.legs = b.legs.map((p) => (p === part ? new THREE.Object3D() : p));
  if (b.head === part) b.head = new THREE.Object3D();
  if (b.tail === part) b.tail = null;
  if (how === "pierce" || how === "blunt") { u.limp = true; (b.limp ??= []).push(part); part.rotation.set(leg ? -0.4 : 0.1, 0, 0); if (how === "blunt") part.scale.y *= 0.6; } // it hangs, crushed if struck blunt
  else {
    u.gone = how;
    if (how === "cut") { const cap = new THREE.Mesh(STUMP, ink(GORE)); cap.position.copy(part.position); part.parent.add(cap); spark(at.x, at.y, at.z, GORE, 16, 2.5); scene.attach(part); (b.flown ??= []).push(part); fling(part, d.vx * 0.15 + (Math.random() - 0.5) * 2, 3, d.vz * 0.15 + (Math.random() - 0.5) * 2); }
    else { part.visible = false; if (how === "melt") puddle(at.x, at.z, (b.goo ??= new THREE.Color(0xff6a1f)).getHex()); else shards(at, 5); }
  }
  const feet = b.legs.filter((l) => l.parent).length; // the stubs hang from nothing
  b.legPace = [0.15, 0.45, 1][feet];
  if (!feet) { b.hip *= 0.3; for (const l of b.limp ?? []) if (b.legs.length && l.rotation.x < 0) l.rotation.x = -1.5; } // on the ground, what is left of the legs out before it
  severed(b, what, how, what !== "head" && what !== "tail" && !feet && !b.arms.some((a) => a.parent)); // nothing left but the torso and the head
};
// the ground one stands on: at home a species hits harder (×1.25) and takes less (×0.8); in the opposite territory (froid and désert, montagne and campagne) the other way round, milder; the centre is neutral
const AWAY = { froid: "desert", desert: "froid", montagne: "campagne", campagne: "montagne" }, DEALT = { home: 1.25, far: 0.85, "": 1 }, TAKEN = { home: 0.8, far: 1.15, "": 1 };
window.turfs = { DEALT, TAKEN }; // for the balance duels (made neutral there)
const owners = {}; // a territory taken at its monument (the capture, further down): its holder fights there as at home
const holds = (card) => { const o = owners[HOMES[card.home][0]]; return !o || o.home === card.home; }; // its region's monument free or held by one of its own
const turf = (b) => { if (!b?.card) return ""; const at = b === body ? me : b, zone = cellAt(at.x, at.z)?.zone, mine = HOMES[b.card.home][0]; return zone === mine || owners[zone]?.home === b.card.home ? "home" : zone === AWAY[mine] ? "far" : ""; };
const harm = (b, part, dmg, how, d) => {
  if (b.net || b.invincible) return; // a puppet's life is its owner's; invincible: a check's dummy, wounded but never losing a piece
  const u = part.userData, head = part === b.head;
  b.life -= dmg;
  if (!u.limp && (u.hp -= dmg) <= 0 && part !== b.torso) lose(b, part, how, d);
  if (b.life <= 0 || (head && (u.gone || u.limp))) die(b, how, d, head ? "tete" : part === b.torso ? "torse" : ""); // the piece named before: a lost head leaves a stub in b.head
};
let tirEspion = null; // the debug's shot test: every blow seen, before anything stops it
const wound = ({ b, part, point, normal }, d) => {
  if (mates(d.from ?? body, b) || (b === body && shield.on)) return;
  tirEspion?.(b, part, point, d);
  if (b.net) return void (BLEED[d.s.kind] && gicle(point, BLEED[d.s.kind]), heroes.hit(b, part, d.s.kind, d.from ?? body, point, d.vx || d.vy || d.vz ? aim.set(d.vx, d.vy, d.vz).normalize() : normal.clone().negate(), clock, d.marks)); // a puppet: the wound seen, its owner's machine decides the harm
  const s = d.s, u = part.userData, head = part === b.head, matter = b.resist?.[s.kind] ?? 1, dmg = (s.damage ?? 20) * (d.power ?? 1) * matter * (head ? 2 : 1) * (s.kind === "cut" && part === b.torso ? 0.5 : 1) * DEALT[turf(d.from ?? body)] * TAKEN[turf(b)] * (boon(d.from ?? body, "crocs") ? POWER.crocs : 1) * (boon(b, "carapace") ? POWER.carapace : 1);
  b.by = d.from ?? body; b.byT = clock; // for the kills' list, a burn's last tick too
  if (!d.zone && !d.muet) sons.joue(`cri.${b.card?.name}`, oreille(b), { vol: 0.9, hauteur: 1.3, ecart: 1.2 }); // a short « aïe », not at every shard; loud: voices sit on top of the mix (user 04/12)
  if (b === body && d.from) came = { x: d.from.x, z: d.from.z, t: 1.5 }; else if (!d.from) touched = 0.3;
  if (b === body && s.kind !== "melt" && s.kind !== "freeze") red = 1;
  b.life ??= b.build.life;
  u.hp ??= u.full = b.build.life * (part === b.torso ? 1 : head ? 0.7 : 0.35);
  sore.add(b);
  const tranche = s.sever && part !== b.torso && (b.build.name !== "Grand" || head || (u.harpon = !u.harpon) === false); // a big build's arm or leg takes two harpoons, its head still one (05/12: walrus beat the ibex 90 %; with the head too, 0 %)
  if (u.frozen > 0 || tranche) { u.frozen = 0; return harm(b, part, Math.max(dmg, u.hp), "shatter", d); } // the ice breaks at the next blow; the walrus' harpoon breaks a limb (the head too) at once
  heroes.hit(b, part, s.kind, d.from ?? body, point, d.vx || d.vy || d.vz ? aim.set(d.vx, d.vy, d.vz).normalize() : normal.clone().negate(), clock, d.marks); // the smooth body's own wound (heros.js); d.marks: imposed ones (the doll's pins)
  if (BLEED[s.kind]) { gicle(point, BLEED[s.kind]); b.bleed = { part, at: part.worldToLocal(point.clone()) }; } // where it bleeds from, should it die of it
  if (s.kind === "pierce" && !d.marks) { const r = Math.min(0.025 * (s.size ?? 1), girth(part) * 0.3); bore(part, point, aim.set(d.vx, d.vy, d.vz).normalize(), r); mark(part, point, normal, RING, HOLE, r); }
  if (s.kind === "cut" && !d.marks) { const l = Math.min(0.08 * (s.size ?? 1), girth(part) * 0.45); mark(part, point, normal, SLIT, GORE, l, 0.045); mark(part, point, normal, SLIT_IN, HOLE, l, 0.045); }
  if (s.kind === "melt") { u.goo = b.goo = new THREE.Color(s.goo ?? s.splash); u.src = { zone: !!d.zone, mort: s.mort }; u.dps = ((u.burn > 0 ? u.burn * u.dps : 0) + dmg) / 3; u.burn = 3; return; } // the harm comes as it burns
  if (s.kind === "freeze") { u.frozen = 4 * matter; stain(part, ICE, 0.75); spark(point.x, point.y, point.z, 0xdff8ff, 12, 2); }
  if (s.kind === "blunt") { const k = (6 * matter * Math.min(1, (s.damage ?? 20) / 30)) / (Math.hypot(d.vx, d.vz) || 1); if (b === body) knock(d.vx * k, d.vz * k); else Object.assign(b, { push: { x: d.vx * k, z: d.vz * k }, state: "pause", t: 0.6 }); u.dent = 1; } // pushed as hard as the stone weighs: a flow of small ones does not pin a foe down
  harm(b, part, dmg, s.kind, d);
};
// a point on a piece's skin, struck along dir (its own meshes, as touch() finds them; its pivot if the ray misses): the debug's blows, the deaths' marks
const box3 = new THREE.Box3(), mid3 = new THREE.Vector3();
const skin = (part, dir, off) => { // off: moved from the piece's middle (the doll's pins, a little off true)
  const ms = flesh(part); box3.makeEmpty(); for (const m of ms) box3.expandByObject(m);
  if (box3.isEmpty()) return part.getWorldPosition(new THREE.Vector3());
  box3.getCenter(mid3); if (off) mid3.add(off); ray.set(from.copy(mid3).addScaledVector(dir, -2), dir); ray.far = 4;
  return ray.intersectObjects(ms, false)[0]?.point ?? mid3.clone();
};
// what some deaths leave on the body at once, as the POC's kill(): riddled (10 holes), a pincushion (14 quills), the harpoon right through the torso
const deathMarks = (b, dk, d) => {
  const n = { 1: 10, 2: 14, 3: 1 }[dk]; if (!n || !heroes.ready) return;
  const fx = d?.vx || d?.vz ? d.vx : b.by ? b.x - b.by.x : 0, fz = d?.vx || d?.vz ? d.vz : b.by ? b.z - b.by.z : 1, l = Math.hypot(fx, fz) || 1, parts = limbsOf(b);
  for (let k = 0; k < n; k++) {
    const part = dk === 3 || k % 3 === 0 ? b.torso : parts[Math.floor(Math.random() * parts.length)], sp = dk === 3 ? 0 : 0.6;
    const dir = new THREE.Vector3(fx / l + (Math.random() - 0.5) * sp, (Math.random() - 0.5) * sp * 0.6, fz / l + (Math.random() - 0.5) * sp).normalize();
    heroes.hit(b, part, "", b.by, skin(part, dir), dir, clock, [[HIT.HOLE], [HIT.QUILL], [HIT.GAPE]][dk - 1]);
  }
};
// which of the deaths (morts.js): the world's, an action's or a monster's own, else the killer's weapon by the piece taken
const mortOf = (b, how, d, piece) => DECOR[how] ?? d?.mort ?? d?.s?.mort ?? (b.by?.card ? mortPar(b.by.card.name, { tete: piece === "tete", torse: piece === "torse", zone: !!d?.zone }) : PAR_TYPE[how] ?? 0);
const die = (b, how, d, piece) => {
  if (b.dead || (b.net && !distant)) return; // a puppet dies only when its owner says so
  b.dead = { t: 0, how, exile: !DEBUG && !!b.card && !holds(b.card), mort: mortOf(b, how, d, piece) };
  if (clock - (b.byT ?? -99) < 6 && b.by?.g && b.by !== b) b.dead.by = b.by; // its killer, a body: the death cam frames it, the eyes left behind stare at it
  if (how === "cut" && b.dead.mort === 10 && b.head.parent) lose(b, b.head, "cut", d); // the finishing cut takes the head, when it is the beheading (cut in two or sliced keep it: audit 03/12, their « Décapité ! » card was wrong)
  deathMarks(b, b.dead.mort, d);
  slain(b, how);
  sons.joue(`cri.${b.card?.name}`, oreille(b), { ecart: 0 }); sons.joue([11, 12].includes(b.dead.mort) ? `mort.${b.dead.mort}` : `mort.${how === "pierce" ? "shot" : how}`, oreille(b), { ecart: 0 }); // pierce (penguin, rabbit) is the « criblé » sound: it was silent (recette 05/12, B-013)
  if (b.dead.by === body && b !== body) sons.joue("tue");
  b.g.rotation.order = "YXZ"; // falls over in its own frame
  if (how === "blunt" && b !== body) { const k = 9 / (Math.hypot(d.vx, d.vz) || 1); b.push = { x: d.vx * k, z: d.vz * k }; }
  if (how === "melt") puddle(b.x, b.z, (b.goo ??= new THREE.Color(0xff6a1f)).getHex()); // no burn before (a death called straight): the fire's orange
  if (how === "freeze") for (const p of limbsOf(b)) stain(p, ICE, 0.8);
  if (how === "shatter" && !smooth(b)) { b.dead.broke = true; shatterAll(b); }
  if (NET && !b.net) envoie({ t: "M", k: idx(b.card), how, mort: b.dead.mort, by: clock - (b.byT ?? -99) < 6 && b.by?.card ? idx(b.by.card) : -1, vx: r2(d?.vx ?? 0), vz: r2(d?.vz ?? 0) });
};
const smooth = (b) => heroes.ready && b.dead?.mort > 0; // the smooth body plays its death itself (heros.js): the old one stays as it stood, unseen
const LAVA = new THREE.Color(0x3a1408);
const plunge = (b, x, z) => { const how = fate(x, z); b.back = { x: b.x, z: b.z }; Object.assign(b, { x, z, push: { x: 0, z: 0 }, life: 0 }); die(b, how, { vx: 0, vz: 0 }); }; // thrown in: gone at once, whoever threw last scores it
const shatterAll = (b) => { shards(b.torso.getWorldPosition(new THREE.Vector3()), 10); for (const c of b.g.children) c.visible = false; };
const mourn = (b, dt) => { // the way down, then back whole
  const D = b.dead;
  D.t += dt;
  if (D.how === "lava") { for (const p of limbsOf(b)) stain(p, LAVA, dt * 2); if (Math.random() < dt * 20) spark(b.x, (b.gy ?? floor(b.x, b.z)) + 0.2, b.z, 0xff7a1a, 1, 1); }
  const P = smooth(b) && D.pool; // the blood (heros.js): from the wound while it stands stunned, a splash where its trunk hits the ground
  if (P && D.t < P.t1 && b.bleed?.part.parent && Math.random() < dt * 30) gicle(b.bleed.part.localToWorld(from.copy(b.bleed.at)), 2, 1.2);
  if (P && !P.splash && D.t >= P.t1) { P.splash = true; const [x, y, z] = P.body; gicle({ x, y: y + 0.15, z }, D.mort === 9 || D.mort === 11 ? 40 : 24, 3.5); }
  if (smooth(b)) { if (D.mort === 4 && !D.broke && D.lag != null && deathT(4, D.t - D.lag) > 1.8) { D.broke = true; const c = b.torso.getWorldPosition(new THREE.Vector3()); for (const dy of [-0.5, 0, 0.5]) shards(c.clone().setY(c.y + dy * b.g.scale.y), 5); } } // its death is the shader's; the ice statue bursts into the game's shards when the shader drops it (corps.js: dk 4, t > 1.8) else if (D.how === "melt") { b.g.scale.y = b.g.scale.x * Math.max(0.02, 1 - D.t / 2); for (const p of limbsOf(b)) stain(p, b.goo, dt * 2); }
  else if (D.how === "freeze") { if (D.t > 0.6 && !D.broke) { D.broke = true; shatterAll(b); } }
  else if (D.how !== "shatter") b.g.rotation.x = -Math.min(1, D.t / 0.5) * 1.45; // over backwards
  b.g.position.set(b.x, (b.gy ?? floor(b.x, b.z)) - (D.how === "fall" ? 4.9 * D.t * D.t : D.how === "lava" || D.how === "water" ? Math.min(b.height + 0.3, D.t * 0.9) : 0), b.z); // down the void, or sinking in the lava
  if (D.t < MORT) return; // the death itself is the wait (user 03/12), exile or not
  const bed = DEBUG ? b.post : rebirth(b.card, D.exile);
  if (bed) Object.assign(b, { x: bed.x, z: bed.z, gy: floor(bed.x, bed.z) }); else if (b.back) Object.assign(b, b.back); // back home, or on the brink it was thrown from
  b.back = null;
  renew(b);
};
const renew = (b) => { // whole again where it stands (b.x, b.z): after its death, or for the next duel
  const n = build(SPECIES.find((f) => f.card === b.card));
  b.g.clear();
  b.g.add(...n.g.children);
  b.g.scale.copy(n.g.scale);
  b.g.rotation.set(0, b.g.rotation.y, 0, "XYZ");
  Object.assign(b, { torso: n.torso, head: n.head, ears: n.ears, arms: n.arms, legs: n.legs, tail: n.tail, weapon: n.weapon, hip: n.hip, life: n.build.life, limp: [], legPace: 1, pace: 1, dead: null, push: null, boon: null, hits: [], flown: [], bleed: null });
  sore.delete(b);
};
kit.ticks.push((dt) => {
  for (const b of sore) {
    if (b.push) { const x = b.x + b.push.x * dt, z = b.z + b.push.z * dt, k = 1 - Math.min(1, dt * (b.sort?.k === "glacon" ? 0.6 : 4)); if (b.ok(x, z)) Object.assign(b, { x, z }); else if (!b.dead && deep(x, z)) plunge(b, x, z); b.push.x *= k; b.push.z *= k; if (Math.hypot(b.push.x, b.push.z) < 0.1) b.push = null; }
    if (b.dead) continue;
    let cold = false;
    for (const p of limbsOf(b)) {
      const u = p.userData;
      if (u.burn > 0) {
        u.burn -= dt;
        stain(p, u.goo, dt * 0.8);
        if (p !== b.torso) p.scale.y = Math.max(0.3, u.hp / u.full); // sagging as it goes
        if (Math.random() < dt * 12) { p.getWorldPosition(from); spark(from.x, from.y, from.z, u.goo.getHex(), 1, 0.3); } // drips
        harm(b, p, u.dps * dt, "melt", u.src); // the burn kills as the blow that lit it would
        if (b.dead) break;
      }
      if (u.frozen > 0) { cold = true; if ((u.frozen -= dt) <= 0) stain(p, null, 1); } // thawed
      if (u.dent > 0) { u.dent = Math.max(0, u.dent - dt * 3); p.scale.x = p.scale.z = 1 + 0.3 * u.dent; }
    }
    b.pace = (b.legPace ?? 1) * (cold ? 0.4 : 1);
  }
  for (const p of [...bits]) { // severed limbs and ice tumbling down, a while on the ground
    p.t += dt;
    p.vy -= 12 * dt;
    const o = p.o.position, y = floor(o.x, o.z) + 0.05;
    o.set(o.x + p.vx * dt, o.y + p.vy * dt, o.z + p.vz * dt);
    if (o.y < y) { o.y = y; p.vy *= -0.3; p.vx *= 0.5; p.vz *= 0.5; p.spin *= 0.5; }
    p.o.rotation.x += p.spin * dt;
    p.o.rotation.z += p.spin * 0.6 * dt;
    if (p.t > 8) { p.o.removeFromParent(); bits.splice(bits.indexOf(p), 1); }
  }
});
const feinte = (b, n) => { const vrais = shots.slice(-n), p = b && ou(b); for (const d of leurres) if (d.by === b) for (const o of vrais) { const m = o.m.clone(); scene.add(m); shots.push({ ...o, m, x: o.x + d.x - p.x, y: o.y + d.gy + (d.lift ?? 0) - p.y, z: o.z + d.z - p.z, leurre: true, from: d, past: null, home: false }); } }; // a mirage's fakes throw what its maker throws, from where they stand: it bursts on what it meets, harmless
const done = (d) => { d.m.removeFromParent(); shots.splice(shots.indexOf(d), 1); if (d.s.back && !d.from) away = Math.max(0, away - 1); };
const cutBridge = (r) => {
  r.cut = 1e-6; r.v = 0;
  r.solids.forEach((s) => (s.y = -1e3));
  if (!r.cells.includes(cellAt(me.x, me.z)) || Math.abs(me.y - r.deck) > 0.5) return;
  let bank = null; // who stood on it: thrown onto the nearest bank, hurt
  for (let d = 2; d < 14 && !bank; d += 1) for (let a = 0; a < 16 && !bank; a++) { const x = me.x + Math.cos(a * 0.39) * d, z = me.z + Math.sin(a * 0.39) * d; if (!r.cells.includes(cellAt(x, z)) && can(x, z, me.y)) bank = { x, z, y: groundAt(x, z, me.y) }; }
  red = 1;
  if (bank) flight = { x: me.x, z: me.z, y: me.y, to: bank, t: 0, h: 1.5, dur: 0.6 };
};
// what stops a disc besides the ground and the walls: trunks, rocks, standing stones, as upright cylinders [radius, height] times the prop's scale, binned by 4 m
const STURDY = { tree: [1, 6], pine: [0.9, 6], fir: [0.9, 6], birch: [0.45, 6], budtree: [1, 5], bulbtree: [1, 5], palm: [0.4, 6], deadpalm: [0.4, 5], deadtree: [0.5, 4], stripetree: [1, 5], cactus: [0.4, 2], rock: [0.9, 1.2], boulder: [1.2, 1.6], brownrock: [1, 1.4], pinkrock: [1, 1.4], stripeboulder: [1.2, 1.6], pillar: [0.6, 3], menhir: [0.7, 3], menhirdown: [0.8, 1], seastack: [3, 15], crystal: [0.5, 2], leafcrystal: [0.5, 2], iceslab: [1, 1.5], obelisk: [1.2, 8], giant: [2.5, 10], well: [1, 1.5], rubble: [0.8, 0.8], sandbag: [0.6, 0.8] }; // shortcut: sizes guessed from the screenshots, not read off kit's meshes; measure them if a disc stops in thin air
const sturdy = new Map(), bin = (x, z) => `${Math.floor(x / 4)},${Math.floor(z / 4)}`;
for (const [kind, x, y, z, s = 1] of parts.props) if (STURDY[kind]) for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) { const k = bin(x + a * 4, z + b * 4); (sturdy.get(k) ?? sturdy.set(k, []).get(k)).push([x, y, z, STURDY[kind][0] * s, STURDY[kind][1] * s]); }
const blocked = (x, y, z) => y < floor(x, z) || under(x, z).some((b) => b.y > y && (b.y0 ?? 0) < y) || (sturdy.get(bin(x, z)) ?? []).some(([px, py, pz, r, h]) => y > py && y < py + h && (px - x) ** 2 + (pz - z) ** 2 < r * r);
let vol; // the shots' tick, named: the debug's shot test flies them at once
const zapHeld = new THREE.Vector3();
kit.ticks.push(vol = (dt) => {
  for (const b of [body, ...folk]) if (b?.shot?.zap && !b.dead && (b === body ? behind : b.g.parent) && b.weapon?.parent && Math.random() < dt * 12) { b.weapon.getWorldPosition(zapHeld); spark(zapHeld.x, zapHeld.y, zapHeld.z, b.shot.zap, 3, 1.1); }
  for (const d of [...shots]) {
    const s = d.s;
    d.t += dt;
    if (d.stuck || d.t > (s.life ?? 4)) { d.stuck ||= d.t; if (d.t > d.stuck + (s.stick ? Math.min(4, s.every * 8) : 1)) done(d); continue; } // a while where it stopped, then gone
    if (s.back) {
      if (d.t > 0.7) d.home = true;
      if (d.home) { // back to the hand, caught when close
        const f = d.from, ex = (f?.x ?? me.x) - d.x, ey = (f ? f.g.position.y + f.height * 0.6 : me.eye - 0.3) - d.y, ez = (f?.z ?? me.z) - d.z, l = Math.hypot(ex, ey, ez), k = Math.min(1, dt * 6);
        if (l < 0.8) { done(d); continue; }
        d.vx += ((ex / l) * s.speed - d.vx) * k; d.vy += ((ey / l) * s.speed - d.vy) * k; d.vz += ((ez / l) * s.speed - d.vz) * k;
      } // out straight where it was aimed (it curved left before: it only crossed the aim near 14 m, so it nearly never hit), then home on a curve
    }
    d.vy -= (s.fall * dt) / 2; // half the frame's fall before the move, half after: the exact parabola the throws aim by (a whole frame first: 3–33 cm low at 14 m, 03/12)
    if (gust.push && cellAt(d.x, d.z)?.zone === "montagne") d.vx += 14 * dt;
    const n = Math.ceil((Math.hypot(d.vx, d.vy, d.vz) * dt) / 0.15);
    for (let k = 0; k < n && !d.stuck; k++) {
      const h = dt / n, x = d.x + d.vx * h, y = d.y + d.vy * h, z = d.z + d.vz * h;
      const r = s.cuts && !d.leurre && ropes.find((r) => !r.cut && x > r.x0 && x < r.x1 && z > r.z0 && z < r.z1 && y > r.deck - 0.3 && y < r.deck + 1.6);
      if (r) cutBridge(r);
      let w = null;
      if (!d.home) for (const b of struck(x, y, z, d.from, d.past)) { const v = touch(b, x, y, z, d); if (v && (!w || v.point.distanceToSquared(from.set(d.x, d.y, d.z)) < w.point.distanceToSquared(from))) w = v; } // the nearest limb met, whoever it is
      if (w || (!d.home && blocked(x, y, z))) { hit(d, w); if (w && d.past === w.b && !d.stuck) { Object.assign(d, { x, y, z }); continue; } break; } // shortcut: a boomerang on its way home goes through what is in the way
      Object.assign(d, { x, y, z });
    }
    d.vy -= (s.fall * dt) / 2;
    if (d.stuck) continue;
    d.m.position.set(d.x, d.y, d.z);
    if (s.along) { d.m.quaternion.setFromUnitVectors(UP, aim.set(d.vx, d.vy, d.vz).normalize()); d.m.rotateY((d.roll += (s.spin?.[1] ?? 0) * dt)); }
    else if (s.spin) { d.m.rotation.x += s.spin[0] * dt; d.m.rotation.y += s.spin[1] * dt; d.m.rotation.z += s.spin[2] * dt; }
    if (s.trail && d.t > 0.12 && Math.random() < 0.6) spark(d.x, d.y, d.z, s.trail, 1, 0.4); // not at the eye: a point at arm's length fills the screen
    if (s.zap && d.t > 0.12 && Math.random() < 0.7) spark(d.x, d.y, d.z, s.zap, 2, 1.4); // the thunder stone crackles all the way
  }
  const spot = sparks.geometry.attributes.position;
  for (let k = 0; k < SPARKS; k++) {
    if (left[k] <= 0) continue;
    left[k] -= dt;
    if (left[k] <= 0) { spot.setY(k, -1e4); continue; }
    drift[k * 3 + 1] -= 5 * dt;
    spot.setXYZ(k, spot.getX(k) + drift[k * 3] * dt, spot.getY(k) + drift[k * 3 + 1] * dt, spot.getZ(k) + drift[k * 3 + 2] * dt);
  }
  spot.needsUpdate = true;
  for (const p of [...pools]) { p.t += dt; p.m.material.opacity = 0.8 * (1 - p.t / 3); p.m.scale.setScalar((p.k ?? 1) * (1 + p.t * 0.3)); if (p.t > 3) { scene.remove(p.m); p.m.material.dispose(); pools.splice(pools.indexOf(p), 1); } }
  // the hand: it thrusts forward, the weapon gone while it flies (or reloads), then back up from below; the frog's gourd stays
  ready = Math.max(0, ready - dt); swing += dt;
  if (trig.F || trig.M) fire();
  if (!sniper()) zoomed = false;
  const z = Math.min(1, Math.max(0, zoom + (zoomed && !me.fly ? dt : -dt) * 8)); // the walrus' scope: the view narrows to 20°, the paws out of it, the mouse slower
  if (z !== zoom) { zoom = z; camera.fov = FOV + (20 - FOV) * zoom; camera.updateProjectionMatrix(); held.visible = zoom < 0.5; lunette.style.opacity = zoom; }
  if (body) {
    const s = body.shot, out = !s.keep && (s.back ? away >= 3 : ready > 0.15) && swing > 0.12, t = Math.min(1, swing / 0.25), thrust = Math.sin(Math.PI * t) * (t < 1);
    since = out ? 0 : since + dt;
    const rise = 1 - Math.min(1, since / 0.2);
    Object.assign(fp, { thrust, rise, out }); // the paws in the eye follow (paws() in the frame)
    body.weapon.visible = !out;
    body.arms[0].rotation.x -= 1.6 * thrust; // the throwing arm, seen from behind
  }
  for (const r of ropes) {
    if (!r.cut) continue;
    r.cut += dt;
    if (r.cut < 2) r.g.position.y -= (r.v += 20 * dt) * dt; // down into the torrent
    r.g.visible = r.cut < 2;
    if (r.cut > 15) { r.cut = 0; r.g.position.y = 0; r.g.visible = true; r.solids.forEach((s) => (s.y = r.deck)); }
  }
});
Object.assign(window, { ropes, shots, fire, hurt, volley, wound, blocked, sturdy, limbsOf, plunge, target, throws, vol, DISC, touch, renew, reachOf, ticks: kit.ticks }); // vol, DISC, touch, renew, reachOf: the Rust exporters (rust/tohu/outils/exporter-tirs.mjs, exporter-coups.mjs) // ticks: a check flies its shots at once, frame by frame
Object.defineProperty(window, "body", { get: () => body }); // the walker's own, for the checks
filed(N_FX, "fx");
await vers("vie");
const N_LIFE = scene.children.length;
// ---- life in the town: rats wander the paving, stop to sniff, and run off from a walker within 4 m or a cat within 3 m; cats stroll, sit or lie down a while looking round, and chase a rat within 6 m (4 s at most, then rest);
// both never into the canal or the god's bed, a house, onto a bridge or steps, nor through anything standing. Magpies hop and peck, take off from a walker within 5 m, a cat within 3 m or of themselves, wheel over the roofs and settle
// elsewhere: the paving, a roof, a lamp. Two flocks of pigeons peck, one round the square, one in the streets, all up at once when one is scared, circles it and comes down together. Butterflies flutter over the flower beds.
// In the territories, each beast on its own terrace: scorpions in the desert, facing a walker within 3.5 m claws open and sting up, vultures circling high over it; stoats bounding over the cold's snow, rearing to look round,
// a colony of penguins that fly round its frozen lake; marmots in the mountain, up on their hind legs on the watch, golden eagles wheeling high; squirrels in the countryside's woods, moles popping out of their hills, robins flitting about
const land = (x, z, zone, y) => { const c = cellAt(x, z); return c?.zone === zone && walkable(c) && !WADE.has(c.type) && !["bridge", "stairs", "passage"].includes(c.type) && x > X0 + 2 && x < X1 - 2 && z > Z0 + 2 && z < Z1 - 2 && Math.abs(floor(x, z) - y) < 0.5 && !under(x, z).some((b) => b.y > y + 0.1) && !(sturdy.get(bin(x, z)) ?? []).some(([px, , pz, r]) => (px - x) ** 2 + (pz - z) ** 2 < (r * 0.6 + 0.2) ** 2); }; // on its terrace, out of the water, off the steps and anything standing, round the trunks and rocks
const paving = (x, z) => x * x + z * z > 81 && land(x, z, "centre", 0); // off the god's bed too, 9 m round the middle
const on = (zone, types) => (c) => types.includes(c.type) && land(c.x, c.z, zone, floor(c.x, c.z));
const spots = (n, gap, salt, keep = (c) => ["pave", "market"].includes(c.type) && paving(c.x, c.z), zone = "centre") => (built[zone] ? cells.filter((c) => c.zone === zone && keep(c)).sort((p, q) => hash(p.i, p.j + salt) - hash(q.i, q.j + salt))
  .reduce((list, c) => (list.length < n && !list.some((r) => Math.hypot(r.x - c.x, r.z - c.z) < gap) && !pads.some((p) => Math.hypot(p.x - c.x, p.z - c.z) < 4) ? [...list, c] : list), []) : []);
const beast = (make, zone = "centre") => (c, k) => { const y = floor(c.x, c.z), b = { ...make(k), x: c.x, z: c.z, h: hash(c.i, c.j + 141) * 6.28, v: 0, state: "pause", t: 1, step: 0, turn: 0, hunt: 0, sit: 0, lie: 0, rear: 0, guard: 0, ok: zone === "centre" ? paving : (x, z) => land(x, z, zone, y) }; scene.add(b.g); return b; };
const rats = spots(32, 5, 140).map(beast(kit.rat)), cats = spots(12, 10, 150).map(beast(kit.cat));
const near = (b, list, r) => list.find((o) => Math.hypot(o.x - b.x, o.z - b.z) < r);
const roam = (b, dt, pace, threat, prey) => { // pace: walk, run, the pause's [shortest, longest]
  b.t -= dt;
  if (threat) Object.assign(b, b.state === "flee" ? { t: 1.5 } : { state: "flee", t: 1.5, h: Math.atan2(b.x - threat.x, b.z - threat.z) }); // straight away, then round what is in the way
  else if (prey) Object.assign(b, { state: "chase", t: 0.5, h: Math.atan2(prey.x - b.x, prey.z - b.z) });
  else if (b.t <= 0) Object.assign(b, b.state === "walk" ? { state: "pause", t: pace[2] + Math.random() * (pace[3] - pace[2]) } : { state: "walk", t: 2 + Math.random() * 4, turn: (Math.random() - 0.5) * 1.5 });
  if (b.state === "walk") b.h += b.turn * dt;
  b.v += ({ walk: pace[0], flee: pace[1], chase: pace[1], pause: 0 }[b.state] - b.v) * Math.min(1, dt * 8);
  const x = b.x + Math.sin(b.h) * b.v * dt, z = b.z + Math.cos(b.h) * b.v * dt;
  if (b.ok(x, z) && b.ok(x + Math.sin(b.h) * 0.4, z + Math.cos(b.h) * 0.4)) Object.assign(b, { x, z });
  else if (b.v > 0.05) { // a wall or the canal's edge ahead: the nearest free way round, fleeing the one leading farthest from the threat
    const s = Math.random() < 0.5 ? -1 : 1, free = [0.6, -0.6, 1.2, -1.2, 1.8, -1.8, 2.4, -2.4, Math.PI].map((o) => b.h + s * o).filter((h) => b.ok(b.x + Math.sin(h) * 0.5, b.z + Math.cos(h) * 0.5)), off = (h) => Math.hypot(b.x + Math.sin(h) - threat.x, b.z + Math.cos(h) - threat.z);
    if (free.length) b.h = threat ? free.reduce((p, q) => (off(q) > off(p) ? q : p)) : free[0];
  }
  b.step += b.v * dt * 14;
  b.g.position.set(b.x, b.gy != null ? (b.gy = groundAt(b.x, b.z, b.gy)) : floor(b.x, b.z), b.z); // a bot on stairs and roofs, the others on the ground
  b.g.rotation.y = b.h;
  return Math.min(1, b.v); // the gait
};
// the birds: where they settle (the paving, the middle of a flat roof, a lamp's top), their flight between them
const LAMP = 4.32, ground = spots(120, 3, 170).map((c) => ({ x: c.x, y: 0, z: c.z })), square = ground.filter((p) => Math.hypot(p.x, p.z) < 26);
const roofs = parts.solids.filter((b) => cellAt((b.x0 + b.x1) / 2, (b.z0 + b.z1) / 2)?.zone === "centre" && b.y > 4 && b.y < 15 && (b.x1 - b.x0) * (b.z1 - b.z0) > 9 && !b.y0).map((b) => ({ x: (b.x0 + b.x1) / 2, y: Math.max(...under((b.x0 + b.x1) / 2, (b.z0 + b.z1) / 2).map((s) => s.y)), z: (b.z0 + b.z1) / 2 }));
const lamps = parts.props.filter(([kind, x, y, z]) => kind === "lamp" && cellAt(x, z)?.zone === "centre").map(([, x, y, z, s = 1]) => ({ x, y: y + LAMP * s, z }));
const perches = [...ground, ...roofs.filter((_, k) => k % 3 === 0), ...lamps];
const birds = (kind, n, at, o) => at.slice(0, n).map((p, k) => { const m = { ...(kind === "penguin" ? kit.penguin() : kit.bird(kind)), x: p.x, z: p.z, y: p.y, py: p.y, h: hash(k, 161) * 6.28, state: "ground", t: 3 + k * 2, hop: 0, flap: k, tx: 0, ty: 0, tz: 0, tilt: 0, box: [-45, -45, 45, 45], alt: [16, 6], reach: 30, trip: [15, 15], ok: paving, ...o }; scene.add(m.g); return m; }); // alt: its cruise over the ground, lowest and spread; trip: a flight's length, shortest and spread
const magpies = birds("magpie", 24, ground.slice(40)), streets = ground.filter((p) => !square.includes(p));
const flocks = [square, streets].map((where, k) => { // two flocks of pigeons, one on the square, one in the streets, each gathered round its first spot
  const round = (p) => Array.from({ length: 40 }, (_, n) => ({ x: p.x + Math.cos(n * 2.4) * (0.6 + n * 0.12), y: 0, z: p.z + Math.sin(n * 2.4) * (0.6 + n * 0.12) })).filter((q) => paving(q.x, q.z));
  const list = birds("pigeon", 20, where.map(round).reduce((a, b) => (b.length > a.length ? b : a), [])); // round the roomiest spot
  return { list, where, x: list[0]?.x ?? 0, z: list[0]?.z ?? 0, t: -20 * k, up: false }; // the second off 20 s after the first
}), pigeons = flocks.flatMap((f) => f.list);
const aloft = (m, h, t, around) => { const c = around ?? m, r = around ? 10 + Math.random() * 5 : m.reach, a = around ? Math.random() * 6.28 : h, [x0, z0, x1, z1] = m.box, tx = Math.max(x0, Math.min(x1, c.x + Math.sin(a) * r)), tz = Math.max(z0, Math.min(z1, c.z + Math.cos(a) * r)); return Object.assign(m, { state: "fly", t, h: m.state === "fly" ? m.h : h, tx, tz, ty: floor(tx, tz) + m.alt[0] + Math.random() * m.alt[1] }); };
const settle = (m, p) => Object.assign(m, { state: "land", tx: p.x, tz: p.z, py: p.y });
const wing = (m, dt, arrive) => { // toward (tx, ty, tz) or down onto its perch; steep up and down, the roofs (14 m at most) cleared at cruise
  const dx = m.tx - m.x, dz = m.tz - m.z, d = Math.hypot(dx, dz), want = Math.atan2(dx, dz), turn = Math.max(-3 * dt, Math.min(3 * dt, Math.atan2(Math.sin(want - m.h), Math.cos(want - m.h))));
  if (m.state === "fly" && d < 4) arrive();
  const low = Math.max(floor(m.x, m.z), m.state === "land" ? m.py : 0), speed = m.state === "land" ? Math.min(7, 1 + d) : m.y - low < 12 ? 3 : 7, goal = m.state === "land" ? m.py + Math.max(0, Math.min(m.y - m.py, d * 2)) : Math.max(m.ty, floor(m.x, m.z) + 3), vy = Math.max(-6, Math.min(6, (goal - m.y) / Math.max(dt, 1e-3)));
  m.h += turn;
  m.x += Math.sin(m.h) * speed * dt;
  m.z += Math.cos(m.h) * speed * dt;
  m.y += vy * dt;
  if (m.state === "land" && d < 0.6 && m.y - m.py < 0.1) Object.assign(m, { state: "ground", t: 6 + Math.random() * 10, y: m.py });
  const beat = vy > 0.5 || m.state === "land" || Math.sin(m.flap * 0.7) > 0; // flapping up and in to land, else by turns flapping and gliding
  m.g.rotation.set(-Math.atan2(vy, speed) * 0.6, m.h, (-turn / Math.max(dt, 1e-3)) * 0.25);
  m.wings.forEach((w, k) => { w.scale.x = 1; w.rotation.z = (k ? 1 : -1) * (beat ? Math.sin(m.flap * 18) * 0.8 : 0.08); });
};
const low = (m) => m.py - floor(m.x, m.z) < 0.1; // on the ground, not up on a roof or a lamp
const peck = (m, dt, stride) => { // on its perch: a hop now and then (on the ground only, on its level), a peck between hops, wings folded
  const x = m.x + Math.sin(m.h) * 0.3, z = m.z + Math.cos(m.h) * 0.3;
  if (m.hop > 0) { m.hop -= dt; if (low(m) && m.ok(x, z) && Math.abs(floor(x, z) - m.py) < 0.1) { m.x += Math.sin(m.h) * stride * dt; m.z += Math.cos(m.h) * stride * dt; } }
  else if (Math.random() < dt * 0.8) Object.assign(m, { hop: 0.25, h: m.h + (Math.random() - 0.5) * 2 });
  m.y = m.py + (m.hop > 0 ? Math.sin((m.hop / 0.25) * Math.PI) * 0.06 : 0);
  m.g.rotation.set(m.hop > 0 ? 0 : Math.max(0, Math.sin(m.flap * 2.5)) ** 6 * (low(m) ? 0.7 : 0.2), m.h, 0);
  m.wings.forEach((w, k) => { w.scale.x = 0.4; w.rotation.z = (k ? -1 : 1) * 0.5; });
};
const scared = (m, walker, r) => (walker && Math.hypot(me.x - m.x, me.y - m.y, me.z - m.z) < r && me) || (low(m) && near(m, cats, 3)); // the walker even on a roof; a cat only on the ground
const flutter = [...spots(48, 3, 180, (c) => groundOf(c.x, c.z) === "earth"), ...spots(40, 5, 290, on("campagne", ["ground"]), "campagne"), ...spots(24, 6, 300, on("montagne", ["ground"]), "montagne")].map((c, k) => { const b = { ...kit.butterfly(k), x: c.x, z: c.z, k }; scene.add(b.g); return b; });
const perching = (list, perches, fear, range, dt, walker) => { for (const m of list) { // on its perch, off when scared or of itself, on to another perch within range
  m.t -= dt;
  m.flap += dt;
  if (m.state === "ground") { const s = scared(m, walker, fear); if (s) sons.joue("envol", m.g.position, { ecart: 0.3 }); if (s || m.t <= 0) aloft(m, s ? Math.atan2(m.x - s.x, m.z - s.z) : m.h, m.trip[0] + Math.random() * m.trip[1]); else peck(m, dt, 0.8); }
  else wing(m, dt, () => { const close = perches.filter((p) => Math.hypot(p.x - m.x, p.z - m.z) < range); return m.t > 0 ? aloft(m, m.h + (Math.random() - 0.5) * 3, m.t) : settle(m, (close.length ? close : perches)[Math.floor(Math.random() * (close.length || perches.length))]); });
  m.g.position.set(m.x, m.y, m.z);
} };
const flocking = (list, f, where, dt, walker) => { // all up at once when one is scared, or of themselves every 40 s or so, round and round, down together round another spot
  if (!list.length || !where.length) return; // its zone not built
  f.t -= dt;
  let alarm = null;
  if (!f.up) for (const m of list) if (m.state === "ground") alarm ||= scared(m, walker, 4);
  if (alarm || (!f.up && f.t < -40)) { if (alarm) sons.joue("envol", { x: f.x, y: 0.5, z: f.z }); f.up = true; f.t = 8 + Math.random() * 6; for (const m of list) aloft(m, alarm ? Math.atan2(m.x - alarm.x, m.z - alarm.z) : m.h, f.t, f); }
  if (f.up && f.t <= 0) {
    const p = where[Math.floor(Math.random() * where.length)];
    Object.assign(f, { up: false, x: p.x, z: p.z });
    for (const m of list) { const a = Math.random() * 6.28, r = Math.random() * 3, x = p.x + Math.cos(a) * r, z = p.z + Math.sin(a) * r; settle(m, m.ok(x, z) && Math.abs(floor(x, z) - p.y) < 0.1 ? { x, y: p.y, z } : p); }
  }
  for (const m of list) {
    m.t = 99; // the flock decides when to fly
    m.flap += dt;
    if (m.state === "ground") peck(m, dt, 0.5);
    else wing(m, dt, () => aloft(m, m.h, 99, f));
    m.g.position.set(m.x, m.y, m.z);
  }
};
// the territories' beasts, each kept to its own zone and terrace
const perch = (c) => ({ x: c.x, y: floor(c.x, c.z), z: c.z }), flier = (zone) => ({ ok: (x, z) => land(x, z, zone, floor(x, z)), box: cells.reduce((b, c) => (c.zone === zone && walkable(c) && c.x > X0 && c.x < X1 && c.z > Z0 && c.z < Z1 ? [Math.min(b[0], c.x + 10), Math.min(b[1], c.z + 10), Math.max(b[2], c.x - 10), Math.max(b[3], c.z - 10)] : b), [1e3, 1e3, -1e3, -1e3]) }); // shortcut: the zone's bounding box, a flier may stray over a corner of the next one before it settles back
const scorpions = spots(24, 10, 210, on("desert", ["ground", "earth"]), "desert").map(beast(kit.scorpion, "desert"));
const stoats = spots(20, 10, 220, on("froid", ["ground", "snowhigh"]), "froid").map(beast(() => kit.runner("stoat"), "froid"));
const marmots = spots(24, 8, 230, on("montagne", ["ground", "rockm"]), "montagne").map(beast(() => kit.runner("marmot"), "montagne"));
const squirrels = spots(24, 5, 240, on("campagne", ["wood"]), "campagne").map(beast(() => kit.runner("squirrel"), "campagne"));
const moles = spots(20, 6, 250, on("campagne", ["ground"]), "campagne").map((c, k) => { const b = { ...kit.mole(), x: c.x, z: c.z, up: 0, out: false, t: 2 + k * 1.5 }; b.g.position.set(c.x, floor(c.x, c.z), c.z); b.g.rotation.y = hash(c.i, c.j + 251) * 6.28; scene.add(b.g); return b; });
const glade = spots(120, 3, 260, on("campagne", ["ground", "wood", "path"]), "campagne").map(perch), robins = birds("robin", 32, glade, { ...flier("campagne"), alt: [5, 3], reach: 15, trip: [3, 5] });
const LAKE = [-55, -134], shore = spots(24, 3, 270, (c) => Math.hypot(c.x - LAKE[0], c.z - LAKE[1]) < 30 && on("froid", ["ground", "snowhigh"])(c), "froid").map(perch); // round the frozen lake
const penguins = birds("penguin", 32, shore.slice(0, 1).flatMap((p) => Array.from({ length: 48 }, (_, k) => ({ x: p.x + Math.cos(k * 2.4) * (0.7 + k * 0.2), y: p.y, z: p.z + Math.sin(k * 2.4) * (0.7 + k * 0.2) }))).filter((p) => land(p.x, p.z, "froid", p.y)), { ...flier("froid"), alt: [8, 5] }), colony = { x: shore[0]?.x ?? 0, z: shore[0]?.z ?? 0, t: 0, up: false };
const soar = (kind, n, zone, alt, speed, q) => { // round a thermal that drifts slowly from cell to cell over the territory; q: which of four, set apart at the start
  const sky = cells.filter((c) => c.zone === zone && walkable(c) && c.x > X0 + 30 && c.x < X1 - 30 && c.z > Z0 + 30 && c.z < Z1 - 30 && Math.max(Math.abs(c.x), Math.abs(c.z)) < 130), go = sky[Math.floor((sky.length * (2 * q + 1)) / 8)];
  return { sky, speed, x: go?.x, z: go?.z, tx: go?.x, tz: go?.z, list: built[zone] && go ? Array.from({ length: n }, (_, k) => { const m = { ...kit.bird(kind), a: k * 2.1, r: 14 + hash(k, 171) * 12, y: alt + k * 2.5, k }; scene.add(m.g); return m; }) : [] };
};
const vultures = [0, 1, 2, 3].map((q) => soar("vulture", 3, "desert", 38 + q * 3, 6, q)), eagles = [0, 1, 2, 3].map((q) => soar("eagle", 2, "montagne", 42 + q * 3, 9, q)); // over the ruined tower's 34 m, the mountain's crags
// the water's: fish just under the surface, their backs and fins breaking it, diving and coming up again, a leap now and then, off from a walker within 3 m (koi in the town's canal, carp in the pond, trout in the streams and torrents);
// dragonflies darting and hovering over the still water; bees round the countryside's flowers. Leaves fallen round the leafy trees, the wind stirring them (kit.litter)
const surface = (c) => (c.zone === "centre" ? -0.8 : c.level * STOREY - 0.9); // the town canal's water plane; the territories' under their banks
const swim = (kind, n, gap, salt, zone, types) => spots(n, gap, salt, (c) => types.includes(c.type), zone).map((c, k) => {
  const b = { ...beast(() => kit.fish(kind), zone)(c, k), y: surface(c), k, leap: 0, ok: (x, z) => { const w = cellAt(x, z); return w?.zone === zone && types.includes(w.type) && w.level === c.level; } };
  b.g.rotation.order = "YXZ";
  if (kind === "carp") b.g.scale.setScalar(1.5); // the pond's old carp, big enough to be seen from the bank
  return b;
});
const fishes = [...swim("koi", 24, 4, 280, "centre", ["canal"]), ...swim("carp", 24, 3, 281, "campagne", ["pond"]), ...swim("trout", 12, 4, 282, "campagne", ["shallow", "torrent"]), ...swim("trout", 20, 4, 283, "montagne", ["torrent", "shallow"])];
const hover = (n, gap, salt, zone, types) => spots(n, gap, salt, (c) => types.includes(c.type), zone).map((c, k) => { const d = { ...kit.dragonfly(), hx: c.x, hz: c.z, y0: surface(c), x: c.x, y: surface(c) + 0.8, z: c.z, tx: c.x, ty: surface(c) + 0.8, tz: c.z, t: k * 0.3, k }; d.g.scale.setScalar(1.6); scene.add(d.g); return d; }); // a little larger than life, to be seen
const darters = [...hover(16, 4, 284, "centre", ["canal"]), ...hover(24, 3, 285, "campagne", ["pond", "shallow"]), ...hover(16, 3, 286, "montagne", ["shallow"])];
const beds = parts.props.filter(([kind, x, , z]) => kind === "flowers" && cellAt(x, z)?.zone === "campagne").reduce((list, [, x, y, z]) => (list.length < 32 && !list.some((p) => Math.hypot(p.x - x, p.z - z) < 6) ? [...list, { x, y, z }] : list), []);
const bees = beds.flatMap((p, f) => [0, 1, 2].map((k) => { const b = { ...kit.bee(), ...p, k: f * 3 + k }; b.g.scale.setScalar(1.5); scene.add(b.g); return b; }));
const FALL = { tree: ["#8A8A30", "#C8A040", "#6E7A2E", "#A86A34"], birch: ["#C8C048", "#E0B040", "#9AB848"], bulbtree: ["#F4CAD6", "#E8A0B8", "#F8E0E8"] }; // the leaves' colours under each, the bulb tree's its petals
const fallen = parts.props.filter(([kind]) => FALL[kind]).flatMap(([kind, x, y, z, s = 1], t) => Array.from({ length: 28 }, (_, n) => n).flatMap((n) => {
  const a = hash(t, n + 300) * 6.28, d = 0.6 + hash(n, t + 301) * 3.4 * s, lx = x + Math.cos(a) * d, lz = z + Math.sin(a) * d, sd = hash(t + n, 302), r = 0.3 + sd * 0.5, zone = cellAt(lx, lz)?.zone; // its eddy (kit.litter) as far as 2r away
  return land(lx, lz, zone, y) && land(lx - 2 * r * Math.cos(sd * 40), lz - 2 * r * Math.sin(sd * 40), zone, y) ? [[lx, floor(lx, lz), lz, FALL[kind][n % FALL[kind].length], sd]] : [];
}));
if (fallen.length) kit.litter(scene, fallen);
filed(N_LIFE, "vie");
let clock = 0;
kit.ticks.push((dt) => {
  const walker = !flight && !me.fly && me;
  clock += dt;
  for (const r of rats) {
    if (!r.g.visible) continue; // out of sight, it waits where it is
    const gait = roam(r, dt, [1.1, 4.5, 1, 3], (walker && near(r, [me], 4)) || near(r, cats, 3));
    r.g.position.y += Math.abs(Math.sin(r.step)) * 0.015 * gait;
    r.feet.forEach((f, k) => (f.position.z = (k < 2 ? 0.12 : -0.12) + Math.sin(r.step + (k === 0 || k === 3 ? 0 : Math.PI)) * 0.04 * gait)); // diagonal pairs together
    r.head.rotation.x = r.state === "pause" ? 0.1 + Math.sin(r.t * 18) * 0.1 : 0; // nose down, sniffing
    r.tail.rotation.y = Math.sin(r.step * 0.5 + r.t * 3) * (r.state === "flee" ? 0.15 : 0.4);
  }
  for (const c of cats) {
    if (!c.g.visible) continue;
    c.hunt = c.state === "chase" ? c.hunt + dt : Math.max(0, c.hunt - dt * 0.4); // after 4 s of chasing it gives up for 10 s
    const gait = roam(c, dt, [0.8, 4, 5, 14], null, c.hunt < 4 && (c.state === "chase" || c.hunt === 0) && near(c, rats, 6));
    c.pose = c.state !== "pause" ? null : c.pose ?? (Math.random() < 0.5 ? "sit" : "lie");
    c.sit += ((c.pose === "sit") - c.sit) * Math.min(1, dt * 3);
    c.lie += ((c.pose === "lie") - c.lie) * Math.min(1, dt * 3);
    c.step -= c.v * dt * 6; // a cat's longer stride
    c.torso.position.y = 0.26 - 0.12 * c.sit - 0.17 * c.lie; // the hips drop
    c.torso.rotation.x = -0.7 * c.sit; // sitting up on them
    c.legs.forEach((l, k) => {
      const fore = k < 2;
      l.rotation.x = Math.sin(c.step + (k === 0 || k === 3 ? 0 : Math.PI)) * 0.5 * gait + (fore ? 0.7 * c.sit - 1.4 * c.lie : 1.4 * c.lie); // lying, forepaws out in front, hind paws tucked back
      l.scale.y = 1 + (fore ? 0.55 : -0.5) * c.sit - 0.4 * c.lie; // sitting, straight forelegs, folded haunches
      if (!fore) l.position.y = c.torso.position.y;
    });
    c.head.rotation.set(0.5 * c.sit + 0.15 * c.lie, c.state === "pause" ? Math.sin(c.t * 0.8) * 0.6 : 0, 0); // it looks round
    c.tail.rotation.set(-0.6 * c.sit - 1.3 * c.lie, 0, Math.sin(c.step * 0.3 + c.t * 1.5) * (c.state === "chase" ? 0.1 : 0.3)); // laid down along the ground at rest
  }
  perching(magpies, perches, 5, Infinity, dt, walker);
  perching(robins, glade, 4, 40, dt, walker);
  for (const f of flocks) flocking(f.list, f, f.where, dt, walker);
  flocking(penguins, colony, shore, dt, walker);
  for (const m of penguins) { // upright on the ice, flat in the air; the flippers hung along the sides on the ground, beating in flight; a waddle as it steps
    if (!m.g.visible) continue;
    const air = m.state !== "ground";
    m.tilt += (air - m.tilt) * Math.min(1, dt * 4);
    m.body.rotation.x = 1.4 * m.tilt;
    if (!air) m.g.rotation.z = Math.sin(m.flap * 12) * 0.15 * (m.hop > 0);
    m.wings.forEach((w, k) => { w.position.set((k ? 1 : -1) * 0.12, 0.44 - 0.18 * m.tilt, 0.1 * m.tilt); if (!air) { w.scale.x = 1; w.rotation.z = (k ? -1 : 1) * (1.3 - Math.sin(m.flap * 3) ** 8 * 0.6); } }); // a flap of the flippers now and then
  }
  for (const s of scorpions) {
    if (!s.g.visible) continue;
    const foe = walker && near(s, [me], 3.5);
    if (foe) Object.assign(s, { state: "pause", t: 1, h: Math.atan2(me.x - s.x, me.z - s.z) }); // it stands its ground and faces the walker
    s.guard += (!!foe - s.guard) * Math.min(1, dt * 5);
    const gait = roam(s, dt, [0.5, 1.5, 2, 6]);
    s.legs.forEach((l, k) => (l.rotation.y = Math.sin(s.step * 1.5 + (k % 2) * Math.PI + (k >> 1) * 1.2) * 0.35 * gait));
    s.claws.forEach((c, k) => (c.rotation.y = (k ? 1 : -1) * 0.5 * s.guard)); // claws open
    s.tail.rotation.x = s.guard * (0.35 + Math.sin(clock * 25) * 0.04); // the sting up over the head, quivering
  }
  for (const [list, pace, fear, watch, bound] of [[stoats, [1.6, 6, 1, 4], 6, 0.5, true], [marmots, [0.7, 3.5, 3, 8], 8, 0.7, false], [squirrels, [1.3, 5, 1, 4], 5, 0.6, true]]) for (const b of list) { // the stoat and squirrel bound, the marmot waddles; at rest they often rear on their hind legs to look round
    if (!b.g.visible) continue;
    const gait = roam(b, dt, pace, walker && near(b, [me], fear));
    b.pose = b.state !== "pause" ? null : b.pose ?? Math.random() < watch;
    b.rear += (!!b.pose - b.rear) * Math.min(1, dt * 4);
    b.step -= b.v * dt * 4; // a longer stride than a rat's
    if (bound) b.g.position.y += Math.max(0, Math.sin(b.step)) * 0.06 * gait;
    b.torso.rotation.x = -1.1 * b.rear + (bound ? Math.sin(b.step) * 0.15 * gait : 0);
    b.legs.forEach((l, k) => (l.rotation.x = Math.sin(b.step + (bound ? (k < 2 ? 0 : Math.PI) : k === 0 || k === 3 ? 0 : Math.PI)) * 0.7 * gait + (k < 2 ? 0.8 * b.rear : 0))); // up, the forepaws held to the chest
    b.head.rotation.set(1 * b.rear, b.state === "pause" ? Math.sin(b.t * 0.9) * 0.6 : 0, 0);
    b.tail.rotation.set(1 * b.rear, 0, Math.sin(b.step * 0.5 + b.t * 2) * 0.25); // laid back along the ground when up
  }
  for (const b of moles) { // up out of its hill a while, looking round; back down at once from a walker within 5 m
    if (!b.g.visible) continue;
    b.t -= dt;
    if (walker && Math.hypot(me.x - b.x, me.z - b.z) < 5) Object.assign(b, { out: false, t: 3 });
    else if (b.t <= 0) Object.assign(b, { out: !b.out, t: b.out ? 6 + Math.random() * 8 : 3 + Math.random() * 4 });
    b.up += (b.out - b.up) * Math.min(1, dt * (b.out ? 3 : 12));
    b.mole.position.y = -0.1 + 0.38 * b.up;
    b.mole.rotation.set(-0.2, Math.sin(clock * 0.9 + b.x) * 0.7, 0);
  }
  for (const s of [...vultures, ...eagles]) { // round a thermal drifting slowly over the territory, banked into the turn, wings held out in a V; a few beats now and then
    if (!s.list.length) continue;
    const d = Math.hypot(s.tx - s.x, s.tz - s.z);
    if (d < 2) { const c = s.sky[Math.floor(Math.random() * s.sky.length)]; Object.assign(s, { tx: c.x, tz: c.z }); }
    else { s.x += ((s.tx - s.x) / d) * dt * 1.5; s.z += ((s.tz - s.z) / d) * dt * 1.5; }
    for (const m of s.list) {
      m.a += (dt * s.speed) / m.r;
      m.g.position.set(s.x + Math.sin(m.a) * m.r, m.y + Math.sin(m.a * 0.7) * 1.5, s.z + Math.cos(m.a) * m.r);
      m.g.rotation.set(0, m.a + Math.PI / 2, -0.35);
      const beat = Math.sin(clock * 0.4 + m.k * 2) > 0.92;
      m.wings.forEach((w, k) => (w.rotation.z = (k ? 1 : -1) * (beat ? Math.sin(clock * 7) * 0.5 : 0.12)));
    }
  }
  for (const f of fishes) { // swimming like a beast on the ground, its water for its ground; the tail beats faster the faster it goes
    if (!f.g.visible) continue;
    const gait = roam(f, dt, [0.5, 3, 1, 4], walker && Math.hypot(me.x - f.x, me.z - f.z) < 3 && me);
    if (f.leap <= 0 && f.state === "walk" && Math.random() < dt * 0.05) f.leap = 1;
    f.leap = Math.max(0, f.leap - dt * 1.2);
    const u = 1 - f.leap, up = f.leap > 0 ? Math.sin(u * Math.PI) * 0.7 : -0.06 - 0.5 * Math.max(0, Math.sin(clock * 0.35 + f.k * 2.3)); // out in an arc, or the back at the surface by turns with a dive
    f.g.position.y = f.y + up;
    f.g.rotation.x = f.leap > 0 ? -Math.cos(u * Math.PI) * 0.8 : 0;
    f.tail.rotation.y = Math.sin(clock * (5 + gait * 10) + f.k) * (0.3 + gait * 0.2);
  }
  for (const d of darters) { // a dart to a point near its home over the water, a hover there, its four wings a blur; off at once from a walker within 2 m
    if (!d.g.visible) continue;
    d.t -= dt;
    if (d.t <= 0 || (walker && Math.hypot(me.x - d.x, me.z - d.z) < 2)) { const a = Math.random() * 6.28, r = Math.random() * 3; Object.assign(d, { t: 0.8 + Math.random() * 2.5, tx: d.hx + Math.cos(a) * r, tz: d.hz + Math.sin(a) * r, ty: d.y0 + 0.4 + Math.random() * 0.9 }); }
    const dx = d.tx - d.x, dz = d.tz - d.z;
    if (Math.hypot(dx, dz) > 0.05) d.g.rotation.y = Math.atan2(dx, dz);
    d.x += dx * Math.min(1, dt * 4); d.y += (d.ty - d.y) * Math.min(1, dt * 4); d.z += dz * Math.min(1, dt * 4);
    d.g.position.set(d.x, d.y + Math.sin(clock * 3 + d.k) * 0.03, d.z);
    d.wings.forEach((w, k) => (w.rotation.z = Math.sin(clock * 70 + k * 1.6) * 0.5));
  }
  for (const b of bees) { // quick loops in and out of the flowers
    if (!b.g.visible) continue;
    const t = clock * 1.4 + b.k * 2.1, x = b.x + Math.sin(t) * 0.7 + Math.sin(t * 3.7) * 0.2, z = b.z + Math.sin(t * 1.3 + 2) * 0.7, y = b.y + 0.45 + Math.sin(t * 4.3) * 0.15;
    b.g.rotation.y = Math.atan2(x - b.g.position.x, z - b.g.position.z);
    b.g.position.set(x, y, z);
    b.wings.forEach((w, k) => (w.rotation.z = (k ? 1 : -1) * Math.sin(clock * 80) * 0.6));
  }
  for (const b of flutter) { // a loop round its bed, rising and dipping, its wings beating
    if (!b.g.visible) continue;
    const t = clock * 0.6 + b.k * 1.7, x = b.x + Math.sin(t) * 1.8 + Math.sin(t * 2.3) * 0.4, z = b.z + Math.sin(t * 0.8 + 1) * 1.6, y = floor(b.x, b.z) + 0.9 + Math.sin(t * 3.1) * 0.35;
    b.g.rotation.y = Math.atan2(x - b.g.position.x, z - b.g.position.z);
    b.g.position.set(x, y, z);
    b.wings.forEach((w, k) => (w.rotation.z = (k ? 1 : -1) * (0.2 + Math.sin(clock * 22 + b.k) * 0.9)));
  }
});
Object.assign(window, { rats, cats, magpies, pigeons, flutter, perches, scorpions, vultures, stoats, penguins, marmots, eagles, squirrels, moles, robins, fishes, darters, bees, fallen });
// the folk of the territories: each species walks its home, one of each (names are fixed, so one body per species), stopping to face a walker within 6 m
const staged = []; // the startup's measure: heroes standing in for the worst case, drawn like the folk, out of every other loop
const folk = Object.entries(HOMES).flatMap(([home, [zone, types]], j) => { const two = SPECIES.filter((s) => s.card.home === home); return spots(2, 15, 400 + j * 10, on(zone, types), zone).map((c, k) => beast(() => Object.assign(build(two[k]), { u: k * 1.3 }), zone)(c, k)); }); // all 8 built once; a game keeps only its bots (lancer)
const everyone = [...folk];
// ---- the bots: each walker of the folk fights whoever comes within 35 m on its own ground (another walker of its territory, or the embodied walker): it closes in past 14 m,
// backs off under 7 m, circles in between facing its foe, and throws its weapon slower and less true than a player, by its level (niveaux.js: Difficile ×1.6 the reload, a 0.15 rad spread).
// Low on life (under 35 %) it runs for the nearest heart of its ground.
const BOT = { far: 14, near: 7, low: 0.35, ...NIVEAUX[niveauLu(asked)] }; window.BOT = BOT; // window: for the balance duels. The level (niveaux.js): from the room, else this browser's last; changed live from the start box, out of a room
const foesOf = (b) => b.duel ? (b.duel.foe.dead ? [] : [{ who: b.duel.foe, x: b.duel.foe.x, z: b.duel.foe.z, y: b.duel.foe.g.position.y, height: b.duel.foe.height }]) : [...(body && !body.dead && !me.fly && !shield.on ? [{ who: body, x: me.x, z: me.z, y: me.eye - EYE, height: body.height }] : []), ...folk.filter((o) => o !== b && !o.dead && o.g.parent && !o.g.userData.cache).map((o) => ({ who: o, x: o.x, z: o.z, y: o.g.position.y, height: o.height }))].filter((o) => !mates(o.who, b) && (!boon(o.who, "camo") || Math.hypot(o.x - b.x, o.z - b.z) < CAMO)); // a camouflaged one only seen close, a teammate never a foe
// a bot walks the whole world by the walker's own rule (can, groundAt: stairs, ramps, roofs, any drop down), never into lava, void or falls, and up by the jumpers. Its way is found over the 2 m cells,
// half a cell at a time, A* (cost 1 a step, by buckets); a node is a cell at a height, for a body that tall, its ways kept once found (the world stands still)
const padOf = new Map(pads.map((p) => [cellAt(p.x, p.z), p])), nodes = new Map();
const node = (c, y, tall) => { const k = `${tall},${c.i},${c.j},${Math.round(y * 2)}`; return nodes.get(k) ?? nodes.set(k, { c, x: c.x, z: c.z, y, next: null }).get(k); };
const ways = (n, tall) => (n.next ??= [
  ...[[1, 0], [-1, 0], [0, 1], [0, -1]].flatMap(([dx, dz]) => {
    const w = { x: n.x, z: n.z, height: tall / 4 }, mx = n.x + dx, mz = n.z + dz, to = cellAt(n.x + dx * 2, n.z + dz * 2);
    if (!to || deep(mx, mz) || deep(to.x, to.z) || !can(mx, mz, n.y, w)) return [];
    const y = groundAt(mx, mz, n.y);
    return can(to.x, to.z, y, w) ? [node(to, groundAt(to.x, to.z, y), tall)] : [];
  }),
  ...[padOf.get(n.c)].filter(Boolean).map((p) => node(cellAt(p.tx, p.tz), groundAt(p.tx, p.tz), tall)),
]);
const route = (b, x, z) => {
  const tall = Math.ceil(b.height * 4), here = cellAt(b.x, b.z), goal = cellAt(x, z);
  if (!goal || !here) return null; // off the map (the debug's arenas): straight at it
  const start = node(here, b.gy, tall);
  const left = (n) => (Math.abs(n.x - goal.x) + Math.abs(n.z - goal.z)) / 2, cost = new Map([[start, 0]]), prev = new Map([[start, null]]), done = new Set(), open = [[start]];
  let end = start, seen = 0, t0 = performance.now(); // out of breath (6000 cells, or 4 ms: one cold search took 20–31 ms, recette 05/12), the way to the nearest it reached; the cells' ways stay found, the next search goes further
  for (let f = 0; f < open.length && end.c !== goal && seen < 6000; f++) for (const n of open[f] ?? []) {
    if (done.has(n)) continue;
    done.add(n);
    if (left(n) < left(end)) end = n;
    if (n.c === goal || ++seen >= 6000 || (!(seen & 63) && performance.now() - t0 > 4 && (seen = 6000))) break;
    for (const m of ways(n, tall)) { const g = cost.get(n) + 1; if (g < (cost.get(m) ?? Infinity)) { cost.set(m, g); prev.set(m, n); (open[Math.round(g + left(m))] ??= []).push(m); } }
  }
  if (end === start) return null;
  const path = [];
  for (let n = end; n; n = prev.get(n)) path.unshift(n);
  return path;
};
for (const b of folk) { b.acted = Math.random() * 8; b.gy = floor(b.x, b.z); b.ok = (x, z) => !deep(x, z) && can(x, z, b.gy, { x: b.x, z: b.z, height: b.height }); }
const poste = (studio) => { for (const b of folk) { const q = studio ? b.post : b.dieu; if (b.dead) continue; Object.assign(b, { x: q.x, z: q.z, gy: floor(q.x, q.z), h: 0 }); b.g.position.set(q.x, b.gy, q.z); b.g.rotation.y = 0; } }; // the dummies to their row in the studio, or before the fountain (the perf scenes, measured there since 01/12; the god lies there since 09/12)
if (DEBUG) { folk.forEach((b, k) => { const x = (k - (folk.length - 1) / 2) * 1.3; let z = 11; while (z < 15 && !can(x, z, floor(x, z), { x, z, height: 1.5 })) z++; b.dieu = { x, z }; b.post = { x: STUDIO.x + x, z: STUDIO.z }; }); poste(true); } // the dummies, 1.3 m apart, facing the walker's start; before the god the market stalls hid the ends
Object.assign(window, { route, cellAt, floor, nodes, struck: (...a) => struck(...a), touch: (...a) => touch(...a), think: (...a) => think(...a), foesOf: (...a) => foesOf(...a), botDo: () => BOT_DO, espion: (f) => (tirEspion = f) }); // for the checks (espion: every blow seen, as the shot test)
const go = (b, p, state, dt) => { // toward p along its way, found again every 1.5 s; straight at it when there is none
  if (!b.was || Math.hypot(b.x - b.was.x, b.z - b.was.z) > 1) b.was = { x: b.x, z: b.z, t: 0 };
  else if ((b.was.t += dt) > 2) b.was = b.path = null; // no headway in 2 s: the way again
  if (!b.path || (b.ret -= dt) < 0) { b.path = route(b, p.x, p.z) ?? []; b.ret = 1.5 + Math.hypot(p.x - b.x, p.z - b.z) / 40; } // far off, the way found less often
  while (b.path?.length > 1 && !padOf.has(b.path[0].c) && Math.hypot(b.path[0].x - b.x, b.path[0].z - b.z) < 0.5) b.path.shift(); // centre to centre, the lines the search walked
  const w = padOf.get(b.path?.[0]?.c) ?? b.path?.[0] ?? p; // onto the pad itself, it throws
  Object.assign(b, { state, t: 0.4, h: Math.atan2(w.x - b.x, w.z - b.z), turn: 0 });
};
const sees = (b, t) => { const y0 = b.g.position.y + b.height * 0.7, y1 = t.y + t.height * 0.55, n = Math.ceil(Math.hypot(t.x - b.x, t.z - b.z) / 0.5); for (let k = 1; k < n; k++) if (blocked(b.x + ((t.x - b.x) * k) / n, y0 + ((y1 - y0) * k) / n, b.z + ((t.z - b.z) * k) / n)) return false; return true; }; // shortcut: a straight line, a lob over a wall is not seen
const hopping = (b) => (b.legPace === 0.45 ? 0.15 + 1.35 * (b.air ?? 0) : 1); // on one leg it only goes forward in the air, by bursts
// a footfall at each swing of the legs (or each hop): the ground under it (snow, sand, rock, grass, paving, a bridge's planks, water, ice), heavier and lower for a big body
const wet = (x, z, y) => WADE.has(cellAt(x, z)?.type) && y < floor(x, z) + 0.5; // in the water only with the feet down in it: a deck over a canal is dry (user 04/12)
const SOL = { froid: "neige", desert: "sable", montagne: "roche", campagne: "herbe", centre: "pave" };
const foule = (b, at, gait) => {
  const cloche = b.legPace === 0.45; // one leg: the footfall as each hop lands, not at the walking beat (user 05/12)
  if (cloche) { const pose = b.airPas > 0 && !b.air; b.airPas = b.air; if (!pose) return; }
  else { const k = Math.floor((b.u * 9) / Math.PI); if (k === b.pas || (gait < 0.3 && !b.landed)) return void (b.pas = k); b.pas = k; }
  const c = cellAt(at.x, at.z), sol = WADE.has(c?.type) ? (wet(at.x, at.z, at.gy ?? at.y ?? 0) ? "eau" : "bois") : c?.type === "bridge" ? "bois" : soilAt(at.x, at.z) === "ice" ? "glace" : SOL[c?.zone] ?? "pave", h = b.height ?? 1.5;
  sons.joue(`pas.${sol}`, b === body ? null : { x: at.x, y: (at.gy ?? at.y ?? 0) + 0.1, z: at.z }, { vol: Math.min(1.4, 0.5 + h * 0.35), hauteur: Math.max(0.7, 1.35 - h * 0.25), ecart: 0, ref: 2 }); // ref 2: the others' steps fade sooner
  if (cloche) sons.joue("pas.cloche", b === body ? null : { x: at.x, y: (at.gy ?? at.y ?? 0) + 0.1, z: at.z }, { force: (b.bond = (b.bond ?? 0) + 1) % 2 ? 0 : 2, hauteur: Math.max(0.75, 1.3 - h * 0.2) * (b.bond % 2 ? 1 : 1.19), ref: 2 }); // bong… bing: variant 2 is the drum a tone up, ×1.19 makes it a fourth; lower for a big body
};
const touchdown = (b) => { if (b.landed && Math.hypot(b.x - me.x, b.z - me.z) < 40) dust(b.x, b.z, 0xb8a888, 6, 0.8); b.landed = false; };
const think = (b, dt) => {
  b.face = null;
  if (b.rush || (b.sort && b.sort.k !== "gonfle" && b.sort.k !== "hypnose")) return Object.assign(b, { state: "pause", t: 0.2 }); // the action moves it, or the spell
  if (b.stun > 0 || b.push) return; // stunned or flung: the stun's own pause
  b.life ??= b.build.life;
  b.reload = (b.reload ?? 1) - dt;
  const dist = (p) => Math.hypot(p.x - b.x, p.z - b.z), steer = (state, h) => Object.assign(b, { state, t: 0.4, h, turn: 0 });
  const cure = b.life < b.build.life * BOT.low && hearts.filter((h) => h.gone <= 0 && dist(h) < 80).sort((p, q) => dist(p) - dist(q))[0];
  if (cure) return go(b, cure, "chase", dt);
  const perk = !(b.boon?.t > 0) && boons.filter((o) => o.gone <= 0 && dist(o) < 18).sort((p, q) => dist(p) - dist(q))[0]; // a boon close by: worth a detour, even in a fight
  if (perk) return go(b, perk, "chase", dt);
  const soul = souls.filter((so) => so.got < 0 && so.b.card.home !== b.card.home && dist(so) < 25).sort((p, q) => dist(p) - dist(q))[0]; // an enemy's essence close by: its points for the taking (a teammate's it does not guard, user 01/12)
  if (soul) return go(b, soul, "chase", dt);
  const all = [...foesOf(b), ...leurres.filter((l) => l.by !== b && !mates(b, l.by) && (!b.duel || l.by === b.duel.foe)).map((l) => ({ who: l, x: l.x, z: l.z, y: l.gy, height: l.height }))].sort((p, q) => dist(p) - dist(q)), t = all[0] && dist(all[0]) < BOT.sight && all[0], goal = quest(b, dist);
  const reach = () => (dist(goal) < goal.r ? Object.assign(b, { state: "pause", t: 0.3 }) : go(b, goal, "chase", dt)); // in the ring it waits for the taking
  if (!t) return goal ? reach() : all[0] && go(b, all[0], "walk", dt); // none near: a monument to take, else off to the nearest foe anywhere (everyone is on the map), walking
  const d = dist(t), to = Math.atan2(t.x - b.x, t.z - b.z);
  if ((b.flip = (b.flip ?? 2) - dt) < 0) { b.flip = 1.5 + Math.random() * 2; b.side = -(b.side ?? 1); }
  if ((b.look = (b.look ?? 0) - dt) < 0) { b.look = 0.25; const s = sees(b, t); if (s && !b.sees) b.reload = Math.max(b.reload, BOT.react); b.sees = s; } // a few looks a second: the line costs; a foe just seen, a beat before the throw
  if (goal?.must) reach(); // the orb to take or to bring home: it goes on, throwing at whoever it sees
  else if (d > BOT.far || !b.sees) go(b, t, "chase", dt);
  else if (b.card.name === "Morse" && b.acted <= 0) go(b, t, "chase", dt); // its Danse reaches 6 m, under the 7 m every bot keeps: it steps in to dance (recette 05/12, B-004)
  else if (d < BOT.near) steer("flee", to + Math.PI);
  else steer("walk", to + ((b.side ?? 1) * Math.PI) / 2); // round its foe, changing side every 1.5 to 3.5 s
  const hyp = b.sort?.k === "hypnose"; // hypnotised: it looks and throws all wrong
  b.face = to + (hyp ? Math.sin(clock * 4) * 1.2 : 0);
  if ((b.acted -= dt) <= 0 && !t.who.leurre && BOT_DO[b.card.name](b, t, d, to) !== false) { b.acted = ACTS[b.card.name] * BOT.act * (1 + Math.random() * 0.5); if (NET) envoie(avecMir(b, { t: "A", k: idx(b.card), fx: r2(Math.sin(to)), fz: r2(Math.cos(to)), c: t.who ? idx(t.who.card) : -1 })); }
  const A2 = ARME2[b.card.name]; // its second weapon, when it sees its foe within reach
  if (A2 && (b.arme2 = (b.arme2 ?? A2.every * Math.random()) - dt) <= 0 && b.sees && d < A2.r && t.who && !t.who.leurre) { b.arme2 = A2.every * BOT.act * (1 + Math.random() * 0.5); tire2(b, t.who, t.x, t.z); }
  if (b.sees && b.reload <= 0 && d < 30 && (b.arms.some((a) => a.parent) || b.shot.mouth)) { b.reload = (BOT.slow * b.shot.every) / b.build.rate / (boon(b, "rafale") ? POWER.rafale : 1); volley(b, t, BOT.off * (hyp ? 8 : 1)); }
};
kit.ticks.push((dt) => {
  for (const b of folk) {
    if (b.dead) { mourn(b, dt); continue; } // even out of sight, or it never comes back
    if (b.net) { pantin(b, dt); continue; } // moved by the network: its owner plays it
    if (!b.g.parent) continue; // a bot fights on out of sight
    if (compte > 0 || film.fin()) { b.g.position.set(b.x, b.gy, b.z); stand(b, b.u, 0); continue; } // the 3 2 1: still at its start; the end's ceremony: still
    if (DEBUG && !b.duel) { b.g.position.set(b.x, b.gy, b.z); stand(b, b.u, 0); continue; } // a dummy: stands still, pushed only by blows; a duellist (6 Équilibre) fights
    if (!b.hop) { const p = pads.find((p) => Math.hypot(b.x - p.x, b.z - p.z) < 1.1 && Math.abs(b.gy - p.y) < 0.3); if (p && p !== b.onPad) b.hop = { x: b.x, z: b.z, y: p.y, to: { x: p.tx, z: p.tz, y: groundAt(p.tx, p.tz) }, t: 0 }; b.onPad = p ?? null; } // a jumper throws a bot as it throws the walker
    if (b.hop) { const H = b.hop, t = Math.min(1, (H.t += dt / 1.1)); Object.assign(b, { x: H.x + (H.to.x - H.x) * t, z: H.z + (H.to.z - H.z) * t }); b.g.position.set(b.x, H.y + (H.to.y - H.y) * t + (Math.max(0, H.to.y - H.y) + 3) * 4 * t * (1 - t), b.z); if (t === 1) { b.gy = H.to.y; b.hop = b.path = null; } continue; }
    think(b, dt);
    const gait = roam(b, dt * (b.pace ?? 1) * (b.sort?.k === "gonfle" ? 0.45 : 1) * (boon(b, "plume") ? POWER.plume : 1) * hopping(b), [2, 5, 2, 6]); // slower on one leg, crawling, or iced; a bot runs at 5 m/s, the walker 7
    if (b.face != null) b.g.rotation.y = b.face; // a bot faces its foe whichever way it moves
    stand(b, (b.u += dt * (b.pace ?? 1)), gait); foule(b, b, gait); // the limbs only where they can be seen, and a bot always: it is shot at out of sight
    b.g.position.y += 0.2 * b.air * b.height;
    touchdown(b);
  }
});
window.folk = folk; window.everyone = everyone; // everyone: all 8 even in the room, where folk is emptied till a game (the Rust exporter)
const small = [folk, rats, cats, magpies, pigeons, flutter, scorpions, stoats, penguins, marmots, squirrels, moles, robins, fishes, darters, bees].flat().map((b) => b.g), NEAR = 60; // the little life, drawn only near the eye: far off it is a few pixels for ten draws each
const tiny = new Set([flutter, fishes, darters, bees].flat().map((b) => b.g)), NEAR_TINY = 25, gens = new Set(folk.map((b) => b.g)); // gens: the players, never hidden sooner by the light mode // insects and fish: no shadow (under a texel of the sun's map, yet a draw each in its pass) and gone sooner
for (const g of tiny) g.traverse((m) => { m.castShadow = false; });
// the beasts' shadows only near (user 02/12): past 30 m a beast's shadow is a few texels of the sun's map, yet a draw per piece in its pass (≈ 100 a frame by the centre).
// The world's life only (filed "vie"): the heroes keep theirs. ?ombres=0 to compare
const SHADOW_NEAR = asked.get("ombres") === "0" ? 1e9 : 30;
const shady = scene.children.filter((o) => o.userData.cat === "vie").map((g) => { const casters = []; g.traverse((m) => m.castShadow && casters.push(m)); return { g, casters, on: true }; }).filter((s) => s.casters.length);

// ---- the screen while playing, chunky as LBA's. Bottom left the life: a bar as long as the build's life, the body seen from behind beside it (a limb grey when lost, pale when iced, the goo's colour while it burns)
// in the middle the aim: its ring fills back as the weapon comes back, a cross when nothing can be thrown, four ticks round it on a hit (red on a kill); a ring on the ground where a lobbed shot will fall
// top right the whole map with every character on it, always: nobody is hunted for; the kills under it; a red wedge at the edge toward whoever hit you
// the HUD's signs: each a shape with a thin dark edge then filled; parts are [path, fill] or [path, null, line width] for a drawn line
const ico = (parts) => `<svg viewBox="-12 -12 24 24" stroke-linecap="round" stroke-linejoin="round">${parts.map(([d, f, w]) => `<path d="${d}" fill="${w ? "none" : "#241a2c"}" stroke="#241a2c" stroke-width="${w ? w + 1.2 : 1.2}"/>`).join("")}${parts.map(([d, f, w]) => `<path d="${d}" fill="${w ? "none" : f}" stroke="${w ? f : "none"}" stroke-width="${w ?? 0}"/>`).join("")}</svg>`;
const burst = (n, r1, r2) => `M${[...Array(n * 2)].map((_, i) => { const a = (i * Math.PI) / n - Math.PI / 2, r = i % 2 ? r2 : r1; return `${(Math.cos(a) * r).toFixed(1)} ${(Math.sin(a) * r).toFixed(1)}`; }).join("L")}Z`;
const FLAME = "M0-11C4-5 9-2 7 4C6 9 2 11 0 11C-2 11-6 9-7 4C-8-1-3-3-2-7C-1-4 0-3 1-2C2-5 1-8 0-11Z";
const HEART = `<svg class="coeur" viewBox="-12 -12 24 24"><path d="M0 10C-6 6-11 2-11-4C-11-8-8-10-5.5-10C-3-10-1-8.5 0-6.5C1-8.5 3-10 5.5-10C8-10 11-8 11-4C11 2 6 6 0 10Z" fill="#E8263C" stroke="#8a1424" stroke-width="0.8" stroke-linejoin="round"/><path d="M-7-6C-6-8-3.5-8-2.5-6" fill="none" stroke="#ffffffaa" stroke-width="2" stroke-linecap="round"/></svg>`;
const CROWN = `<svg class="couronne" viewBox="-12 -12 24 24"><path d="M-10 7L-11-6L-5-1L0-9L5-1L11-6L10 7Z" fill="#FFD84A" stroke="#8a5a10" stroke-width="0.8" stroke-linejoin="round"/><path d="M-9 4H9" stroke="#E0962A" stroke-width="2"/><circle cy="-9" r="1.8" fill="#ff5a7a" stroke="#8a5a10" stroke-width="0.6"/></svg>`;
// points (user, 2026-11-30: « la façon dont on tue l'autre doit être récompensée »): a kill 3, a push to death 5, a limb taken 1, a monument 3 then 1 each 20 s held, a feat 1 more
// GOAL 100 (user 02/12: « 75 ça fait bizarre »), the points scaled by the players in the game (BAREME, measured with bots alone) so a game lasts ~10 min whatever their number;
// the room picks the end: first team to GOAL, or the best team when the clock runs out (5 to 60 min, a tie: the next point wins)
// take 3 → 1 (user 05/12, « même 1 point suffit »: monuments were ≈ 2/3 of the points)
const PTS0 = { kill: 3, push: 5, limb: 1, total: 2, take: 1, hold: 1, feat: 1, stray: 1 }, PTS = { ...PTS0 }, GOAL = 100; // stray: the essence of a death with no killer, « du pur vol » (user 02/12)
const BAREME = { 1: 3, 2: 3, 3: 2.5, 4: 2, 5: 2, 6: 2, 7: 2, 8: 2 }; // players in the game → the points' factor; measured 02/12, bots alone at Normal: the leading team at 9 min 28 (2, both camping their monument), 45–50 (4), 47–59 (6), 37–53 (8); most points from holding monuments
const bareme = (n) => { const m = BAREME[Math.max(1, Math.min(8, n))]; for (const k in PTS0) PTS[k] = Math.max(1, Math.round(PTS0[k] * m)); return m; };
let prolong = false, MODE = "score", DUREE = 600; // the room's end (user 02/12): « score » = first team to GOAL, « temps » = the best team when DUREE runs out, a tie → the next point wins
const HOW = { // a kill's sign, by what did it
  cut: ico([["M-10 9C-6-3 1-9 10-10C5-5 0 1-2 10Z", "#E6EEF8"]]),
  pierce: ico([["M-8 8L5-5", "#F4E9C8", 3], ["M10-10L1-8L8-1Z", "#F4E9C8"]]),
  melt: ico([[FLAME, "#FF8A2A"], ["M0 2C2 4 3 6 1 8C-1 9-3 7-2 5Z", "#FFE07A"]]),
  freeze: ico([["M0-10V10M-8.7-5L8.7 5M-8.7 5L8.7-5", "#A8E6FF", 3.2]]),
  shatter: ico([["M-10-3L-3-10L-1-1Z", "#CFF4FF"], ["M2-9L10-5L3 0Z", "#CFF4FF"], ["M-7 3L5 3L-1 10Z", "#CFF4FF"]]),
  blunt: ico([[burst(8, 11, 5), "#FFD84A"]]),
  lava: ico([[FLAME, "#FF5A1F"], ["M-11 8H11", "#FF5A1F", 3]]),
  fall: ico([["M-3-10H3V0H8L0 10L-8 0H-3Z", "#C9B8FF"]]),
  water: ico([["M0-10C4-4 8 0 8 4A8 8 0 0 1-8 4C-8 0-4-4 0-10Z", "#7FC8F0"]]),
  icicle: ico([["M-8-10H8L3-1L0 11L-3-1Z", "#CFF4FF"]]),
  self: ico([["M0-10A8.5 8.5 0 0 1 8.5-1.5V3.5H4.5V9H-4.5V3.5H-8.5V-1.5A8.5 8.5 0 0 1 0-10Z", "#ECE4F4"], ["M-3.2-2.5h0.1M3.2-2.5h0.1", "#241a2c", 3.4]]), // a suicide: a skull
};
const DO_ICON = { // each species' action on its button
  Morse: ico([["M-4-5A7 7 0 0 1-4 5M1-8A11 11 0 0 1 1 8M6-10A14 14 0 0 1 6 10", "#fff", 2.6], ["M-9 0H-8", "#fff", 4]]),
  Manchot: ico([["M-10-5H-1M-10 0H3M-10 5H-1", "#fff", 2.6], ["M2-8L10 0L2 8Z", "#fff"]]),
  Fennec: ico([["M-10 4C-10 0-5-1 0-1C5-1 10 0 10 4C10 8 5 9 0 9C-5 9-10 8-10 4Z", "#3a2410"], ["M-4-3L-7-9M3-3L6-10M0-4V-10", "#fff", 2.4]]),
  Varan: ico([[FLAME, "#FF8A2A"], ["M0 2C2 4 3 6 1 8C-1 9-3 7-2 5Z", "#FFE07A"]]),
  Bouquetin: ico([["M-2 8C-11 6-11-6-4-10M2 8C11 6 11-6 4-10", "#fff", 3]]),
  Chouette: ico([["M-10-5H3A3.5 3.5 0 1 0-0.5-8.5M-10 0H6A3.5 3.5 0 1 1 2.5 3.5M-10 5H-1", "#fff", 2.6]]),
  Grenouille: ico([["M-10 0H3A4.5 4.5 0 1 1 3 9", "#FF7AA8", 3.4]]),
  Lapin: ico([["M-11 9C-9-1 9-1 11 9Z", "#9a6a3a"], ["M0-11V-2M-4-6L0-2L4-6", "#fff", 2.6]]),
};
const hud = Object.assign(document.createElement("div"), { id: "hud" });
hud.innerHTML = `<style>
#hud { position: fixed; inset: 0; pointer-events: none; font: 600 14px/1.2 Fredoka, system-ui, sans-serif; color: #fff; -webkit-font-smoothing: antialiased; } /* thin and light on purpose (user, 2026-11-30: « moins de gras, plus de finesse »): 1 px edges, glass panels, no ink outlines */
@font-face { font-family: "Lilita One"; src: url(${new URL("fonts/lilita-one.woff2", import.meta.url)}) format("woff2"); }
@font-face { font-family: "Fredoka"; src: url(${new URL("fonts/fredoka.woff2", import.meta.url)}) format("woff2"); font-weight: 300 700; }
#hud { --ink: #241a2c; --gold: #FFD84A; --edge: #ffffff2e; --glass: #1c1626a8; }
#hud .box, #hud .panel { border: 1px solid var(--edge); border-radius: 14px; background: var(--glass); backdrop-filter: blur(6px); box-shadow: 0 6px 22px #0000004d; }
#hud .box { position: absolute; padding: 6px; }
#hud .big { font-family: Fredoka, system-ui, sans-serif; font-weight: 600; text-shadow: 0 1px 3px #000000b3; }
/* bottom left: the walker's card, one glass frame, its own body standing free in it */
#vie { position: absolute; left: 16px; bottom: 16px; display: flex; gap: 12px; align-items: flex-end; padding: 10px 18px 12px 6px; }
#vie .medal { position: relative; width: 104px; height: 118px; flex: none; }
#doll { position: absolute; left: 50%; bottom: -4px; width: 142px; height: 181px; transform: translateX(-50%); filter: drop-shadow(0 3px 6px #0008); }
#vie.ouch { animation: ouch 0.3s; } @keyframes ouch { 20% { transform: translate(-5px, 2px) rotate(-1deg); } 50% { transform: translate(4px, -2px) rotate(1deg); } 80% { transform: translate(-2px, 1px); } }
#vie .info { display: flex; flex-direction: column; gap: 8px; padding-bottom: 2px; }
#vie .nom { display: flex; align-items: baseline; gap: 10px; }
#vie .nick { font-size: 26px; line-height: 1; }
#vie .tag { padding: 1px 8px; border: 1px solid color-mix(in srgb, var(--hue) 70%, #fff); border-radius: 8px; background: color-mix(in srgb, var(--hue) 30%, transparent); font: 500 11px Fredoka, sans-serif; letter-spacing: 1.2px; text-transform: uppercase; }
#vie .pv { display: flex; align-items: center; gap: 8px; }
#vie .coeur { width: 22px; height: 22px; flex: none; filter: drop-shadow(0 1px 2px #0008); }
#vie[data-state="low"] .coeur { animation: beat 0.6s infinite; } @keyframes beat { 15% { transform: scale(1.25); } 30% { transform: scale(1); } 45% { transform: scale(1.15); } }
#vie .bar { position: relative; height: 10px; border-radius: 6px; background: #ffffff1f; box-shadow: inset 0 0 0 1px #ffffff14; overflow: hidden; }
#vie .bar i { position: absolute; left: 0; top: 0; bottom: 0; border-radius: 0 6px 6px 0; }
#vie .bar .lag { background: #ffe9a0; }
#vie .bar .fill { background: linear-gradient(#a6f590, #4fc94a); }
#vie[data-state="mid"] .bar .fill { background: linear-gradient(#ffd08a, #f29a2e); }
#vie[data-state="low"] .bar .fill { background: linear-gradient(#ff9a8a, #e0443a); animation: bat 0.5s steps(2) infinite; } @keyframes bat { 50% { filter: brightness(1.5); } }
#vie .bar::before { content: ""; position: absolute; inset: 0; z-index: 1; background: repeating-linear-gradient(90deg, transparent 0 calc(var(--tick) - 1px), #1c162680 calc(var(--tick) - 1px) var(--tick)); }
#vie .num { margin-left: 4px; font-size: 24px; line-height: 1; } #vie .num small { font: 500 13px Fredoka, sans-serif; text-shadow: none; color: #cfc6dc; }
#vie .bas { display: flex; align-items: center; gap: 10px; }
#vie .act { display: flex; align-items: center; gap: 10px; }
#vie .btn { position: relative; width: 40px; height: 40px; border: 1.5px solid color-mix(in srgb, var(--hue) 55%, #fff); border-radius: 50%; background: color-mix(in srgb, var(--hue) 55%, transparent); }
#vie .btn svg { position: absolute; inset: 7px; }
#vie .btn .cd { position: absolute; inset: 0; border-radius: 50%; background: conic-gradient(#1c1626c0 calc(var(--cd, 0) * 1turn), transparent 0); }
#vie .btn .sec { position: absolute; inset: 0; display: grid; place-items: center; font-size: 17px; }
#vie .act.ready .btn { animation: ready 1.4s infinite; } @keyframes ready { 50% { box-shadow: 0 0 0 3px #FFD84A66, 0 0 14px #FFD84A99; } }
#vie .act span { font: 500 15px Fredoka, sans-serif; letter-spacing: 0.3px; }
#vie .act.wait span { color: #a99cba; }
#vie .boon { display: none; margin-left: 6px; padding: 1px 8px; border-radius: 8px; font: 500 11px Fredoka, sans-serif; border: 1px solid var(--hue); background: color-mix(in srgb, var(--hue) 35%, transparent); } #vie .boon.on { display: inline-block; }
#vie .terre { display: none; padding: 1px 8px; border-radius: 8px; font: 500 11px Fredoka, sans-serif; } #vie .terre.home { display: inline-block; border: 1px solid #7fe08a; background: #3a9a4659; } #vie .terre.far { display: inline-block; border: 1px solid #ff8a76; background: #c0402e59; }
/* top left: the ranking, faces in front */
#score { position: absolute; left: 16px; top: 16px; width: 228px; padding: 46px 10px 10px 20px; } /* room for the leader's crown under the title */
#score .titre { position: absolute; left: 14px; right: 12px; top: 9px; display: flex; align-items: center; gap: 6px; color: var(--gold); font: 600 13px Fredoka, sans-serif; letter-spacing: 1.5px; text-transform: uppercase; white-space: nowrap; }
#score .titre svg { width: 18px; height: 18px; }
#score .but { margin-left: auto; padding: 2px 8px; border: 1px solid #FFD84A66; border-radius: 10px; color: #fff; font: 600 12px Fredoka, sans-serif; letter-spacing: 0.3px; text-transform: none; } #score .but b { color: var(--gold); } #score .chrono { font-style: normal; } #score .chrono:not(:empty)::before { content: " · "; } #score .chrono.fin { color: #ff8a6a; }
#score ol { margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 5px; } /* compact (user 06/12: 8 players ran down onto the doll's ears) */
#score li { position: relative; display: flex; align-items: center; height: 32px; padding: 0 5px 0 38px; border: 1px solid color-mix(in srgb, var(--hue) 50%, transparent); border-radius: 20px; background: linear-gradient(90deg, color-mix(in srgb, var(--hue) 45%, transparent), transparent 85%); }
#score li.eq { height: 20px; margin-top: 3px; padding: 0 6px 0 4px; border: 0; background: none; font: 600 12px Fredoka, sans-serif; letter-spacing: 1px; text-transform: uppercase; color: color-mix(in srgb, var(--hue) 60%, #fff); }
#score li.eq.moi { box-shadow: none; }
#score li.eq .nom { font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
#score li.eq::after { content: ""; position: absolute; left: 4px; right: 40px; bottom: 0; height: 1px; background: linear-gradient(90deg, color-mix(in srgb, var(--hue) 70%, transparent), transparent); }
#score li.eq .pts { min-width: 30px; height: 20px; font-size: 15px; }
#score li:not(.eq) .pts { background: #ffffff2a; color: #fff; }
#score li.moi { border-color: var(--gold); box-shadow: 0 0 10px #FFD84A55; }
#score .tete { position: absolute; left: -12px; top: 50%; width: 44px; height: 44px; transform: translateY(-50%); border: 1.5px solid var(--hue); border-radius: 50%; background: radial-gradient(circle at 50% 35%, color-mix(in srgb, var(--hue) 35%, #fff), var(--hue)); box-shadow: 0 2px 6px #0007; }
#score .tete img { width: 100%; height: 100%; border-radius: 50%; }
#score .tete .couronne { position: absolute; left: 50%; top: -12px; width: 22px; transform: translateX(-50%) rotate(-12deg); filter: drop-shadow(0 1px 2px #0008); }
#score .rang { position: absolute; left: -5px; bottom: -4px; width: 16px; height: 16px; border: 1px solid #ffffff59; border-radius: 50%; background: #4a3c5c; display: grid; place-items: center; font: 600 10px/1 Fredoka, sans-serif; }
#score .r1 { background: #f2c23b; color: #4a2a08; } #score .r2 { background: #d8dee8; color: #3a4050; } #score .r3 { background: #d8935a; color: #3a1a08; }
#score .nom { flex: 1; min-width: 0; font-size: 15px; line-height: 1.05; }
#score .titre-vif { font-style: normal; color: color-mix(in srgb, var(--hue) 40%, #fff); pointer-events: auto; cursor: help; } /* its meaning on hover, once the mouse is free (Échap) */
#morts .kill small { font-weight: 400; opacity: 0.8; }
#score li:not(.eq) .nom small { display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-top: 1px; font: 500 10px/1 Fredoka, sans-serif; color: #ffffffb0; letter-spacing: 0.2px; }
#score .pts { min-width: 24px; height: 22px; padding: 0 6px; display: grid; place-items: center; border-radius: 12px; background: #ffcf4a; color: #4a2a08; font: 600 14px/1 Fredoka, sans-serif; }
#score li.pop { animation: pop 0.5s; } @keyframes pop { 30% { transform: scale(1.08); } 60% { transform: scale(0.98); } }
#score li em { position: absolute; right: -6px; top: -12px; font: 600 18px Fredoka, sans-serif; color: var(--gold); text-shadow: 0 1px 3px #000b; font-style: normal; animation: rise 1.4s forwards; } @keyframes rise { to { transform: translateY(-26px); opacity: 0; } }
/* the kills: who, how, whom, as faces and a sign */
#morts { margin-top: 6px; display: flex; flex-direction: column; align-items: flex-end; gap: 6px; }
#morts .kill { display: flex; align-items: center; gap: 6px; height: 34px; padding: 0 8px 0 3px; border: 1px solid var(--edge); border-radius: 18px; background: var(--glass); backdrop-filter: blur(6px); animation: slide 0.45s cubic-bezier(0.3, 1.6, 0.5, 1); transition: opacity 0.8s, transform 0.8s; }
#morts .kill.out { opacity: 0; transform: translateX(30px); } @keyframes slide { from { transform: translateX(60px) scale(0.8); opacity: 0; } }
#morts .kill.mine { border-color: #FFD84Aaa; background: #5a4418b0; }
#morts .kill.moi { border-color: #ff6a5aaa; background: #6a1e1eb0; }
#morts .qui { display: flex; align-items: center; gap: 5px; }
#morts .qui img { width: 28px; height: 28px; border: 1.5px solid var(--hue); border-radius: 50%; background: radial-gradient(circle at 50% 35%, color-mix(in srgb, var(--hue) 35%, #fff), var(--hue)); }
#morts .qui b { font: 600 17px Fredoka, sans-serif; color: color-mix(in srgb, var(--hue) 45%, #fff); text-shadow: 0 1px 2px #000a; }
#morts .qui.mort img { filter: grayscale(0.8) brightness(0.8); }
#morts .how { width: 24px; height: 24px; flex: none; }
#morts .lieu { font: 600 16px Fredoka, sans-serif; color: #fff; }
#morts em { padding: 0 6px; border-radius: 10px; background: #ffcf4a; color: #4a2a08; font: 600 13px/18px Fredoka, sans-serif; font-style: normal; }
#lunette { position: absolute; inset: 0; opacity: 0; pointer-events: none; background: radial-gradient(circle, transparent 0 31vmin, #0a1418d0 32vmin, #050a0cf0 70vmin); }
#lunette::before, #lunette::after { content: ""; position: absolute; left: 50%; top: 50%; background: #0a1418b0; }
#lunette::before { width: 1px; height: 62vmin; margin: -31vmin 0 0 0; }
#lunette::after { height: 1px; width: 62vmin; margin: 0 0 0 -31vmin; }
#aim { position: absolute; left: 50%; top: 50%; width: 48px; height: 48px; margin: -24px; overflow: visible; }
#aim circle, #aim path { fill: none; stroke-linecap: round; }
#aim .out { stroke: #0006; stroke-width: 3.5; } #aim .ring { stroke: #fff; stroke-width: 1.8; transform: rotate(-90deg); } #aim .dot { fill: #fff; stroke: #0008; stroke-width: 1; }
#aim .no path { stroke: #E05050; stroke-width: 2.5; } #aim .hit path { stroke: #fff; stroke-width: 2; } #aim.kill .hit path { stroke: #FF4A4A; stroke-width: 2.5; }
#grande { position: fixed; inset: 0; z-index: 5; display: none; place-items: center; background: radial-gradient(ellipse at center, #1c162680 40%, #2a6ab0a0); box-shadow: inset 0 0 160px #4ab0ffc0; pointer-events: none; }
#grande.on { display: grid; animation: bulle 1.6s ease-in-out infinite; } @keyframes bulle { 50% { box-shadow: inset 0 0 220px #7fd0ffe0; } }
#grande .boite { display: grid; gap: 8px; justify-items: center; padding: 12px 14px 10px; border: 1px solid #ffffff4d; border-radius: 18px; background: #1c1626d0; box-shadow: 0 10px 40px #0008; }
#grande .haut { width: 100%; display: flex; align-items: baseline; justify-content: space-between; gap: 16px; }
#grande .haut b { font-size: 26px; color: var(--gold); }
#grande .temps { padding: 2px 12px; border-radius: 12px; background: #4ab0ff; color: #0e2a44; font: 600 17px Fredoka, sans-serif; }
#grande canvas { width: min(80vh, 88vw); height: min(80vh, 88vw); border-radius: 12px; border: 1px solid #ffffff4d; }
#grande .aide { font: 500 14px Fredoka, sans-serif; color: #c9bfdc; }
#droite { position: absolute; right: 12px; top: 12px; display: flex; gap: 12px; align-items: flex-start; }
#droite .cartes { display: flex; align-items: flex-start; gap: 8px; } /* the world map left of the close one (user 02/12), the kill feed under it */
#droite .gauche { display: flex; flex-direction: column; align-items: flex-end; gap: 8px; }
#droite .box { position: static; }
#hud #pres, #hud #carte { padding: 0; border-color: #ffffff4d; border-radius: 12px; background: none; backdrop-filter: none; } /* the map itself rounded, a 1 px light edge: no dark band round it */
#pres { width: min(360px, 44vh); height: min(360px, 44vh); }
#carte { width: min(170px, 21vh); height: min(170px, 21vh); }
#coup { position: absolute; left: 50%; top: 50%; width: 0; height: 0; }
/* top centre: the monument one stands by, its holder and the taking; the orb carried; the big news */
#haut { position: absolute; left: 50%; top: 14px; transform: translateX(-50%); display: flex; flex-direction: column; align-items: center; gap: 10px; }
#temps { padding: 4px 16px; font: 400 26px/1.15 "Lilita One", system-ui, sans-serif; color: #fff; letter-spacing: 1px; font-variant-numeric: tabular-nums; text-shadow: 0 2px 6px #0008; } #temps:empty { display: none; }
#retour { position: absolute; left: 50%; bottom: 34px; transform: translateX(-50%); display: none; padding: 6px 20px 9px; text-align: center; color: #fff; font: 400 24px/1.1 "Lilita One", system-ui, sans-serif; letter-spacing: 0.5px; text-shadow: 0 2px 6px #0008; } /* dead: when it comes back (user 03/12: the death cam tires without it) */
#retour i { display: block; width: 170px; height: 4px; margin-top: 6px; border-radius: 2px; background: #ffffff2e; overflow: hidden; } #retour u { display: block; height: 100%; background: var(--gold); transform-origin: left; }
#hud.mortcam #retour { display: block; } #hud.mortcam #score, #hud.mortcam #morts { display: none; } #hud.mortcam #exploits { bottom: 172px; transform: translateX(-50%) scale(0.62); transform-origin: bottom center; } /* its own death: the corpse in view, the board away, the card small */
#terres { display: grid; grid-template-columns: 1fr 1fr; gap: 5px; margin: 10px 0 0 -10px; padding-top: 8px; border-top: 1px solid #ffffff24; } #terres:empty { display: none; } /* who holds each region (user 06/12: « un indicateur de propriété de chaque région ») */
#terres span { display: flex; align-items: center; gap: 5px; height: 24px; padding: 0 8px 0 3px; border: 1px solid color-mix(in srgb, var(--hue) 70%, #fff); border-radius: 13px; background: color-mix(in srgb, var(--hue) 45%, #1c1626b0); font: 600 13px Fredoka, sans-serif; color: #fff; text-shadow: 0 1px 2px #0009; }
#terres span.moi { box-shadow: 0 0 0 2px var(--gold); } #terres span.vide { --hue: #8a809a; opacity: 0.7; }
#terres i { width: 16px; height: 16px; flex: none; border-radius: 50%; background: var(--hue); box-shadow: inset 0 0 0 1.5px #fff8; } #terres img { width: 20px; height: 20px; flex: none; margin-left: -1px; border-radius: 50%; background: radial-gradient(circle at 50% 35%, color-mix(in srgb, var(--hue) 35%, #fff), var(--hue)); }
#temps.fin { color: #ff8a6a; } #temps.subite { color: var(--gold); font-size: 20px; letter-spacing: 0.5px; animation: bat 0.8s steps(2) infinite; }
#prise { display: none; align-items: center; gap: 12px; padding: 8px 18px 8px 8px; }
#prise .tete { width: 46px; height: 46px; flex: none; border: 1.5px solid var(--hue); border-radius: 50%; background: radial-gradient(circle at 50% 35%, color-mix(in srgb, var(--hue) 35%, #fff), var(--hue)); overflow: hidden; }
#prise .tete img { width: 100%; height: 100%; } #prise .tete.vide img { visibility: hidden; }
#prise .txt { display: flex; flex-direction: column; gap: 6px; min-width: 240px; }
#prise .lieu { font-size: 19px; line-height: 1; }
#prise .jauge { position: relative; height: 8px; border-radius: 5px; background: #ffffff1f; overflow: hidden; }
#prise .jauge i { position: absolute; left: 0; top: 0; bottom: 0; border-radius: 0 5px 5px 0; background: var(--cap); }
#prise .etat { font: 500 13px Fredoka, sans-serif; color: #e6dcf2; }
#prise.contest .etat { color: #ff8a6a; animation: bat 0.5s steps(2) infinite; }
#orbe { display: none; max-width: 330px; text-align: center; padding: 5px 14px; border: 1px solid #d8b4ff; border-radius: 12px; background: #6a3ac8a0; backdrop-filter: blur(6px); font: 500 14px Fredoka, sans-serif; animation: ready 1.4s infinite; }
#annonce { font-family: "Lilita One", system-ui, sans-serif; font-weight: 400; font-size: 36px; line-height: 1.1; text-align: center; color: var(--gold); -webkit-text-stroke: 3px #2a1c0a; paint-order: stroke fill; text-shadow: 0 2px 8px #0009; opacity: 0; transition: opacity 0.5s; max-width: 70vw; }
#annonce.on { opacity: 1; animation: pop 0.5s; } #annonce { max-width: 340px; font-size: 32px; } /* wraps in the middle column, clear of the board and the maps (user 06/12) */
#exploits { position: absolute; left: 50%; bottom: 168px; transform: translateX(-50%); }
#exploits .carte { --hue: #fff; display: flex; align-items: center; gap: 15px; padding: 10px 26px 10px 12px; border: 1px solid color-mix(in srgb, var(--hue) 55%, transparent); border-radius: 24px; background: linear-gradient(100deg, color-mix(in srgb, var(--hue) 30%, #1c1626e0), #1c1626d8 65%); backdrop-filter: blur(6px); box-shadow: 0 8px 26px #0006; animation: carte 0.45s cubic-bezier(0.2, 1.6, 0.4, 1); transition: opacity 0.35s, transform 0.35s; }
#exploits :is(.subi, .evt) { margin-bottom: 10px; padding: 8px 24px 8px 10px; gap: 14px; }
#exploits :is(.subi, .evt) .rieur { width: 72px; height: 72px; }
#exploits :is(.subi, .evt) .titre { font-size: 26px; color: #e4ccff; }
#exploits :is(.subi, .evt) .txt { gap: 5px; }
#exploits :is(.subi, .evt) .dit { font-size: 17px; }
#exploits :is(.subi, .evt) em { font-size: 17px; line-height: 24px; }
#exploits .evt .titre { white-space: normal; } #exploits .evt .rieur { display: grid; place-items: center; font: 400 46px/1 "Lilita One", sans-serif; color: #fff; text-shadow: 0 2px 4px #0008; } #exploits .evt .rieur svg { width: 58%; height: 58%; }
#exploits .carte.out { opacity: 0; transform: translateY(14px) scale(0.95); }
@keyframes carte { from { opacity: 0; transform: translateY(30px) scale(0.7) rotate(-3deg); } }
#exploits .rieur { width: 116px; height: 116px; flex: none; border: 1.5px solid var(--hue); border-radius: 50%; background: radial-gradient(circle at 50% 35%, color-mix(in srgb, var(--hue) 35%, #fff), var(--hue)); box-shadow: 0 0 14px color-mix(in srgb, var(--hue) 55%, transparent); }
#exploits .rieur img { width: 100%; height: 100%; border-radius: 50%; }
#exploits .victime { width: 100px; height: 127px; flex: none; filter: drop-shadow(0 3px 5px #0009); }
#exploits .txt { display: flex; flex-direction: column; align-items: flex-start; gap: 7px; max-width: 420px; }
#exploits .titre { font-family: "Lilita One", system-ui, sans-serif; font-weight: 400; font-size: 34px; line-height: 1; color: var(--gold); -webkit-text-stroke: 2.5px #2a1c0a; paint-order: stroke fill; text-shadow: 0 2px 6px #0008; }
#exploits .titre { white-space: nowrap; }
#exploits .plus { display: flex; flex-wrap: wrap; gap: 4px; }
#exploits .plus i { padding: 2px 11px; border-radius: 12px; border: 1px solid #ffcf4a99; color: #ffdf8a; font: 600 18px/24px Fredoka, sans-serif; font-style: normal; }
#exploits .dit { font: 500 18px/1.25 Fredoka, sans-serif; color: #fff; text-shadow: 0 1px 3px #000a; }
#exploits .dit b { font-weight: 600; color: color-mix(in srgb, var(--hue) 40%, #fff); }
#exploits .dit b.v { color: color-mix(in srgb, var(--vic) 40%, #fff); }
#exploits em { padding: 2px 12px; border-radius: 13px; background: #ffcf4a; color: #4a2a08; font: 600 18px/25px Fredoka, sans-serif; font-style: normal; }
#score, #vie, #haut, #exploits, #retour { zoom: var(--k, 1); } #droite { zoom: calc(var(--e, 1) * 0.85); } #morts { zoom: calc(var(--t, 1) / 0.85); } /* the maps grow with the screen only, 15 % smaller (user 06/12: the orb message ran over them), their text with the player's size too */ /* the HUD grows with the screen (user 06/12: « écrit petit … fonction de la résolution »): as on an 800 px high window, where it was drawn */
#annonce small { display: block; margin-top: 4px; font: 500 20px Fredoka, sans-serif; color: #fff; text-shadow: 0 1px 4px #000c; }
#coup i { position: absolute; left: -26px; top: -32vh; border: 26px solid transparent; border-bottom: 30px solid #E03030b0; border-top: 0; filter: drop-shadow(0 2px 4px #0006); }
</style>
<div id="lunette"></div><div id="vie" class="panel"><div class="medal"><canvas id="doll" width="264" height="336"></canvas></div><div class="info"><div class="nom"><b class="nick big"></b><span class="tag"></span></div><div class="pv">${HEART}<div class="bar"><i class="lag"></i><i class="fill"></i></div><b class="num big"></b></div><div class="bas"><div class="act"><div class="btn"><svg viewBox="-12 -12 24 24"></svg><i class="cd"></i><b class="sec big"></b></div><span></span></div><b class="terre"></b><b class="boon"></b></div></div></div>
<div id="score" class="panel"><div class="titre big">${CROWN}Classement<span class="but">Objectif <b>${GOAL}</b></span></div><ol></ol><div id="terres"></div></div><div id="exploits"></div>
<svg id="aim" viewBox="-24 -24 48 48"><g class="yes"><circle class="out" r="15"/><circle class="ring" r="15" pathLength="1" stroke-dasharray="1 1"/><circle class="dot" r="2.5"/></g><g class="no"><path d="M-9-9 9 9M9-9-9 9"/></g><g class="hit"><path d="M-20-20-12-12M20-20 12-12M-20 20-12 12M20 20 12 12"/></g></svg>
<div id="grande"><div class="boite"><div class="haut"><b class="big">Carte du monde</b><span class="temps"></span></div><canvas width="1100" height="1100"></canvas><span class="aide">Intouchable mais immobile tant que la carte est ouverte</span></div></div><div id="droite"><div class="cartes"><div class="gauche"><canvas id="carte" class="box" width="440" height="440"></canvas><div id="morts"></div></div><canvas id="pres" class="box" width="720" height="720"></canvas></div></div><div id="coup"><i></i></div>
<div id="retour" class="panel"><b></b><i><u></u></i></div><div id="haut"><div id="temps" class="panel"></div><div id="prise" class="panel"><span class="tete"><img></span><div class="txt"><b class="lieu big"></b><div class="jauge"><i></i></div><span class="etat"></span></div></div><div id="orbe"></div><div id="annonce" class="big"></div></div>`;
document.body.append(hud);
echelle(); addEventListener("resize", echelle); addEventListener("tohu-echelle", () => tient()); // the HUD's zoom: 1 up to 800 px high, then with the screen, times the player's text size (volumes.js)
const $ = (q) => hud.querySelector(q), vie = $("#vie"), aimEl = $("#aim"), lunette = $("#lunette"), ringEl = $("#aim .ring"), wedge = $("#coup");
let came = null, touched = 0; // who hit the walker last and where from, the hit marker's time left
// the map's ground, once: a pixel a cell, the territories' own colours (carte.js), scaled up square
const mapper = $("#carte").getContext("2d"), ROUND = 8, round = mapPicture(X0, Z0, X1, ROUND); // the map's ground, rounded (carte.js)
// the maps' canvases as many pixels as they show (06/12: the world map drew 440² for 170 px, the close map 720² for 360: up to ×6.7 the pixels on a weak GPU); drawn in their own units (440, 720) through a scale
new ResizeObserver((es) => { for (const e of es) { const n = Math.round(e.contentRect.width * devicePixelRatio); if (n && e.target.width !== n) e.target.width = e.target.height = n; } }).observe($("#carte"));
const world = (g, big = false) => { // the world map in a 440 square: the ground, the monuments, the players, the walker's arrow, the orb
  g.imageSmoothingEnabled = true;
  g.clearRect(0, 0, 440, 440);
  g.drawImage(round, 0, 0, 440, 440);
  g.lineWidth = 1.5;
  g.strokeStyle = "#241a2c";
  sites(g, onMap, 440 / (X1 - X0), false);
  if (big) { // the whole map, open on M: the regions' names, the hearts and boons, every player's face
    g.font = "600 13px Fredoka, sans-serif"; g.textAlign = "center"; g.lineJoin = "round";
    for (const [z, [x, y]] of Object.entries(SPOT)) { const [u, v] = onMap(x, y), name = nom(z); g.lineWidth = 3; g.strokeStyle = "#241a2cb0"; g.strokeText(name, u, v + 4); g.fillStyle = "#fff"; g.fillText(name, u, v + 4); }
    g.lineWidth = 1;
    for (const h of hearts) if (!(h.gone > 0)) { const [u, v] = onMap(h.x, h.z); g.fillStyle = "#e8263c"; g.beginPath(); g.arc(u, v, 3, 0, 7); g.fill(); g.stroke(); }
    for (const o of boons) if (!(o.gone > 0)) { const [u, v] = onMap(o.x, o.z); g.fillStyle = BOONS[o.kind].css; g.beginPath(); g.moveTo(u, v - 5); g.lineTo(u + 4, v); g.lineTo(u, v + 5); g.lineTo(u - 4, v); g.closePath(); g.fill(); g.stroke(); }
    g.lineWidth = 1.5;
  }
  for (const b of [...folk.filter((b) => b.g.parent), ...leurres.filter((d) => d.by !== body && !mates(body, d.by))]) { // a mirage's fakes too, for its foes
    const [u, v] = onMap(b.x, b.z);
    g.fillStyle = b.dead ? "#777" : b.card.hue;
    g.beginPath(); g.arc(u, v, big ? 9 : 16, 0, 7); g.fill();
    if (big && !b.dead) { g.save(); g.clip(); g.drawImage(faces.get(b.card), u - 9, v - 9, 18, 18); g.restore(); g.beginPath(); g.arc(u, v, 9, 0, 7); }
    if (!big) { g.lineWidth = 7; g.strokeStyle = "#241a2c"; g.stroke(); g.lineWidth = 3.5; g.strokeStyle = "#fff"; g.stroke(); continue; } // the small map: as big and ringed as the walker's arrow (user 02/12), a dot was a speck
    g.lineWidth = mates(body, b) ? 3 : 1.5; g.strokeStyle = mates(body, b) ? "#fff" : "#241a2c"; g.stroke();
  }
  gem(g, onMap, false);
  // the walker last, over all: on the small world map (440 shown ~170 px) the arrow was a speck (user 02/12: « faut qu'on se voit mieux »), so there it is twice as big, ringed by a pulse
  const [u, v] = onMap(me.x, me.z), k = big ? 0.6 : 1.6, pulse = (performance.now() / 900) % 1;
  g.save(); g.translate(u, v);
  g.beginPath(); g.arc(0, 0, k * (18 + 22 * pulse), 0, 7); g.lineWidth = k * 3; g.strokeStyle = `rgba(255, 224, 64, ${(1 - pulse) * 0.9})`; g.stroke();
  g.rotate(-me.yaw); g.scale(k, k); g.lineJoin = "round";
  g.beginPath(); g.moveTo(0, -22); g.lineTo(15, 15); g.lineTo(0, 7); g.lineTo(-15, 15); g.closePath();
  g.lineWidth = 7; g.strokeStyle = "#241a2c"; g.stroke(); g.lineWidth = 3.5; g.strokeStyle = "#fff"; g.stroke(); g.fillStyle = "#FFE040"; g.fill();
  g.restore();
};
// M (user 2026-11-30): the whole map, and a shield while it is open, 20 s at most: untouchable but rooted, no throw, no action; then 1 min before it opens again (user: a longer recharge). Bots look past a shielded walker
const GUARD = { most: 20, rest: 60 }, shield = { on: false, t: 0, rest: 0 }, grande = $("#grande canvas").getContext("2d");
const fold = () => { if (!shield.on) return; sons.joue("bouclier.fin"); shield.on = false; shield.rest = GUARD.rest; $("#grande").classList.remove("on"); };
addEventListener("keydown", (e) => {
  if (e.code !== "KeyM" || e.repeat) return;
  if (shield.on) return fold();
  if (!body || body.dead || flight) return;
  if (shield.rest > 0) return announce("La carte se recharge", `encore ${Math.ceil(shield.rest)} s`);
  Object.assign(shield, { on: true, t: GUARD.most }); $("#grande").classList.add("on"); sons.joue("bouclier");
});
const bubble = new THREE.Mesh(new THREE.SphereGeometry(1, 32, 20), new THREE.MeshBasicMaterial({ color: 0x7fd0ff, transparent: true, opacity: 0.22, depthWrite: false }));
bubble.visible = false; scene.add(bubble);
kit.ticks.push((dt) => {
  if (shield.on && ((shield.t -= dt) <= 0 || body?.dead)) fold();
  shield.rest = Math.max(0, shield.rest - dt);
  bubble.visible = shield.on && !!body;
  if (bubble.visible) { bubble.position.set(me.x, me.y + body.height * 0.5, me.z); bubble.scale.setScalar(body.height * 0.75 + 0.3 + 0.03 * Math.sin(clock * 6)); }
});
const pres = $("#pres").getContext("2d"), NEAR_R = 60; new ResizeObserver((es) => { for (const e of es) { const n = Math.round(e.contentRect.width * devicePixelRatio); if (n && e.target.width !== n) e.target.width = e.target.height = n; } }).observe(pres.canvas); // the close map: 120 m a side round the walker, north up, the biggest box on screen: one looks at it all the time to choose where to go
// each species' face (the smooth head, three-quarter right) and, for the feats' cards, its leer (user 2026-11-30: « un faux sourire à moitié pervers »):
// both sculpted on the smooth heads (poc/corps.js, GRIN) and rendered once by poc/joueurs.html into portraits/<key>-tete.png and -rire.png
const faces = new Map(SPECIES.map((f) => [f.card, Object.assign(new Image(), { src: portrait(f.card.name, "tete") })]));
// a face on the close map baked once a size (06/12): its disc, the face clipped in, the ring of its colour, grey and faded when dead; the name under it the same.
// Drawn each time, the clip, the big portrait scaled down and the grey filter cost every map frame
const baked = new Map();
const bake = (key, w, h, px, draw) => { let c = baked.get(key); if (c) return c; c = document.createElement("canvas"); c.width = Math.ceil(w * px); c.height = Math.ceil(h * px); const g = c.getContext("2d"); g.scale(px, px); if (draw(g) !== false) baked.set(key, c); return c; };
const faceDisc = (card, dead, r, px) => bake(`f${card.name}${dead}${r}${px}`, 2 * r + 4, 2 * r + 4, px, (g) => {
  const img = faces.get(card); if (dead) { g.filter = "grayscale(1)"; g.globalAlpha = 0.6; }
  g.beginPath(); g.arc(r + 2, r + 2, r, 0, 7); g.fillStyle = "#3b3049"; g.fill(); g.save(); g.clip(); if (img.complete) g.drawImage(img, 2, 2, 2 * r, 2 * r); g.restore();
  g.lineWidth = 3; g.strokeStyle = card.hue; g.stroke();
  return img.complete && img.naturalWidth > 0; // not loaded yet: drawn without it, baked later
});
const nameTag = (nick, dead, px) => { pres.font = "800 24px system-ui, sans-serif"; const w = pres.measureText(nick).width + 8; return bake(`n${nick}${dead}${px}`, w, 34, px, (g) => {
  g.font = "800 24px system-ui, sans-serif"; g.textAlign = "center"; g.lineJoin = "round"; if (dead) g.globalAlpha = 0.6;
  g.lineWidth = 3.5; g.strokeStyle = "#241a2c"; g.strokeText(nick, w / 2, 26); g.fillStyle = "#fff"; g.fillText(nick, w / 2, 26);
}); };
const faceUrl = (card) => faces.get(card).src, grinUrl = (card) => portrait(card.name, "rire");
// the walker's own body, front view, a picture per limb (the ears with the head, the tail with the torso, the weapon with the right arm), made once a species; tinted by state every frame
const DOLL = [142, 181].map((n) => Math.round(n * Math.max(2, devicePixelRatio))), dolls = new Map(); // drawn at the screen's own pixels, else smeared
const dr = new THREE.WebGLRenderer({ alpha: true, antialias: true }), room = new THREE.Scene(); // one renderer for every doll picture
dr.setSize(...DOLL);
for (const l of [new THREE.HemisphereLight(0xffffff, 0x6a5a80, 2.2), new THREE.DirectionalLight(0xffffff, 2.2).translateX(1.5).translateY(2).translateZ(3)]) room.add(l).children.at(-1).layers.enableAll();
// the smooth look on the same renderer (heros.js, a second copy of its programs): each piece drawn alone, wounds and all, through a near-flat view of the doll's frame
const hd = heros(dr, heroes.load), DSUN = new THREE.Vector3(1.5, 2, 3).normalize(), NOFOG = { fog: { color: new THREE.Color(), near: 1e4, far: 2e4 } };
const lens = (cam) => { // the doll's flat frame as a narrow eye far off (heros.js traces from an eye)
  const t = Math.tan((5 * Math.PI) / 180), D = cam.top / t, c = cam.position, e = new THREE.PerspectiveCamera(10, cam.right / cam.top, D / 2, D + 6); // D / 2: a small body (manchot, frog) comes closer than 6 m, a negative near drew nothing (user 01/12)
  e.position.set(c.x, c.y, c.z - 10 + D); e.updateMatrixWorld(true); return e;
};
const blank = () => { dr.setClearColor(0, 0); dr.clear(); };
const shoot = (b, parts, cam, into) => { // one picture per limb: only that limb's meshes on layer 1
  const g = b.g;
  if (hd.ready) { // smooth: one piece at a time, alone (no stump face where it joins)
    const e = lens(cam);
    g.updateMatrixWorld(true);
    return parts.map((p, i) => {
      blank();
      if (p.pc) hd.draw([], e, NOFOG, DSUN, clock, { b, k: g.scale.x, paws: [{ o: p, pc: p.pc, mirror: p.pc === 4 }] });
      else { // the torso can't fly alone: the body drawn with its limbs hidden, no stump where they still are (hush), a stump where one is truly lost; its death and flung pieces left out
        const keep = [b.dead, b.flown, parts.map((q) => [q.visible, q.userData.gone])]; b.dead = b.flown = null; parts.forEach((q) => q !== p && ((q.visible = false), !q.userData.gone && (q.userData.gone = "hush")));
        hd.stumpK = 1.7; hd.draw([b], e, NOFOG, DSUN, clock); hd.stumpK = 1; // the stumps bigger, to be seen at the doll's size (user 01/12)
        [b.dead, b.flown] = keep; parts.forEach((q, j) => ([q.visible, q.userData.gone] = keep[2][j]));
      }
      const shot = into?.[i] ?? Object.assign(document.createElement("canvas"), { width: DOLL[0], height: DOLL[1] }), x = shot.getContext("2d");
      x.clearRect(0, 0, ...DOLL); x.drawImage(dr.domElement, 0, 0);
      return shot;
    });
  }
  const own = new Map(parts.map((p, i) => [p, i]));
  g.traverse((m) => { if (!m.isMesh) return; let o = m; while (o && !own.has(o)) o = o.parent; m.userData.part = o ? own.get(o) : -1; });
  const shots = parts.map((_, i) => {
    g.traverse((m) => m.isMesh && m.layers.set(m.userData.part === i ? 1 : 0));
    dr.render(room, cam);
    const shot = into?.[i] ?? Object.assign(document.createElement("canvas"), { width: DOLL[0], height: DOLL[1] }), x = shot.getContext("2d");
    x.clearRect(0, 0, ...DOLL);
    x.drawImage(dr.domElement, 0, 0);
    return shot;
  });
  g.traverse((m) => m.isMesh && m.layers.set(0));
  return shots;
};
const dollOf = (card) => { // the species unhurt, and the camera that frames it (made again once the smooth look is ready)
  if (dolls.has(card) && dolls.get(card).smooth === hd.ready) return dolls.get(card);
  const b = build(SPECIES.find((f) => f.card === card)), cam = new THREE.OrthographicCamera(), c = new THREE.Vector3(), size = new THREE.Vector3();
  room.add(b.g);
  b.g.rotation.y = 0.25; // a hair turned: some depth
  b.g.updateMatrixWorld(true);
  new THREE.Box3().setFromObject(b.g).getCenter(c).y -= 0;
  new THREE.Box3().setFromObject(b.g).getSize(size);
  const h = Math.max(size.y / 2, (size.x / 2) * (DOLL[1] / DOLL[0])) * 1.04, w = (h * DOLL[0]) / DOLL[1];
  Object.assign(cam, { left: -w, right: w, top: h, bottom: -h, near: 0.1, far: 30 });
  cam.position.set(c.x, c.y, c.z + 10);
  cam.updateProjectionMatrix();
  cam.layers.set(1);
  const d = { cam, smooth: hd.ready, shots: shoot(b, [b.head, b.torso, b.arms[0], b.arms[1], b.legs[0], b.legs[1]], cam) };
  room.remove(b.g);
  dolls.set(card, d);
  return d;
};
// the walker's own body, its wounds and all (holes, marks, melted, crushed, ice, burns), shot again when a limb changes, five times a second at most
const inBody = (p) => { for (let o = p; o; o = o.parent) if (o === body.g) return !p.userData.gone; return false; };
const liveSig = () => body.limbs.map((p) => { const u = p.userData; return [inBody(p), u.limp, p.children.length, p.scale.y.toFixed(2), u.frozen > 0, u.burn > 0 ? Math.floor(clock * 5) : 0, p.children.map((m) => `${m.material?.id}:${m.material?.userData.bore?.n.value ?? 0}`)].join(); }).join("|");
const liveDoll = (d) => {
  const sig = liveSig() + hd.ready + (body.hits?.length ?? 0);
  if (sig === body.dollSig) return body.dollShots;
  const g = body.g, keep = [g.parent, g.position.clone(), g.rotation.clone(), g.visible], rot = body.limbs.map((p) => p.rotation.clone()), ty = body.torso.position.y;
  room.add(g);
  g.position.set(0, 0, 0);
  g.rotation.set(0, 0.25, 0);
  g.visible = true;
  stand(body, 0, 0);
  body.limbs.forEach((p) => p.userData.limp && p.rotation.copy(rot[body.limbs.indexOf(p)])); // a hanging limb keeps hanging
  g.updateMatrixWorld(true);
  body.dollShots = shoot(body, body.limbs, d.cam, body.dollShots);
  body.limbs.forEach((p, i) => p.rotation.copy(rot[i]));
  body.torso.position.y = ty;
  keep[0].add(g);
  g.position.copy(keep[1]);
  g.rotation.copy(keep[2]);
  g.visible = keep[3];
  body.dollSig = sig;
  return body.dollShots;
};
const onMap = (x, z) => [((x - X0) / (X1 - X0)) * 440, ((z - Z0) / (Z1 - Z0)) * 440];
const PUSHED = { lava: "dans la lave", fall: "dans le vide", water: "dans l'eau glacée" }, FATE = { ...PUSHED, icicle: "sous un glaçon" }; // a push to death is rare, worth more; with nobody's blow in the last 6 s, the place killed alone
const points = new Map(SPECIES.map((f) => [f.card, 0])); // by species card: every player listed from the start, 0 points too (user, 2026-11-30)
const tally = new Map(), count = (why, n) => why && n && tally.set(why, (tally.get(why) ?? 0) + n); // the points by reason, for the balance checks
const stats = new Map(), statOf = (c) => stats.get(c) ?? stats.set(c, { kills: 0, deaths: 0, limbs: 0, feats: 0, best: 0, heads: 0, wild: 0, par: {}, fate: {}, kind: {} }).get(c); // per player, for the recap page and the titles (fate: its deaths by cause, kind: its kills by cause)
const TITRES = new Map(); // the live titles by card (titres.js), redone every 10 s
const runs = new Map(), runOf = (c) => runs.get(c) ?? runs.set(c, { streak: 0, last: -99, foe: null }).get(c); // per player: kills since its last death, its last kill's time, who killed it last
let over = false, blood = false; // the game won, waiting for the next; the first kill made
const TEAM = { Froid: [nom("froid", "du"), "#8fd0ff"], Désert: [nom("desert", "du"), "#f0b050"], Montagne: [nom("montagne", "du"), "#c0a080"], Campagne: [nom("campagne", "du"), "#7ad060"] }; // the teams are the homes (user 2026-11-30)
// the intro and the end's ceremony (cine.js): looks only, over the game's own frame
let dit321 = true; const COURBE = []; // the 3 2 1 told to accueil.js; the teams' points every 10 s of play, for the recap's curve
const courbe = (fin) => { if (!ROOM || accueil || compte > 0 || (over && !fin) || (!fin && clock - t0 < COURBE.length * 10)) return; const h = [...new Set([...points.keys()].map((c) => c.home))]; COURBE.push([r2((clock - t0) / 60), Object.fromEntries(h.map((x) => [x, team({ home: x })]))]); };
const film = cine({ camera, scene, floor, held, TEAM, dieu: () => dieu, gens: () => [...(body ? [body] : []), ...folk.filter((b) => b.g.parent)], moi: () => body, oeil: () => ({ x: me.x, y: me.eye, z: me.z, yaw: me.yaw, pitch: me.pitch }),
  but: () => (MODE === "temps" ? `Au temps : ${Math.round(DUREE / 60)} min, l'équipe en tête gagne` : `La première équipe à ${GOAL} points gagne`), meule: () => kit.pouvoir.meule(), compte: () => compte, repeindre: (f, r) => kit.repeindre(solVille, f, 0, 0, r),
  entier: () => { for (const b of folk) if (b.dead) { b.dead = { t: 99, how: "" }; mourn(b, 0); } if (body?.dead) embody(idx(body.card) + 1); } }); // the ceremony: everyone whole and up
kit.ticks.push(() => { film.tick(); if (film.on()) sky.position.copy(camera.position); courbe(false); }); // the film moved the camera after the frame: the sky must follow, or its far side is clipped (black dome)
const team = (card) => [...points].reduce((n, [c, m]) => n + (c.home === card.home ? m : 0), 0);
const esc = (v) => String(v ?? "").replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`); // a first name typed by another player: never HTML
const board = (scorer, gain) => { // by team, the best first, each under its total; the members with their faces and own points; the leading team's best crowned once it scored; who just scored pops with its gain
  const mine = (c) => (c.home === body?.card.home ? 1 : 0), all = [...points].sort((p, q) => team(q[0]) - team(p[0]) || mine(q[0]) - mine(p[0]) || (p[0].home < q[0].home ? -1 : p[0].home > q[0].home ? 1 : 0) || q[1] - p[1]);
  terres();
  requestAnimationFrame(tient);
  $("#score ol").innerHTML = all.map(([c, n], k) => { const t = team(c), rank = new Set(all.filter(([o]) => team(o) > t).map(([o]) => o.home)).size + 1, head = all[k - 1]?.[0].home !== c.home; return `${head ? `<li class="eq ${c.home === body?.card.home ? "moi" : ""}" style="--hue:${TEAM[c.home][1]}"><span class="nom">Équipe ${TEAM[c.home][0]}</span><span class="pts">${t}</span></li>` : ""}<li class="${c === body?.card ? "moi" : ""} ${c === scorer ? "pop" : ""}" style="--hue:${c.hue}"><span class="tete"><img src="${faceUrl(c)}">${rank === 1 && head && t > 0 ? CROWN : ""}<b class="rang r${t > 0 ? rank : 0}">${rank}</b></span><span class="nom big">${c.nick}<small><i class="titre-vif" title="${esc(sens(TITRES.get(c)))}">${TITRES.get(c) ?? ""}</i>${NOMS[c.name] ? ` · alias ${esc(NOMS[c.name])}` : ""}</small></span><span class="pts">${n}</span>${c === scorer ? `<em>+${gain}</em>` : ""}</li>`; }).join("");
};
const tient = () => { // the board shrinks only as far as it must to end above the doll's ears (user 06/12), whatever the players and the text size
  const s = $("#score"); if (!s.offsetParent) return; s.style.zoom = "";
  const k = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--k")) || 1, r = s.getBoundingClientRect(), room = $("#doll").getBoundingClientRect().top - 12 - r.top;
  if (r.height > room) s.style.zoom = Math.max(0.5, (k * room) / r.height).toFixed(3);
};
const terres = () => { // a pill per home region in its holder's colour; the taker's face when it was taken from its own team; none for a team not in the game
  const teams = new Set([...points.keys()].map((c) => c.home));
  $("#terres").innerHTML = Object.entries(HOMES).map(([h, [z]]) => { const o = owners[z], who = o?.home ?? h, here = teams.has(who), taken = o && o.home !== h;
    return `<span class="${!here ? "vide" : who === body?.card.home ? "moi" : ""}" style="--hue:${TEAM[who][1]}" title="${nom(z, "le")[0].toUpperCase()}${nom(z, "le").slice(1)} : ${here ? `équipe ${TEAM[who][0]}` : "personne"}">${taken ? `<img src="${grinUrl(o)}">` : "<i></i>"}${nom(z)}</span>`; }).join("");
};
board();
const gain = (card, n, why) => { // points to a player; the first to GOAL wins the game, a new one starts 10 s later. why: a reason, or { reason: points } when one gain mixes several
  if (over || !card || !n || !ownsCard(card)) return; // over the network, only the scorer's own machine counts its points, then tells the others
  const x = boon(card === body?.card ? body : folk.find((f) => f.card === card), "double") ? 2 : 1;
  const by = Object.fromEntries(Object.entries(typeof why === "string" ? { [why]: n } : why ?? {}).filter(([, v]) => v).map(([k, v]) => [k, v * x])); // by reason, for the recap (user 02/12: « on sait pas trop comment les points des équipes sont gagnés »)
  envoie({ t: "G", k: idx(card), n: n * x, by });
  crediter(card, n * x, by);
};
const crediter = (card, n, by) => {
  if (over) return;
  const par = statOf(card).par;
  points.set(card, (points.get(card) ?? 0) + n);
  board(card, n);
  for (const [k, v] of Object.entries(by)) { count(k, v); par[k] = (par[k] ?? 0) + v; }
  if ((MODE === "score" && team(card) >= GOAL) || prolong) finir(card);
};
// the recap's data: at the end (card won), or now for a game given up (no winner); accueil.js keeps it in the machine's history
export const etatPartie = (card = null) => ({ room: ROOM, me: ME, winner: card?.name ?? null, team: card?.home ?? null, goal: GOAL, mode: MODE, minutes: Math.max(0, (clock - t0) / 60), rows: [...points].map(([c, n]) => ({ name: c.name, nick: c.nick, alias: NOMS[c.name] ?? null, hue: c.hue, home: c.home, pts: n, bot: BOTS.has(c.name), ...statOf(c), title: TITRES.get(c) ?? "" })), courbe: COURBE.slice() });
const finir = (card) => { // the game won by card's team: at GOAL, when the clock runs out, or on the first point of the sudden death
  over = true; prolong = false;
  sons.joue(card.home === body?.card.home ? "victoire" : "defaite");
  announce(card.home === body?.card.home ? "Ton équipe gagne la partie !" : `L'équipe ${TEAM[card.home][0]} gagne la partie !`, `${team(card)} points${ROOM ? "" : " · nouvelle partie dans 10 s"}`, card.hue);
  if (ROOM) { courbe(true); const R = etatPartie(card); return void film.fete(card, () => { // from the room: the slow motion and the god's ceremony (cine.js), the recap over the world (accueil.js), then back to the room
    dispatchEvent(new CustomEvent("tohu-fin", { detail: R }));
    for (const b of everyone) if (b !== body) b.g.removeFromParent(); // the game is over (user 02/12: « en fond les bots continuent de jouer »): the bots and the others leave the world behind the recap
    folk.length = 0; souls.length = 0; finRisques();
  }); }
  setTimeout(() => { for (const c of points.keys()) points.set(c, 0); runs.clear(); stats.clear(); TITRES.clear(); over = blood = false; board(); announce("Nouvelle partie !", `La première équipe à ${GOAL} points gagne`); }, 10000);
};
const chip = (b, dead) => { // a face and a name; the walker's own when it is the walker, « Toi » with no body
  if (!b?.card) return "";
  const you = b === body;
  return `<span class="qui ${dead ? "mort" : ""}" style="--hue:${b.card.hue}"><img src="${faceUrl(b.card)}"><b>${you ? "Toi" : b.card.nick}</b></span>`;
};
// the feats' cards, seen by everyone: the doer's face, amused, the one it was done to as it stands now (the limb gone), what was done and its points; one at a time,
// two waiting at most; the walker's own come first, the others' dropped when the queue is full
const deck = [];
let showing = null;
const still = (b) => { // b's body as it is now, wounds and all, on the doll's renderer, framed on what is left of it (a legless body lies low)
  const cam = new THREE.OrthographicCamera(), g = b.g, keep = [g.parent, g.position.clone(), g.rotation.clone(), g.visible], box = new THREE.Box3(), mid = new THREE.Vector3(), size = new THREE.Vector3();
  room.add(g); g.position.set(0, 0, 0); g.rotation.set(0, 0.25, 0); g.visible = true; g.updateMatrixWorld(true);
  box.setFromObject(g).getCenter(mid); box.getSize(size);
  const h = Math.max(size.y / 2, (size.x / 2) * (DOLL[1] / DOLL[0])) * 1.04, w = (h * DOLL[0]) / DOLL[1];
  Object.assign(cam, { left: -w, right: w, top: h, bottom: -h, near: 0.1, far: 30 }); cam.position.set(mid.x, mid.y, mid.z + 10); cam.updateProjectionMatrix();
  if (hd.ready) { // smooth: the body whole as it stands, its stumps and wounds; its death and its flung pieces left out
    const keepB = [b.dead, b.flown]; b.dead = null; b.flown = null;
    blank(); hd.draw([b], lens(cam), NOFOG, DSUN, clock);
    [b.dead, b.flown] = keepB;
  } else dr.render(room, cam);
  const c = Object.assign(document.createElement("canvas"), { width: DOLL[0], height: DOLL[1], className: "victime" });
  c.getContext("2d").drawImage(dr.domElement, 0, 0);
  if (keep[0]) keep[0].add(g); else room.remove(g);
  g.position.copy(keep[1]); g.rotation.copy(keep[2]); g.visible = keep[3];
  return c;
};
const flip = () => {
  const el = (showing = deck.shift() ?? null), more = deck.length > 0;
  if (!el) return;
  $("#exploits").append(el);
  setTimeout(() => el.classList.add("out"), more ? 4200 : 6000); // time to read it (user 01/12, then 06/12: « laisser le temps de les lire »)
  setTimeout(() => { el.remove(); flip(); }, more ? 4550 : 6350);
};
const feat = (who, b, title, text, pts, near) => { // who: the doer's card; b: the body it was done to; near: the walker's own
  if (!near && deck.length >= 2) return;
  if (near) sons.joue("exploit");
  const el = document.createElement("div");
  el.className = "carte";
  el.style.cssText = `--hue:${who.hue};--vic:${b.card.hue}`;
  el.innerHTML = `<span class="rieur"><img src="${grinUrl(who)}"></span><div class="txt"><span class="titre">${title.replace(/<i>/, "</span><span class=\"plus\"><i>")}</span><span class="dit">${text}</span>${pts ? `<em>${typeof pts === "number" ? `+${pts}` : pts}</em>` : ""}</div>`;
  el.insertBefore(still(b), el.children[1]);
  if (near) deck.unshift(el); else deck.push(el);
  if (!showing) flip();
};
const LIMB = { head: "la tête", arm: "le bras", leg: "la jambe", tail: "la queue" }, CUT = { cut: "tranché", pierce: "criblé", blunt: "broyé", melt: "fait fondre", shatter: "brisé", freeze: "brisé" };
const TORN = { cut: "Démembré !", pierce: "Criblé !", blunt: "Broyé !", melt: "Fondu !", shatter: "Brisé !", freeze: "Brisé !" }; // the card's title by the way the limb went
const KILLED = { cut: "tranché %", pierce: "transpercé %", melt: "fait fondre %", freeze: "gelé %", shatter: "brisé %", blunt: "assommé %", lava: "poussé % dans la lave", water: "poussé % dans l'eau glacée", fall: "poussé % dans le vide" };
const said3 = (k, v, did) => (k === body ? `Tu as ${did.replace("%", `<b class="v">${v.card.nick}</b>`)}` : v === body ? `<b>${k.card.nick}</b> t'a ${did.replace(/ ?%/, "")}` : `<b>${k.card.nick}</b> a ${did.replace("%", `<b class="v">${v.card.nick}</b>`)}`);
const doer = (b) => (clock - (b.byT ?? -99) < 6 ? (folk.includes(b.by) ? b.by : body) : null); // who struck b last, within 6 s: a bot, else the walker
const HEAD_OFF = { melt: "Tête dissoute !", shatter: "Tête en miettes !", blunt: "Tête écrasée !" }; // the head taken otherwise than by a blade (audit 03/12: acid on the head said « Décapité »)
const severed = (b, what, how, all) => { // a limb taken: a point and a card; the head always kills, its point shown on the kill's card; all: the last of its arms and legs, worth more
  const k = doer(b);
  if (!k?.card || k === b || over) return;
  const pts = PTS.limb + (all ? PTS.total : 0);
  gain(k.card, PTS.limb, "limb"); if (all) gain(k.card, PTS.total, "total");
  statOf(k.card).limbs++;
  if (what === "head") return void (b.headOff = how);
  feat(k.card, b, all ? `Démembrement total !<i>${TORN[how] ?? "Démembré !"}</i>` : TORN[how] ?? "Démembré !", said3(k, b, `${CUT[how] ?? "arraché"} ${LIMB[what]} de %`).replace(/ de$/, ""), pts, k === body || b === body);
};
Object.assign(window, { points, tally, gain, grinUrl, faceUrl, feat, statOf }); // for the balance checks, the cards gallery and the titles' test
const slain = (b, how) => {
  const line = document.createElement("div"), recent = clock - (b.byT ?? -99) < 6 && b.by !== NATURE, mine = recent && !folk.includes(b.by), killer = recent ? (mine ? body : b.by) : null; // not one of the folk: the walker, whatever body it had then
  const credit = killer?.card, scored = !!credit && credit !== b.card && !over, base = PUSHED[how] ? PTS.push : PTS.kill, feats = [];
  let total = 0;
  if (scored) { // the way it was done: each feat a point more
    const r = runOf(credit), all = [...points].sort((p, q) => q[1] - p[1]), add = (t) => { feats.push(t); total += PTS.feat; };
    if (PUSHED[how]) feats.push(`Poussé ${PUSHED[how]} !`);
    if (b.headOff) feats.push(HEAD_OFF[b.headOff] ?? "Décapité !");
    if (!blood) { blood = true; add("Premier sang !"); }
    if (clock - r.last < 5) add("Doublé !");
    r.last = clock;
    if (++r.streak >= 3 && r.streak % 2) add(`En série : ${r.streak} !`);
    if (r.foe === b.card) { r.foe = null; add("Vengeance !"); }
    if (all[0][0] === b.card && all[0][1] > all[1][1]) add("Détrôné !");
    if (killer.legs && killer.legs.filter((l) => l.parent).length < 2) add("À cloche-pied !");
    if (PUSHED[how] || !b.dead?.mort) gain(credit, base + total, { [PUSHED[how] ? "push" : "kill"]: base, feat: total }); // pushed into lava, ice water or the void: no essence to pick up, the pusher scores at once
    else gain(credit, total, "feat"); // the feats go to the killer at once, only the kill rides on the essence (user 02/12)
    const st = statOf(credit); st.kills++; st.feats += total / PTS.feat; st.best = Math.max(st.best, r.streak); st.kind[how] = (st.kind[how] ?? 0) + 1; if (b.headOff) st.heads++;
  }
  if (b.card && !over) { const st = statOf(b.card); st.deaths++; st.fate[how] = (st.fate[how] ?? 0) + 1; if (!scored) st.wild++; }
  if (b.dead?.mort && !PUSHED[how]) b.dead.worth = scored ? base : PTS.stray; // the death's points ride on its essence: whoever of another team walks on it scores them (user 01/12, built 02/12), even with no killer
  const head = b.headOff ? PTS.limb : 0, v = runOf(b.card), shown = b.dead?.worth === undefined ? (scored ? `+${base + total + head}` : "") : `${scored && head + total ? `+${head + total} · ` : ""}${b.dead.worth} à ramasser`; // what rides on the essence is not won yet (user 02/12)
  v.streak = 0;
  if (scored) v.foe = credit;
  b.headOff = false;
  line.className = `kill ${b === body ? "moi" : mine ? "mine" : ""}`;
  line.innerHTML = `${b === body && mine ? "" : mine && !body ? `<span class="qui"><b>Toi</b></span>` : chip(killer)}<span class="how">${HOW[how] ?? HOW.blunt}</span>${chip(b, true)}${!killer && FATE[how] ? `<b class="lieu">${FATE[how]}</b>` : b.dead?.mort ? `<b class="lieu">${MORTS[b.dead.mort]}</b>` : ""}${shown ? `<em>${shown}</em>` : ""}`;
  if (mine && b !== body) { touched = 0.6; aimEl.classList.add("kill"); }
  note(line);
  if (scored && feats.length) feat(credit, b, feats[0] + feats.slice(1).map((t) => `<i>${t}</i>`).join(""), said3(killer, b, KILLED[how] ?? "eu %"), shown, killer === body || b === body);
};
const retitrer = () => { // every 10 s: the titles redone from the game so far; a new one of the walker's goes by in the kills' list
  if (over || !points.size) return;
  const now = titrer([...points.keys()].map((c) => [c, statOf(c)]), TITRES), mine = body?.card, was = TITRES.get(mine);
  for (const [c, t] of now) TITRES.set(c, t);
  board();
  if (mine && was && now.get(mine) !== was) { const line = document.createElement("div"); line.className = "kill mine"; line.innerHTML = `<span class="how">✦</span><b class="lieu">Te voilà ${esc(now.get(mine))}</b> <small>${esc(sens(now.get(mine)))}</small>`; note(line); }
};
setInterval(retitrer, 10000); setTimeout(retitrer, 0);
const note = (line) => { // a line in the kills' list, gone after 9 s
  const list = $("#morts");
  list.append(line);
  if (list.children.length > 5) list.firstChild.remove();
  setTimeout(() => line.classList.add("out"), 8200);
  setTimeout(() => line.remove(), 9000);
};
const drop = new THREE.Mesh(new THREE.RingGeometry(0.6, 0.9, 16).rotateX(-Math.PI / 2), new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.85, depthWrite: false }));
scene.add(drop);
const landing = () => { // a lobbed shot flown ahead as fire() throws it (the same throws()) to where it stops; shortcut: the gusts left out
  const s = body?.shot;
  drop.visible = !!s?.lob && !body.dead && !me.fly;
  if (!drop.visible) return;
  let { x, y, z, v: [[vx, vy, vz]] } = throws();
  for (let t = 0; t < (s.life ?? 4) && !blocked(x, y, z) && !struck(x, y, z).length; t += 1 / 120) { vy -= s.fall / 240; x += vx / 120; y += vy / 120; z += vz / 120; vy -= s.fall / 240; } // 120 steps a second: ≈ 0.15 m, the throws' own step
  drop.position.set(x, Math.max(y, floor(x, z)) + 0.05, z);
  drop.material.color.setHex(s.burst ?? 0xffffff);
};
// a limb's tint on the doll: iced pale blue, burning its goo's colour flickering, worn yellow then red throbbing, a white flash on each hit; none when whole
const limbTint = (p, j, t) => { const u = p.userData, k = (u.hp ?? 1) / (u.full ?? 1); return blink[j] > 0 ? ["#ffffff", Math.min(1, blink[j] * 6)] : u.frozen > 0 ? ["#BFEFFF", 0.65] : u.burn > 0 ? [`#${u.goo.getHexString()}`, 0.45 + 0.2 * Math.sin(t * 14)] : k <= 0.3 ? ["#FF3B3B", 0.55 + 0.15 * Math.sin(t * 9)] : k <= 0.6 ? ["#FFC93C", 0.42] : null; };
const dollCv = Object.assign($("#doll"), { width: DOLL[0], height: DOLL[1] }), dg = dollCv.getContext("2d"), scratch = Object.assign(document.createElement("canvas"), { width: DOLL[0], height: DOLL[1] }), sg = scratch.getContext("2d"), blink = Array(6).fill(0), wasHp = [], bar = vie.querySelector(".bar");
let shownCard = null, lag = 1, hold = 0, lastLife = 0, dollT = 0, dollKey = "";
const wrote = new Map(), put = (key, v, f) => { if (wrote.get(key) !== v) { wrote.set(key, v); f(v); } }; // the life card's DOM written only when it changes (06/12: rewritten every frame, a style and layout pass each time on the laptop)
const card = (dt) => {
  const life = Math.max(0, body.life), full = body.build.life, k = life / full;
  if (body.card !== shownCard || body.build.life !== Number(vie.dataset.full)) {
    shownCard = body.card; vie.dataset.full = full; lag = k; lastLife = life;
    vie.style.setProperty("--hue", body.card.hue);
    vie.querySelector(".nick").textContent = body.card.nick;
    vie.querySelector(".tag").textContent = `${body.card.name} · ${body.build.name}`;
    vie.querySelector(".btn svg").outerHTML = DO_ICON[body.card.name];
    bar.style.width = `${full * 1.7}px`; bar.style.setProperty("--tick", `${10 * 1.7}px`); // a notch every 10 life
  }
  if (life < lastLife - 0.01) { hold = 0.5; vie.classList.remove("ouch"); void vie.offsetWidth; vie.classList.add("ouch"); }
  lastLife = life;
  if (k >= lag) lag = k; else if ((hold -= dt) < 0) lag = Math.max(k, lag - dt * 0.7); // the lost life stays pale a moment, then drains
  put("fill", `${(k * 100).toFixed(1)}%`, (v) => (bar.querySelector(".fill").style.width = v));
  put("lag", `${(lag * 100).toFixed(1)}%`, (v) => (bar.querySelector(".lag").style.width = v));
  put("state", k > 0.5 ? "ok" : k > 0.25 ? "mid" : "low", (v) => (vie.dataset.state = v));
  put("num", `${Math.ceil(life)}<small> / ${full}</small>`, (v) => (vie.querySelector(".num").innerHTML = v));
  const tf = turf(body); put("terre", tf + (tf === "home" ? (owners[cellAt(me.x, me.z)?.zone]?.home === body.card.home && HOMES[body.card.home][0] !== cellAt(me.x, me.z)?.zone ? "Conquis · ×1,25" : "Chez soi · ×1,25") : tf === "far" ? "Terre adverse · ×0,85" : ""), (v) => { const terre = vie.querySelector(".terre"); terre.className = `terre ${tf}`; terre.textContent = v.slice(tf.length); });
  // the doll: legs, torso, arms, head, each its own picture, tinted; a lost limb left out, its stump on the torso
  const d = dollOf(body.card), live = liveDoll(d), ps = body.limbs;
  dollT += dt;
  const tints = [4, 5, 1, 3, 2, 0].map((j) => { const p = ps[j], hp = p.userData.hp ?? 1; if (!inBody(p)) return false; if (hp < (wasHp[j] ?? hp) - 1) blink[j] = 0.16; wasHp[j] = hp; blink[j] -= dt; return limbTint(p, j, dollT); }); // a blow, not a burn's slow ticks
  const key = body.card.name + body.dollSig + tints.map((t, k) => (t === false ? "x" : t ? t[0] + t[1].toFixed(2) : "") + k).join();
  if (key === dollKey) return; // nothing changed: the doll left as it is (06/12: recomposed every frame under its drop-shadow, the bulk of the life card's cost on the laptop)
  dollKey = key;
  dg.clearRect(0, 0, ...DOLL);
  [4, 5, 1, 3, 2, 0].forEach((j, k) => {
    const p = ps[j], tint = tints[k];
    if (tint === false) return; // a lost limb: gone from the doll, its stump on the torso says it (user 01/12: no blinking ghost)
    sg.globalCompositeOperation = "source-over"; sg.globalAlpha = 1;
    sg.clearRect(0, 0, ...DOLL);
    sg.drawImage(live[j], 0, 0);
    if (tint) { sg.globalCompositeOperation = "source-atop"; sg.globalAlpha = tint[1]; sg.fillStyle = tint[0]; sg.fillRect(0, 0, ...DOLL); }
    dg.drawImage(scratch, 0, 0);
  });
  dg.globalAlpha = 1;
};

const screen = (dt) => {
  hud.style.display = me.fly ? "none" : ""; // a fixed camera for the views: no HUD
  vie.style.display = body ? "" : "none";
  if (body && !hudOff.has("vie")) card(dt);
  const s = body?.shot ?? DISC, armed = !body || (!body.dead && (body.arms.some((a) => a.parent) || s.mouth));
  $("#aim .yes").style.display = armed ? "" : "none";
  $("#aim .no").style.display = armed || body?.dead ? "none" : ""; // dead: the death cam, no crosshair at all
  ringEl.setAttribute("stroke-dashoffset", away >= 3 ? 1 : ready / (s.every / (body?.build.rate ?? 1) / (boon(body, "rafale") ? POWER.rafale : 1))); // full when it can throw again
  $("#aim .hit").style.opacity = touched > 0 ? 1 : 0;
  if ((touched -= dt) <= 0) aimEl.classList.remove("kill");
  if (came && (came.t -= dt) > 0) { wedge.style.opacity = Math.min(1, came.t); wedge.style.transform = `rotate(${me.yaw - Math.atan2(me.x - came.x, me.z - came.z)}rad)`; } else wedge.style.opacity = 0;
  landing();
  if ((mapT += dt) >= 0.05 && !hudOff.has("cartes")) { mapT = 0; maps(); } // the maps at 20 Hz (06/12): nobody sees more on a map, and it costs the GPU each time
};
let mapT = 1; const hudOff = (window.hudOff = new Set()); // measuring the HUD piece by piece (scripts): the life card and its doll, the maps, not drawn
const maps = () => {
  const sm = mapper.canvas.width / 440; mapper.setTransform(sm, 0, 0, sm, 0, 0);
  world(mapper);
  if (shield.on) { const S = grande.canvas.width; grande.setTransform(S / 440, 0, 0, S / 440, 0, 0); world(grande, true); grande.setTransform(1, 0, 0, 1, 0, 0); $("#grande .temps").textContent = `Bouclier · ${Math.ceil(shield.t)} s`; }
  // the close map: the ground round the walker cut out of the same rounded picture (8 pixels = 2 m), the players near by as their faces with their names
  const k = 360 / NEAR_R, cx = Math.max(X0 + NEAR_R, Math.min(X1 - NEAR_R, me.x)), cz = Math.max(Z0 + NEAR_R, Math.min(Z1 - NEAR_R, me.z)); // no black band past the world: the map stops at its edge, the arrow leaves the centre
  const px = pres.canvas.width / 720; pres.setTransform(px, 0, 0, px, 0, 0);
  pres.imageSmoothingEnabled = true;
  pres.fillStyle = "#1a1220";
  pres.fillRect(0, 0, 720, 720);
  pres.drawImage(round, ((cx - NEAR_R - X0) / 2) * ROUND, ((cz - NEAR_R - Z0) / 2) * ROUND, NEAR_R * ROUND, NEAR_R * ROUND, 0, 0, 720, 720);
  pres.font = "800 24px system-ui, sans-serif";
  pres.textAlign = "center";
  pres.lineJoin = "round";
  sites(pres, (x, z) => [360 + (x - cx) * k, 360 + (z - cz) * k], k, true);
  for (const h of hearts) { // the hearts on the ground, under the faces; a taken one is not shown
    const u = 360 + (h.x - cx) * k, v = 360 + (h.z - cz) * k;
    if (h.gone > 0 || u < -20 || u > 740 || v < -20 || v > 740) continue;
    pres.fillStyle = "#e8263c"; pres.strokeStyle = "#241a2c"; pres.lineWidth = 1.5;
    pres.beginPath(); pres.moveTo(u, v + 12); pres.bezierCurveTo(u - 20, v - 2, u - 10, v - 18, u, v - 7); pres.bezierCurveTo(u + 10, v - 18, u + 20, v - 2, u, v + 12); pres.fill(); pres.stroke();
  }
  for (const o of boons) { // the boons, a diamond of their colour
    const u = 360 + (o.x - cx) * k, v = 360 + (o.z - cz) * k;
    if (o.gone > 0 || u < -20 || u > 740 || v < -20 || v > 740) continue;
    pres.fillStyle = BOONS[o.kind].css; pres.strokeStyle = "#241a2c"; pres.lineWidth = 1.5;
    pres.beginPath(); pres.moveTo(u, v - 12); pres.lineTo(u + 10, v); pres.lineTo(u, v + 12); pres.lineTo(u - 10, v); pres.closePath(); pres.fill(); pres.stroke();
  }
  const wu = 360 + (me.x - cx) * k, wv = 360 + (me.z - cz) * k; // the walker on the close map
  for (const b of [...folk.filter((b) => b.g.parent), ...leurres.filter((d) => d.by !== body && !mates(body, d.by))]) { // everyone shows (a mirage's fakes too, for its foes): one off the map sits on its edge, smaller, nameless, a pointer toward where it is (user, 2026-11-30: it gives the direction)
    let u = 360 + (b.x - cx) * k, v = 360 + (b.z - cz) * k; const du = u - wu, dv = v - wv, out = u < 0 || u > 720 || v < 0 || v > 720, r = out ? 40 : 58;
    if (out) { const m = r + 12, t = Math.min(du ? ((du > 0 ? 720 - m : m) - wu) / du : Infinity, dv ? ((dv > 0 ? 720 - m : m) - wv) / dv : Infinity); u = Math.max(m, Math.min(720 - m, wu + du * t)); v = Math.max(m, Math.min(720 - m, wv + dv * t)); } // on the line from the walker to it
    else { u = Math.max(r + 4, Math.min(720 - r - 4, u)); v = Math.max(r + 4, Math.min(720 - r - 30, v)); } // half out: kept whole against the edge, on the side it comes from
    const dead = !!b.dead;
    if (out) { const a = Math.atan2(dv, du); pres.globalAlpha = dead ? 0.6 : 1; pres.beginPath(); pres.moveTo(u + Math.cos(a) * (r + 11), v + Math.sin(a) * (r + 11)); pres.lineTo(u + Math.cos(a + 0.5) * (r - 2), v + Math.sin(a + 0.5) * (r - 2)); pres.lineTo(u + Math.cos(a - 0.5) * (r - 2), v + Math.sin(a - 0.5) * (r - 2)); pres.closePath(); pres.fillStyle = dead ? "#8a8a8a" : b.card.hue; pres.fill(); pres.globalAlpha = 1; } // the pointer: grey for the dead, as the grey filter made it
    pres.drawImage(faceDisc(b.card, dead, r, px), u - r - 2, v - r - 2, 2 * r + 4, 2 * r + 4);
    if (!out) { const t = nameTag(b.card.nick, dead, px), w = t.width / px; pres.drawImage(t, u - w / 2, v + r - 4, w, 34); }
  }
  { // the walker: the world map's arrow, outlined, a gold ring pulsing (user 02/12: « plus grosse par consistance »); 720 units shown at 360 px against the world map 440 at 170: ×1.25 shows it the same size
    const s = 1.25, pulse = (performance.now() / 900) % 1;
    pres.save(); pres.translate(wu, wv);
    pres.beginPath(); pres.arc(0, 0, s * (18 + 22 * pulse), 0, 7); pres.lineWidth = s * 3; pres.strokeStyle = `rgba(255, 224, 64, ${(1 - pulse) * 0.9})`; pres.stroke();
    pres.rotate(-me.yaw); pres.scale(s, s); pres.lineJoin = "round";
    pres.beginPath(); pres.moveTo(0, -22); pres.lineTo(15, 15); pres.lineTo(0, 7); pres.lineTo(-15, 15); pres.closePath();
    pres.lineWidth = 7; pres.strokeStyle = "#241a2c"; pres.stroke(); pres.lineWidth = 3.5; pres.strokeStyle = "#fff"; pres.stroke(); pres.fillStyle = "#FFE040"; pres.fill();
    pres.restore();
  }
  gem(pres, (x, z) => [360 + (x - cx) * k, 360 + (z - cz) * k], true);
  pres.setTransform(1, 0, 0, 1, 0, 0);
};
// ---- the species' actions (especes.js card.action), E or the right button, each on its own cooldown; on the folk for now, the bots will use them on the walker later
const ACTS = { Morse: 10, Manchot: 10, Fennec: 12, Varan: 10, Bouquetin: 8, Chouette: 10, Grenouille: 10, Lapin: 10 }; // seconds to wait again (the spells, 02/12: a held foe is worth a longer wait)
let acted = 0, rush = null, arme2T = 0; // the cooldowns left (E, R); the ibex's charge under way
const waves = [], flames = [], waveGeo = new THREE.RingGeometry(0.8, 1, 32).rotateX(-Math.PI / 2);
const wave = (x, y, z, color, r) => { const m = new THREE.Mesh(waveGeo, new THREE.MeshBasicMaterial({ color, transparent: true, depthWrite: false, side: THREE.DoubleSide })); m.position.set(x, y, z); scene.add(m); waves.push({ m, r, t: 0 }); }; // a ring spreading over the ground in half a second
const ahead = () => [-Math.sin(me.yaw), -Math.cos(me.yaw)];
const foes = (r, cone = Math.PI) => { const [fx, fz] = ahead(); return folk.filter((b) => { const dx = b.x - me.x, dz = b.z - me.z, d = Math.hypot(dx, dz); return b.g.parent && !b.dead && !mates(body, b) && d < r && (d < 0.5 || (dx * fx + dz * fz) / d >= Math.cos(cone)); }); };
const aimed = (r) => { const [fx, fz] = ahead(), eye = { x: me.x, z: me.z, g: { position: { y: me.eye - 1.05 } }, height: 1.5 }; let best = null, top = Math.cos(0.2); for (const b of foes(r)) { const dx = b.x - me.x, dz = b.z - me.z, c = (dx * fx + dz * fz) / (Math.hypot(dx, dz) || 1); if (c > top && sees(eye, { x: b.x, z: b.z, y: b.g.position.y, height: b.height })) { top = c; best = b; } } return best; }; // the one nearest the crosshair, within 11°, in sight: a wall between parries (user 03/12), as for the bots
const blow = (b, kind, damage, vx = 0, vz = 0, by, mort = PAR_TYPE[kind], power = (by ?? body)?.build.power ?? 1) => { // fire burns the legs; by: a bot, none for the walker
  if (b.net && (by ?? body)) envoie({ t: "H", k: idx((by ?? body).card), v: idx(b.card), w: kind, d: r2(damage), vx: r2(vx), vz: r2(vz), m: mort, p: r2(power) }); // a puppet: its owner's machine takes the blow (here only the wound shows)
  wound({ b, part: kind === "melt" ? b.legs.find((l) => l.parent && !l.userData.gone) ?? b.torso : b.torso, point: b.torso.getWorldPosition(new THREE.Vector3()), normal: UP }, { s: { kind, damage, goo: 0xff6a1f, mort }, power, from: by, vx, vy: 0, vz });
};
const shove = (b, v, stun, dx = b.x - me.x, dz = b.z - me.z, by = body) => { // the walker shoved by a bot: thrown back (into lava or the void if it lies that way), stuck where it stands
  const d = Math.hypot(dx, dz) || 1;
  if (b.dead || mates(by, b) || (b === body && shield.on)) return;
  if (b.net) return void (by && envoie({ t: "S", k: idx(by.card), v: idx(b.card), sv: r2(v), st: r2(stun), dx: r2(dx), dz: r2(dz) })); // its owner's machine throws it
  b.by = by; b.byT = clock;
  if (b === body) { const g = body.sort?.k === "glacon" ? 2.2 : 1; if (v && !flight) knock((dx / d) * v * g, (dz / d) * v * g); if (stun > 0.5 && !(me.stun > 0)) sons.joue("etoiles"); me.stun = Math.max(me.stun ?? 0, stun); return; }
  b.push = { x: (dx / d) * v, z: (dz / d) * v }; b.stun = Math.max(b.stun ?? 0, stun); sore.add(b);
};
const dust = (x, z, color, n, spread = 3) => spark(x, floor(x, z) + 0.2, z, color, n, spread);
// ---- the funny powers (user 02/12: « faire grossir l'adversaire, le faire danser… »): an E action casts a spell on its target for a few seconds.
// Only the target's owner casts it (event F); elsewhere its puppet shows it from 3 bits of its flags. What moves (the spin, the run, the bounces) comes with its position
const SORTS = { danse: 3, gonfle: 6, glacon: 4, piment: 3, boule: 3, hypnose: 4 }, SORTK = Object.keys(SORTS); // seconds; the flags carry index + 1
const CALE = new Set(["danse", "glacon", "boule", "broche"]), GONFLE = new THREE.Vector3(2.1, 1.5, 2.1); // held: no step, no throw, no action; swollen this much
// the card of a spell for the one it hits (user 03/12: « faut pas que ça sorte du chapeau », « pas trop intrusif »): who cast it, what it does, the way out;
// 4 s, low on the screen over the feats' cards, the aim left clear; a new one takes the place of the last
const SUBI = { danse: ["te fait danser", "3 s sans bouger ni tirer"], gonfle: ["t'a gonflé comme un ballon", "saute pour te dégonfler"], glacon: ["t'a changé en glaçon", "tape Espace pour casser la glace"], piment: ["t'a fait croquer un piment", "tu ne peux plus t'arrêter, sauf dans l'eau"], boule: ["t'a mis en boule", "ça rebondit 3 fois"], hypnose: ["t'a hypnotisé", "gauche et droite inversées 4 s"], chapeau: ["a pris ta place", "un coup de chapeau, et te voilà à sa place"], poupee: ["te plante des épingles à distance", "6 épingles : cache-toi derrière un mur"], ecureuil: ["t'a lancé un écureuil enragé", "saute pour t'en débarrasser"],
  dentier: ["t'a lâché son dentier à remontoir", "saute pour t'en débarrasser"], poussins: ["t'envoie ses bébés manchots", "fuis-les : un câlin gèle, le coup suivant casse le membre"], cactus: ["te fait un câlin de cactus", "6 serrages : ton bouclier (M) le repousse"],
  broche: ["t'a mis à la broche", "tu tournes sur les braises"], fromages: ["t'envoie une avalanche de fromages", "écarte-toi de leur chemin"], plume: ["fait de toi une œuvre d'art", "6 croquis, signés Houhou"] };
const subi = (k, by, titre = by?.card?.action.split(" :")[0]) => { // titre: the second weapons' name
  if (!by?.card || !SUBI[k]) return;
  $("#exploits .subi")?.remove(); grisFlash(0.4); // short: the spell taken asks for a move (jump, Space), the world must stay readable
  const [did, how] = SUBI[k], el = document.createElement("div");
  el.className = "carte subi"; el.style.cssText = `--hue:${by.card.hue}`;
  el.innerHTML = `<span class="rieur"><img src="${faceUrl(by.card)}"></span><div class="txt"><span class="titre">${titre} !</span><span class="dit"><b>${by.card.nick}</b> ${did}</span><em>${how}</em></div>`;
  $("#exploits").prepend(el);
  setTimeout(() => el.classList.add("out"), 4000); setTimeout(() => el.remove(), 4350);
};
const iceGeo = new THREE.IcosahedronGeometry(1, 1), icePos = iceGeo.attributes.position; // a chunk of ice, big facets knocked about by hand, not a ball
for (let i = 0; i < icePos.count; i++) { const k = 0.85 + 0.3 * Math.abs(Math.sin(icePos.getX(i) * 7.1 + icePos.getY(i) * 3.7 + icePos.getZ(i) * 5.3)); icePos.setXYZ(i, icePos.getX(i) * k, icePos.getY(i) * k, icePos.getZ(i) * k); } // the same corner shared by its faces moves as one
iceGeo.computeVertexNormals();
const iceMat = new THREE.MeshStandardMaterial({ color: 0xc4ecff, emissive: 0x1e4a66, transparent: true, opacity: 0.62, roughness: 0.12, flatShading: true, depthWrite: false });
const glaces = new THREE.Scene().add(new THREE.HemisphereLight(0xffffff, 0x7f97ad, 1.6), (() => { const l = new THREE.DirectionalLight(0xffffff, 1.8); l.position.copy(SUN); return l; })()); // drawn after the smooth heroes, or the hero inside covers its ice
const ou = (b) => (b === body ? { x: me.x, y: me.y, z: me.z } : { x: b.x, y: b.g.position.y, z: b.z });
// where a body's sound comes from: one's own at the ear, the others where they stand (function: hoisted, the throws come before this line)
function oreille(b) { return !b || b === body ? null : { x: b.x, y: (b.gy ?? b.g?.position.y ?? 0) + 1, z: b.z }; }
// the world's life heard: every 0.35 s one beast drawn at random, heard if within 35 m (the birds high up from farther)
let chantT = 0;
function chante(dt) {
  if ((chantT -= dt) > 0) return;
  chantT = 0.35;
  const l = [[magpies, "pie"], [pigeons, "pigeon"], [robins, "rougegorge"], [penguins, "manchot"], [vultures.flatMap((v) => v.list), "vautour"], [eagles.flatMap((v) => v.list), "aigle"], [squirrels, "ecureuil"], [rats, "rat"], [cats, "chat"], [bees, "abeille"], [fishes, "poisson"], [moles, "taupe"], [marmots, "marmotte"], [stoats, "hermine"], [scorpions, "scorpion"]][Math.floor(Math.random() * 15)];
  const m = l[0][Math.floor(Math.random() * l[0].length)], p = m?.g?.parent && m.g.position, haut = l[1] === "vautour" || l[1] === "aigle";
  if (p && (p.x - camera.position.x) ** 2 + (p.z - camera.position.z) ** 2 < (haut ? 60 : 35) ** 2) sons.joue(l[1], p, { ecart: 1.5, ref: haut ? 25 : 4 });
}
const fumee = (b) => { const p = ou(b); spark(p.x, p.y + (b.height ?? 1.5) * 0.5, p.z, 0xf4f0e6, 26, 1.8); };
const sortF = (b) => (b?.sort ? (SORTK.indexOf(b.sort.k) + 1) << 3 : 0);
const sortDe = (b) => (b.net ? SORTK[(((b.netF ?? 0) >> 3) & 7) - 1] ?? null : b.sort?.k ?? null);
const leurres = [];
const creve = (d) => { fumee(d); d.g.removeFromParent(); leurres.splice(leurres.indexOf(d), 1); };
const ensorcele = (b, k, by = body) => {
  if (!b || b.dead || !by || b === by || mates(by, b) || (b === body && shield.on)) return;
  sons.joue(`sort.${k}`, oreille(b));
  if (b.leurre) return creve(b);
  if (b.net) return void envoie({ t: "F", k: idx(by.card), v: idx(b.card), s: SORTK.indexOf(k) }); // its owner's machine casts it
  b.sort = { k, t: SORTS[k], n: 3, a: b === body ? me.yaw : b.g.rotation.y };
  Object.assign(b, { by, byT: clock }); // pushed to its death while under it: the caster's
  if (b === body) subi(k, by);
};
// the fennec's mirage (user 03/12): two more of it, drawn with its own smooth body, its pose and its wounds; it takes one of the three spots at random, the fakes copy its every step.
// Its owner picks and moves; the others get the fakes' spots in its A event (m), DELAI ms late like its puppet. One shot near a fake, and puff
const sosie = (b, x, z) => { const n = build(SPECIES.find((f) => f.card === b.card)), p = ou(b), gy = groundAt(x, z, p.y); n.g.position.set(x, gy, z); scene.add(n.g); leurres.push({ ...n, leurre: true, by: b, x, z, gy, t: 6, u: 0, ox: p.x, oz: p.z }); };
const mirage = (b, fx, fz, m) => {
  sons.joue("sort.mirage", oreille(b));
  if (m) return void m.forEach(([x, z]) => sosie(b, x, z)); // elsewhere: where its owner put them
  const p = ou(b), spots = [[p.x, p.z]];
  for (const s of [-1, 1]) for (const r of [2.6, 1.4, 0]) { const x = p.x + fz * s * r, z = p.z - fx * s * r; if (!r || (!deep(x, z) && can(x, z, p.y, b))) { spots.push([x, z]); break; } } // side by side, inside walls never
  const [mine] = spots.splice(Math.floor(Math.random() * 3), 1);
  fumee(b);
  if (mine[0] !== p.x || mine[1] !== p.z) poser(b, mine[0], mine[1], p.y);
  spots.forEach(([x, z]) => sosie(b, x, z));
  b.mir = spots.flat().map(r2);
};
const avecMir = (b, e) => { if (b.mir) { e.m = b.mir; b.mir = null; } return e; }; // the fakes' spots, with the action's event
window.leurres = leurres; window.shots = shots; window.sons = sons; // for the checks
// the rabbit's hat: a puff, and the two swap places (each moved by its owner)
const poser = (b, x, z, from) => { if (b === body) { Object.assign(me, { x, z, y: groundAt(x, z, from), vx: 0, vz: 0, vy: 0 }); flight = null; } else { b.gy = groundAt(x, z, from); Object.assign(b, { x, z, path: null }); b.g.position.set(x, b.gy, z); } fumee(b); };
const troque = (a, b) => {
  if (!b || b.dead || mates(a, b) || (b === body && shield.on)) return;
  sons.joue("sort.chapeau", oreille(a));
  const A = ou(a), B = ou(b);
  if (b.leurre) return void (poser(a, B.x, B.z, B.y), creve(b));
  poser(a, B.x, B.z, B.y);
  if (b.net) envoie({ t: "W", k: idx(a.card), v: idx(b.card), x: r2(A.x), y: r2(A.y), z: r2(A.z) });
  else { poser(b, A.x, A.z, A.y); Object.assign(b, { by: a, byT: clock }); if (b === body) subi("chapeau", a); }
};
const vus = new Set(); // the bodies showing a spell
const montre = (b, k) => { // the look as it comes and goes, on every machine
  const was = b.vuSort ?? null;
  if (k === was) return;
  if (was === "gonfle") { b.g.scale.copy(b.g0); b.height = b.h0; }
  if (was === "glacon") b.glace?.removeFromParent();
  if (was === "boule") b.g.rotation.x = 0;
  if (k === "gonfle") { b.g0 = b.g.scale.clone(); b.h0 = b.height; b.g.scale.multiply(GONFLE); b.height *= GONFLE.y; } // round as a balloon: wider than tall
  if (k === "glacon") glaces.add((b.glace ??= new THREE.Mesh(iceGeo, iceMat)));
  if (!b.dead) fumee(b);
  b.vuSort = k;
  if (k) vus.add(b); else vus.delete(b);
};
const NOTES = [0xff6fd0, 0xffe14a, 0x5ce05c, 0x3e8bff];
kit.ticks.push((dt) => {
  for (const b of vus) if (b !== body && !folk.includes(b)) montre(b, null); // gone from the game under a spell
  for (const b of [body, ...folk]) {
    if (!b) continue;
    if (b.sort && (b.dead || (b.sort.t -= dt) <= 0)) b.sort = null;
    const k = b.dead || (b.net && b.g.userData.cache) ? null : sortDe(b);
    montre(b, k);
    if (!k) continue;
    const p = ou(b), y = b === body ? me.y : b.g.position.y, h = b.height, yaw = b.g.rotation.y;
    if (k === "glacon") { b.glace.position.set(p.x, y + h * 0.36, p.z); b.glace.scale.set(h * 0.4, h * 0.42, h * 0.4); }
    if (k === "danse" && Math.random() < dt * 6) spark(p.x + (Math.random() - 0.5) * 0.8, y + h + 0.2, p.z + (Math.random() - 0.5) * 0.8, NOTES[Math.floor(Math.random() * 4)], 1, 0.7); // confetti round the dancer
    if (k === "piment" && Math.random() < dt * 16) for (const s of [-1, 1]) spark(p.x + Math.cos(yaw) * 0.2 * h * s, y + h * 0.9, p.z - Math.sin(yaw) * 0.2 * h * s, 0xa8a8a8, 1, 0.5); // smoke from the ears
    if (k === "hypnose" && Math.random() < dt * 24) { const a = clock * 9, s = Math.random() < 0.5 ? 0 : Math.PI; spark(p.x + Math.cos(a + s) * 0.35, y + h + 0.1, p.z + Math.sin(a + s) * 0.35, s ? 0xffffff : 0xb07cff, 1, 0.05); } // a spiral over the head
    if (k === "boule") b.g.rotation.x += dt * 11; // rolled up, tumbling
    if (k === "piment" && b.sort && (wet(p.x, p.z, y) || RISK.water.has(cellAt(p.x, p.z)))) { b.sort.t = 0; spark(p.x, y + h * 0.9, p.z, 0xf4f0e6, 20, 1.5); } // in the water: put out, a puff of steam
    if (k === "glacon" && b.sort && b !== body && !b.net) b.sort.t -= dt * 0.5; // a bot cracks its ice as a player taps Space
    if (b.net || b === body || !b.sort || compte > 0) continue;
    const s = b.sort, gy = b.gy ?? floor(b.x, b.z); // a bot's: moved here, after its own tick
    if (k !== "gonfle" && k !== "hypnose") { b.reload = Math.max(b.reload ?? 0, 0.3); Object.assign(b, { state: "pause", t: Math.max(b.t ?? 0, 0.1), v: 0 }); }
    if (k === "gonfle") { // afloat, and hopping its air out as a player jumps it out: a second per landing
      const j = Math.max(0, (s.j = (s.j ?? -0.3 - Math.random() * 0.6) + dt)) / 0.55;
      b.g.position.y = gy + 0.45 + Math.sin(clock * 3) * 0.1 + 2.8 * j * (1 - j);
      if (j >= 1) { s.j = -0.4 - Math.random() * 1.0; s.t -= 1; spark(p.x, gy + h, p.z, 0xffffff, 12, 1.5); }
    }
    if (k === "broche") { s.a += dt * 6; b.g.rotation.y = s.a; }
    if (k === "danse") { s.a += dt * 7; b.g.rotation.y = s.a; b.g.position.y = gy + Math.abs(Math.sin(s.t * 9)) * 0.3; stand(b, (b.u += dt * 3), 1); }
    if (k === "piment") {
      const x = b.x + Math.sin(s.a) * 8 * dt, z = b.z + Math.cos(s.a) * 8 * dt;
      if (b.ok(x, z)) { b.gy = groundAt(x, z, gy); Object.assign(b, { x, z }); } else s.a += Math.PI * (0.6 + Math.random() * 0.8); // a wall: off another way, still running
      b.h = s.a; b.g.position.set(b.x, b.gy, b.z); b.g.rotation.y = s.a; stand(b, (b.u += dt * 4), 1);
    }
    if (k === "boule") {
      if (!s.hop && s.n > 0) for (let i = 0; i < 8 && !s.hop; i++) { const a = Math.random() * 7, r = 2.5 + Math.random() * 2.5, x = b.x + Math.sin(a) * r, z = b.z + Math.cos(a) * r; if (b.ok(x, z)) { s.hop = { x0: b.x, z0: b.z, y0: gy, x, z, y: groundAt(x, z, gy), t: 0 }; s.n--; } }
      if (s.hop) { const H = s.hop, u = Math.min(1, (H.t += dt / 0.8)); Object.assign(b, { x: H.x0 + (H.x - H.x0) * u, z: H.z0 + (H.z - H.z0) * u, gy: H.y0 + (H.y - H.y0) * u }); b.g.position.set(b.x, b.gy + 8 * u * (1 - u), b.z); if (u === 1) { s.hop = null; dust(b.x, b.z, 0xb8a888, 8, 1); } }
      else if (s.n === 0) s.t = 0;
    }
  }
  for (const d of [...leurres]) { // the mirage's fakes: each step its maker takes, they take, a wall stops them; a shot near, and puff
    const o = d.by, p = ou(o);
    if ((d.t -= dt) <= 0 || o.dead || !(o === body || folk.includes(o)) || shots.some((s) => !s.leurre && Math.hypot(s.x - d.x, s.z - d.z) < 0.8 && s.y > d.gy - 0.2 && s.y < d.gy + d.height + 0.2)) { creve(d); continue; }
    const x = d.x + p.x - d.ox, z = d.z + p.z - d.oz; Object.assign(d, { ox: p.x, oz: p.z });
    if ((x !== d.x || z !== d.z) && !deep(x, z) && can(x, z, d.gy, d)) { d.gy = groundAt(x, z, d.gy); Object.assign(d, { x, z }); }
    d.lift = Math.max(0, o.g.position.y - groundAt(p.x, p.z, p.y)); // its jumps too
    d.g.position.set(d.x, d.gy + d.lift, d.z); d.g.rotation.copy(o.g.rotation); d.g.scale.copy(o.g.scale); stand(d, o.u ?? 0, 1); // the old body: its shadow only
  }
});
const givre = (a, b) => { const p = ou(a), q = ou(b); for (let k = 0; k < 14; k++) { const u = k / 13; spark(p.x + (q.x - p.x) * u, p.y + 1 + (q.y - p.y) * u, p.z + (q.z - p.z) * u, 0xdff4ff, 1, 0.3); } }; // a frost line to the one iced
const DO = {
  Morse: () => { wave(me.x, me.y + 0.15, me.z, 0xbfe8ff, 6); for (const b of foes(6)) ensorcele(b, "danse"); }, // the dance: all round, 6 m, 3 s on the spot
  Manchot: () => { const b = aimed(16); if (!b) return false; givre(body, b); ensorcele(b, "glacon"); }, // the ice block: the one in the crosshair, 16 m, held 4 s and sliding far when pushed
  Fennec: () => { const [fx, fz] = ahead(); mirage(body, fx, fz); }, // the mirage: two fakes running off
  Varan: () => { const b = aimed(14); if (!b) return false; spark(b.x, b.g.position.y + b.height, b.z, 0xff4a10, 16, 1.2); ensorcele(b, "piment"); }, // the chilli: it runs straight on 3 s, no stopping
  Bouquetin: () => { const [fx, fz] = ahead(); rush = { vx: fx * 13, vz: fz * 13, t: 0.7, hit: new Set(), once: true, on: (b) => { blow(b, "blunt", 20, fx, fz); ensorcele(b, "boule"); } }; }, // head down 13 m/s, the first met rolled up, bouncing 3 times
  Chouette: () => { const [fx, fz] = ahead(); for (let k = 0; k < 40; k++) { const d = 1 + Math.random() * 9, a = (Math.random() - 0.5) * 1.2, x = me.x + (fx * Math.cos(a) - fz * Math.sin(a)) * d, z = me.z + (fz * Math.cos(a) + fx * Math.sin(a)) * d; spark(x, me.eye - 0.5 + Math.random(), z, k % 2 ? 0xb07cff : 0xffffff, 1, 3); } for (const b of foes(10, 0.6)) ensorcele(b, "hypnose"); }, // the hypnosis: 10 m and 70° wide, left and right swapped 4 s
  Grenouille: () => { const b = aimed(14); if (!b) return false; ensorcele(b, "gonfle"); }, // the swelling: the one in the crosshair, 14 m, huge and slow 6 s
  Lapin: () => { const b = aimed(20); if (!b) return false; troque(body, b); }, // the hat: swapped with the one in the crosshair, 20 m
};
const act = () => {
  if (!body || body.dead || me.fly || flight || acted > 0 || rush || shield.on || CALE.has(body.sort?.k)) return;
  fp.deed = 0; // the left paw goes with it, even at nobody
  const r = { Manchot: 16, Varan: 14, Grenouille: 14, Lapin: 20 }[body.card.name], c = r ? aimed(r) : null, [fx, fz] = ahead(); // the target, for the other machines' eyes
  if (DO[body.card.name]() !== false) { acted = ACTS[body.card.name]; envoie(avecMir(body, { t: "A", k: idx(body.card), fx: r2(fx), fz: r2(fz), c: c ? idx(c.card) : -1 })); } // nobody in the crosshair: nothing spent
};
addEventListener("keydown", (e) => e.code === "KeyE" && !e.repeat && act());
// Space: a jump (user 2026-11-30), 1 m for most; as their cards say, the frog jumps high, the rabbit bounds, the owl glides down slowly. One leg: a small hop; none: no jump
const LEAP = { Grenouille: 1.35, Lapin: 1.2 }, GRAVITY = 22;
addEventListener("keydown", (e) => {
  if (e.code !== "Space") return;
  e.preventDefault();
  const S = body?.dead ? null : body?.sort;
  if (S?.k === "glacon" && !e.repeat) { S.t -= 0.5; sons.joue("glacon.casse"); spark(me.x, me.y + body.height * 0.5, me.z, 0xdff4ff, 10, 2); return; } // iced: each press cracks it half a second off
  const legs = body ? body.legs.filter((l) => l.parent).length : 2;
  if (e.repeat || me.vy || me.fly || flight || rush || legs === 0 || body?.dead || me.stun > 0 || shield.on || CALE.has(body?.sort?.k)) return;
  me.vy = 6.6 * (LEAP[body?.card.name] ?? 1) * (legs === 1 ? 0.6 : 1) * (boon(body, "plume") ? POWER.plume : 1);
  sons.joue("saut");
  if (S?.k === "gonfle") { S.t -= 1; sons.joue("degonfle"); spark(me.x, me.y + body.height, me.z, 0xffffff, 12, 1.5); } // swollen: each jump lets a second of air out
});
window.act = act;
const actLine = vie.querySelector(".act");
kit.ticks.push((dt) => {
  if (!body || body.dead) rush = null;
  acted = Math.max(0, acted - dt);
  if (body) { actLine.querySelector("span").textContent = body.card.action.split(" :")[0]; actLine.style.setProperty("--cd", acted / ACTS[body.card.name]); actLine.querySelector(".sec").textContent = acted > 0 ? Math.ceil(acted) : ""; actLine.classList.toggle("wait", acted > 0); actLine.classList.toggle("ready", acted <= 0); }
  if (rush) {
    if (Math.random() < 0.6) dust(me.x, me.z, 0xb89a70, 2, 2);
    for (const b of foes(1.4)) if (!rush.hit.has(b)) { rush.hit.add(b); rush.on(b); if (rush.once) { rush = null; break; } }
    if (rush && (rush.t -= dt) <= 0) rush = null;
  }
  for (const f of [...flames]) {
    if ((f.t -= dt) <= 0) { flames.splice(flames.indexOf(f), 1); continue; }
    if (Math.random() < dt * 25) spark(f.x + (Math.random() - 0.5) * 0.7, floor(f.x, f.z) + 0.1, f.z + (Math.random() - 0.5) * 0.7, [0xffd040, 0xff8a20, 0xff4a10][Math.floor(Math.random() * 3)], 2, 2.2); // the ground charred, the flames rising off it
    if (!f.vu) for (const b of [...folk, body]) if (b && b !== f.by && (b === body || b.g.parent) && !b.dead && !(b.singe > 0) && !(b === body && (me.fly || flight)) && Math.hypot((b === body ? me : b).x - f.x, (b === body ? me : b).z - f.z) < 0.9) { b.singe = 0.5; blow(b, "melt", 5, 0, 0, f.by === body ? undefined : f.by); }
  }
  me.stun = Math.max(0, (me.stun ?? 0) - dt);
  if (body) body.singe = (body.singe ?? 0) - dt;
  for (const b of folk) {
    b.singe = (b.singe ?? 0) - dt;
    if (!(b.stun > 0) || b.dead) continue;
    b.stun -= dt;
    Object.assign(b, { state: "pause", t: Math.max(b.t, 0.1), v: 0 });
    b.reload = Math.max(b.reload ?? 0, 0.3); // stunned, it throws nothing
    if (Math.random() < dt * 5) spark(b.x, b.g.position.y + b.height + 0.15, b.z, 0xffe14a, 1, 0.6); // stars round the head
  }
  for (const w of [...waves]) { w.t += dt; w.m.scale.setScalar(0.5 + (w.r * w.t) / 0.5); w.m.material.opacity = 1 - w.t / 0.5; if (w.t >= 0.5) { scene.remove(w.m); w.m.material.dispose(); waves.splice(waves.indexOf(w), 1); } }
});
// ---- the bots' actions: the same eight spells, at the foe a bot fights (the walker too), each when it pays: the dance close, the aimed ones at what it sees
const foesNear = (b, r, cone = Math.PI, h = b.h) => foesOf(b).filter((o) => { const dx = o.x - b.x, dz = o.z - b.z, d = Math.hypot(dx, dz); return d < r && (d < 0.5 || (dx * Math.sin(h) + dz * Math.cos(h)) / d >= Math.cos(cone)); });
const hurl = (b, o, kind, damage, v, stun) => { blow(o.who, kind, damage, 0, 0, b); shove(o.who, v, stun, o.x - b.x, o.z - b.z, b); };
const BOT_DO = {
  Morse: (b, t, d) => { if (d > 6) return false; wave(b.x, b.g.position.y + 0.15, b.z, 0xbfe8ff, 6); for (const o of foesNear(b, 6)) ensorcele(o.who, "danse", b); },
  Manchot: (b, t, d) => { if (d > 16 || !b.sees) return false; givre(b, t.who); ensorcele(t.who, "glacon", b); },
  Fennec: (b, t, d, to) => { if (d > 20) return false; mirage(b, Math.sin(to), Math.cos(to)); },
  Varan: (b, t, d) => { if (d > 14 || !b.sees) return false; spark(t.x, t.y + t.height, t.z, 0xff4a10, 16, 1.2); ensorcele(t.who, "piment", b); },
  Bouquetin: (b, t, d, to) => { if (d > 11 || !b.sees) return false; const fx = Math.sin(to), fz = Math.cos(to); b.rush = { vx: fx * 13, vz: fz * 13, t: 0.7, hit: new Set(), once: true, on: (o) => { blow(o.who, "blunt", 20, 0, 0, b); ensorcele(o.who, "boule", b); } }; },
  Chouette: (b, t, d, to) => { if (d > 10 || !b.sees) return false; for (let k = 0; k < 40; k++) { const r = 1 + Math.random() * 9, a = to + (Math.random() - 0.5) * 1.2; spark(b.x + Math.sin(a) * r, b.g.position.y + b.height * 0.6 + Math.random(), b.z + Math.cos(a) * r, k % 2 ? 0xb07cff : 0xffffff, 1, 3); } for (const o of foesNear(b, 10, 0.6, to)) ensorcele(o.who, "hypnose", b); },
  Grenouille: (b, t, d) => { if (d > 14 || !b.sees) return false; ensorcele(t.who, "gonfle", b); },
  Lapin: (b, t, d) => { if (d > 20 || d < 5 || !b.sees) return false; troque(b, t.who); },
};
kit.ticks.push((dt) => {
  for (const b of folk) {
    if (!b.g.parent) continue;
    if (b.dead) { b.rush = null; continue; }
    if (b.rush) {
      const x = b.x + b.rush.vx * dt, z = b.z + b.rush.vz * dt;
      if (b.ok(x, z)) { Object.assign(b, { x, z, h: Math.atan2(b.rush.vx, b.rush.vz) }); b.gy = groundAt(x, z, b.gy); b.g.position.set(x, b.gy, z); } else b.rush.t = 0; // a wall stops it
      if (Math.random() < 0.6) dust(b.x, b.z, 0xb89a70, 2, 2);
      for (const o of foesNear(b, 1.4)) if (!b.rush.hit.has(o.who)) { b.rush.hit.add(o.who); b.rush.on(o); if (b.rush.once) { b.rush.t = 0; break; } }
      if ((b.rush.t -= dt) <= 0) b.rush = null;
    }
  }
});
// ---- the second weapons (user 05/12: « essaies la poupée vaudou et le lancé d'écureuil »), key R, a long wait: one blow to place. Meant to be unlocked by the species' mastery; open to its species for the trial.
// Every machine plays it from the R event, pins and bites alike; the victim's own machine takes the harm (wound on a puppet only shows it); the squirrel shaken off by the target's jumps as each machine sees them
const ARME2 = { Lapin: { w: 0, nom: "Poupée vaudou", every: 20, r: 30, vise: "la poupée" /* 6 pins × 6 pierce, the head ×2 */ }, Grenouille: { w: 1, nom: "Écureuil enragé", every: 20, r: 22 },
  Morse: { w: 2, nom: "Dentier à remontoir", every: 20, r: 22 }, Manchot: { w: 3, nom: "Bébés manchots", every: 20, r: 26 }, Fennec: { w: 4, nom: "Cactus câlin", every: 20, r: 22 },
  Varan: { w: 5, nom: "Broche à barbecue", every: 20, r: 24, vise: "la broche" }, Bouquetin: { w: 6, nom: "Avalanche de fromages", every: 20, r: 28 }, Chouette: { w: 7, nom: "Art contemporain", every: 20, r: 26 } }; // R6 05/12: babies 3.4→4.6 m/s; a power hurts by the victim's build (`vieR`): Lapin 50 → 68 %, Grenouille 45 → 44 %
const ESSAI_R = null; // a test reload for the player's R (1 = one second; bots keep theirs), null in play
const ICO2 = [ico([["M-5-6A5 5 0 1 0 5-6A5 5 0 1 0-5-6M-4 0H4L6 10H-6Z", "#E0C090"], ["M-3.5-8L-1.5-6M-1.5-8L-3.5-6M1.5-8L3.5-6M3.5-8L1.5-6", "#3a2418", 0.6], ["M3 3L10-6", "#fff", 1.4]]), ico([["M-9 9C-11 2-5-3 0 1C1-5 7-8 9-3C11 3 5 6 2 4C3 8-2 10-9 9Z", "#C8642A"]]), ico([["M-9 0C-9-7 9-7 9 0Z", "#D8687A"], ["M-9 3C-9 9 9 9 9 3Z", "#D8687A"], ["M-4.5 0L-4 8M4.5 0L4 8", "#F2E8D0", 1.6]]), ico([["M0 10C-7 10-7 1-4-2C-6-9 6-9 4-2C7 1 7 10 0 10Z", "#A0A6AE"], ["M-4-2C-6-9 6-9 4-2C2-3-2-3-4-2Z", "#2A2A34"], ["M-1.8-5.5L-1.8-5.4M1.8-5.5L1.8-5.4", "#fff", 1.2]]),
  ico([["M-3 10V-6C-3-10 3-10 3-6V10Z", "#6E9E44"], ["M-3 2H-7V-5M3 0H7V-7", "#6E9E44", 2.4], ["M-1.4-5V-4.6M1.4-5V-4.6", "#1E1A24", 0.9]]), ico([["M0-11V11", "#B8BCC4", 1.2], ["M-3.5-6C-1-8 1-8 3.5-6V3C1 5-1 5-3.5 3Z", "#C8783A"], ["M-8 11C-7 6-3 9-1 5C1 9 5 6 8 11Z", "#FF6A1A"]]),
  ico([["M-10 5L9-1V6L-10 10Z", "#E0A838"], ["M-10 5L-2-8L9-1Z", "#F0C24A"], ["M-2-1L-2-.9M2.5 2L2.5 2.1", "#C89A30", 2]]), ico([["M9-10C2-10-6-2-7 8C-2 4 6-2 9-10Z", "#C8A070"], ["M9-10L-8 10", "#F4F0E4", 0.9], ["M-8 10L-10 12", "#B0182A", 1.6]])];
const doigt = (b) => (b === body ? ahead() : [Math.sin(b.g.rotation.y), Math.cos(b.g.rotation.y)]); // where a body faces
const POUPEE = (() => { // a burlap doll, a hand's height, stitched crosses for eyes, a little crooked (nothing ruled)
  const toile = new THREE.MeshStandardMaterial({ color: 0xc8a070, roughness: 1 }), fil = new THREE.MeshStandardMaterial({ color: 0x3a2418, roughness: 1 }), g = new THREE.Group();
  const m = (geo, mat, x, y, z, rx = 0, rz = 0) => { const o = new THREE.Mesh(geo, mat); o.position.set(x, y, z); o.rotation.set(rx, 0, rz); g.add(o); return o; };
  m(new THREE.CapsuleGeometry(0.06, 0.09, 4, 10), toile, 0, 0.12, 0).scale.set(1, 1, 0.8);
  m(new THREE.SphereGeometry(0.07, 14, 10), toile, 0.006, 0.26, 0, 0.1, -0.12).scale.set(1, 0.9, 0.85);
  for (const [x, a] of [[-0.075, 1.1], [0.078, -1.3]]) m(new THREE.CapsuleGeometry(0.022, 0.07, 3, 8), toile, x, 0.15, 0, 0, a);
  for (const [x, a] of [[-0.03, 0.15], [0.034, -0.1]]) m(new THREE.CapsuleGeometry(0.026, 0.07, 3, 8), toile, x, 0.02, 0, 0, a);
  const st = new THREE.CapsuleGeometry(0.004, 0.03, 2, 4);
  for (const x of [-0.026, 0.03]) for (const s of [-1, 1]) m(st, fil, x, 0.27, 0.058, 0, s * 0.8);
  m(new THREE.SphereGeometry(0.01, 6, 4), fil, 0.01, 0.13, 0.05); // a button
  return g;
})();
const PIN = { tige: new THREE.CylinderGeometry(0.003, 0.003, 0.11, 4).translate(0, 0.055, 0), tete: new THREE.SphereGeometry(0.013, 8, 6).translate(0, 0.11, 0), acier: new THREE.MeshStandardMaterial({ color: 0xd8dce4, metalness: 0.8, roughness: 0.3 }), rouge: new THREE.MeshStandardMaterial({ color: 0xd8203a, roughness: 0.4 }) };
const armes2 = [];
// the doll's six pins (user 05/12), always in this order and place: the head, the left arm, the right, the left leg, the right, the torso; a limb lost, its pin is not there.
// doll: where it goes in the cloth (its front, +x its left); off, tilt: on the foe, from its front, a little off its middle and off square (nothing ruled), in its side and up, a 1.5 m body's metres
// bas: an arm's, that far down it toward the hand, on the arm's own front: in the eye only the forearms show (user 05/12: seen on Glagla's short flippers, not on Moumoute's long arms)
const EPINGLES = [
  { p: (t) => t.head, doll: [0.014, 0.285, 0.057], off: [0.012, -0.03], tilt: [0.24, -0.2] }, // under the middle: the box holds the horns, the hat,
  { p: (t) => t.arms[1], doll: [0.079, 0.162, 0.021], bas: 0.6, off: [0.01, 0], tilt: [-0.32, 0.16] },
  { p: (t) => t.arms[0], doll: [-0.074, 0.141, 0.021], bas: 0.66, off: [-0.008, 0], tilt: [0.34, 0.1] },
  { p: (t) => t.legs[1], doll: [0.036, 0.034, 0.025], off: [0.006, 0.03], tilt: [-0.22, -0.26] },
  { p: (t) => t.legs[0], doll: [-0.029, 0.012, 0.025], off: [-0.004, 0.008], tilt: [0.26, 0.22] },
  { p: (t) => t.torso, doll: [0.024, 0.142, 0.047], off: [0.045, 0.055], tilt: [-0.3, 0.3] },
];
const entier = (p) => p?.parent && !p.userData.gone;
let fpVu = null; // the paws drawn in the eye last frame (render)
// where E's spot is on t (a part, a point on its skin, the way in): from its front, a little off its middle; an arm's down toward the hand, and mine, in the eye, from the camera onto the paw drawn there
const vise = (t, E) => {
  const part = E.p(t); if (!entier(part)) return null;
  const [dx, dy] = E.tilt, [fx, fz] = doigt(t), k3 = (t.height ?? 1.5) / 1.5, side = new THREE.Vector3(fz, 0, -fx), dir = new THREE.Vector3(-fx, 0, -fz).addScaledVector(side, -dx).addScaledVector(UP, -dy).normalize();
  let point = null;
  if (E.bas) { // in the arm's frame: down it is -y, its front +z
    part.updateWorldMatrix(true, false);
    box3.makeEmpty(); for (const m of flesh(part)) { m.geometry.boundingBox ?? m.geometry.computeBoundingBox(); box3.union(m.geometry.boundingBox.clone().applyMatrix4(m.matrix)); }
    const L = new THREE.Vector3(box3.getCenter(mid3).x + E.off[0] * k3, box3.max.y - (box3.max.y - box3.min.y) * E.bas, mid3.z), paw = t === body && !behind && fpVu?.paws.find((w) => w.pc === part.pc && !w.stump);
    if (paw) { const c = paw.o.worldToLocal(camera.getWorldPosition(new THREE.Vector3())); if (paw.mirror) c.x = -c.x; if (E.fpx) { const r = new THREE.Vector3(1, 0, 0).applyQuaternion(camera.quaternion).transformDirection(new THREE.Matrix4().copy(paw.o.matrixWorld).invert()); if (paw.mirror) r.x = -r.x; L.addScaledVector(r, E.fpx); } dir.subVectors(L, c).normalize().add(new THREE.Vector3(-dx * 2.4, 0.35, 0)).normalize().transformDirection(part.matrixWorld); } // the arm's front faces down on Moumoute, Fenfen // fpx: along the screen, the drawing came out cut by the forearm's edge (user 05/12)
    else dir.set(-dx, -dy, -1).transformDirection(part.matrixWorld);
    ray.set(part.localToWorld(from.copy(L)).addScaledVector(dir, -2), dir); ray.far = 4; point = ray.intersectObjects(flesh(part), false)[0]?.point;
  }
  point ??= skin(part, dir, side.multiplyScalar(E.off[0] * k3).addScaledVector(UP, E.off[1] * k3));
  return { part, point, dir };
};
const abrite = (t) => (t === body ? shield.on : t.net && t.netF & BOUCLIER);
const epingle = (a, k, vu) => { // pin k: in the doll, then, seen (vu), in the foe from its front (the same on every machine: the victim's own takes the harm, a puppet only shows it)
  const E = EPINGLES[k], t = a.t, d = new THREE.Vector3(E.tilt[0], E.tilt[1], 1).normalize();
  const pin = new THREE.Group().add(new THREE.Mesh(PIN.tige, PIN.acier), new THREE.Mesh(PIN.tete, PIN.rouge)); pin.position.fromArray(E.doll).addScaledVector(d, -0.11 / 3); pin.quaternion.setFromUnitVectors(UP, d); a.g.add(pin);
  const v = vu && !abrite(t) && vise(t, E); if (!v) return;
  sons.joue(`cri.${t.card?.name}`, oreille(t), { vol: 0.9, hauteur: 1.2 + k * 0.06, ecart: 0.25, duree: 0.4 }); // a cry at each pin, higher and higher, cut to 0.4 s: the pins come every 0.5 s (an ecart of 0.6 swallowed every other one, user 05/12)
  wound({ b: t, part: v.part, point: v.point, normal: v.dir.clone().negate() }, { s: { kind: "pierce", damage: 6 * vieR(t), mort: PAR_TYPE.pierce }, power: 1, from: a.by === body ? undefined : a.by, vx: v.dir.x, vy: v.dir.y, vz: v.dir.z, marks: [HIT.PIN], muet: true });
};
// the rabid squirrel (user 05/12: as the doll): it runs from piece to piece, the left arm, the right, the head, the left leg, the torso, the right leg, round again, a bite each, a chunk of flesh out (HIT.BITE) and a cry;
// a spot a little off the pins' each round (hashed from its count: the same on every machine), kept in the piece's frame so it follows the body
const MORSURES = [1, 2, 0, 3, 5, 4];
const VIF = new THREE.MeshStandardMaterial({ color: 0xffffff, vertexColors: true, roughness: 0.85 }); // lisse.SMOOTH's twin, never greyed: the woods' squirrels share that one, grey where the team is not at home (user 05/12: it plays, it stays in colour)
const vibre = (n, k) => { const x = Math.sin(n * 12.9898 + k * 78.233) * 43758.5453; return x - Math.floor(x) - 0.5; };
const tenu = (v) => v && { part: v.part, pl: v.part.worldToLocal(v.point.clone()), dl: v.dir.clone().transformDirection(new THREE.Matrix4().copy(v.part.matrixWorld).invert()) }; // a spot kept in its piece's frame, so it follows the body
const proie = (a, S = ACCROCHE[a.w]) => { // the next piece in S's order, still there (vibre: a little off the pins' spots each round, hashed from the count: the same on every machine)
  for (let i = 0; i < 6; i++) {
    const E = EPINGLES[S.ordre[a.k++ % 6]], n = a.k, v = vise(a.t, S.vibre ? { ...E, off: [E.off[0] + vibre(n, 1) * 0.06, E.off[1] + vibre(n, 2) * 0.08], tilt: [E.tilt[0] * 0.6 + vibre(n, 3) * 0.3, E.tilt[1] * 0.5], bas: E.bas && E.bas + vibre(n, 4) * 0.2 } : { ...E, off: [0, E.off[1]], tilt: [0, -0.08], fpx: -0.015 }); // a drawing faces straight out, centred (the torso's pin spot cut the target's side off)
    if (v) return tenu(v);
  }
  return null;
};
const sur = (c) => ({ P: c.part.localToWorld(c.pl.clone()), D: c.dl.clone().transformDirection(c.part.matrixWorld) }); // the spot, now, in the world
// a power's blow on t's spot c (every machine: the victim's own takes the harm, a puppet only shows it): its sound, bits flying, a short cry, the wound with the power's own mark; the head's ×2 undone (Glagla lost 40 of 60 to the squirrel, user 05/12)
const vieR = (t) => Math.min(1, (t.build?.life ?? 100) / 100); // R6 05/12: a power never misses, so a small one's size no longer saved it: its flat blows took half the penguin's 60 (52 → 31 % in duels); now the same share as a middle one's
const coup2 = (a, c, s, mark, son, bits) => {
  const t = a.t; if (!c || !entier(c.part) || t.dead) return null;
  const { P, D } = sur(c);
  sons.joue(son, oreille(t));
  spark(P.x, P.y, P.z, bits, 7, 1.3); if (BLEED[s.kind]) gicle(P, 5, 1.4);
  if (abrite(t)) return null;
  sons.joue(`cri.${t.card?.name}`, oreille(t), { vol: 0.9, hauteur: 1.1 + (vibre((a.k ?? 0) + (a.n ?? 0) + (c.part.pc ?? 0), 5) + 0.5) * 0.3, ecart: 0.25, duree: 0.4 });
  wound({ b: t, part: c.part, point: P, normal: D.clone().negate() }, { s: { ...s, damage: (c.part === t.head ? s.damage / 2 : s.damage) * vieR(t), mort: PAR_TYPE[s.kind] }, power: 1, from: a.by === body ? undefined : a.by, vx: D.x, vy: D.y, vz: D.z, marks: [mark], muet: true });
  return { P, D };
};
// where a thing on spot c of t shows: on another, against the spot (recul: its half depth), one size on every body; on me, in the eye, close to the screen: beside the paw drawn there (on the held copy: the paw is drawn c× farther and c× bigger, the same picture),
// in my face for the head, low off the hit card in the middle for the torso and legs, looking up at me
const posture = (t, c, S) => {
  const { P, D } = sur(c), part = c.part, cam = camera.position;
  if (t !== body || behind) return { to: P.clone().addScaledVector(D, -S.recul * S.sc).addScaledVector(UP, 0.03 * S.sc), look: P, sc: S.sc };
  const R = new THREE.Vector3(1, 0, 0).applyQuaternion(camera.quaternion), U = new THREE.Vector3(0, 1, 0).applyQuaternion(camera.quaternion), F = new THREE.Vector3(0, 0, -1).applyQuaternion(camera.quaternion);
  const paw = fpVu?.paws.find((w) => w.pc === part.pc && !w.stump), lg = t.legs.indexOf(part), am = t.arms.indexOf(part);
  if (paw) { const l = c.pl.clone(); if (paw.mirror) l.x = -l.x; const look = paw.o.localToWorld(l); return { to: look.clone().addScaledVector(R, (Math.sign(look.clone().sub(cam).dot(R)) || 1) * 0.07).addScaledVector(U, 0.05).addScaledVector(F, 0.02), look, sc: S.moi }; }
  if (part === t.head) return { to: cam.clone().addScaledVector(F, 0.3).addScaledVector(U, -0.03), look: cam.clone(), sc: S.moi * 1.12 };
  return { to: cam.clone().addScaledVector(F, 0.5).addScaledVector(U, lg >= 0 ? -0.26 : -0.12).addScaledVector(R, lg >= 0 ? (lg === 0 ? 0.3 : -0.3) : am >= 0 ? (am === 0 ? 0.3 : -0.3) : -0.3), look: cam.clone().addScaledVector(U, -0.15), sc: S.moi };
};
const vole = (t) => { const p = ou(t); return t === body ? me.vy !== 0 : p.y - groundAt(p.x, p.z, p.y) > 0.35; }; // in the air: a jump shakes the squirrel
const vif = (g) => g.traverse((m) => m.material && !m.userData.braise && (m.material = VIF));
// the clinging ones (user 05/12, the ⭐ powers after the squirrel): thrown in an arc, then from piece to piece in their order, a blow every half second; dure: seconds on, coups: blows at most;
// secoue: the victim's jumps shake it (−1.5 s each); face: it stands before its victim and hugs it; trace: it lingers on the spot it struck (the quill drawing there)
const PENNE = new THREE.Vector3(0, 0.555, -0.832); // the quill's shaft, nib to tip, in its own frame (kit.pouvoir.plume)
const ACCROCHE = {
  1: { fait: () => kit.runner("enrage"), vol: 1.3, sc: 1.15, moi: 0.4, recul: 0.1, dure: 5, secoue: true, tremble: true, ordre: MORSURES, vibre: true, son: "arme2.ecureuil", pose: "ecureuil", sub: "ecureuil",
    coup: (a, c) => coup2(a, c, { kind: "cut", damage: 3.5 }, HIT.BITE, "arme2.morsure", 0xc8505e),
    anime: (a, r, run) => { r.head.rotation.x = Math.sin(a.u * 38) * 0.3; r.tail.rotation.z = Math.sin(a.u * 47) * 0.25; r.tail.rotation.x = Math.sin(a.u * 9) * 0.15; r.legs.forEach((l, k) => (l.rotation.x = Math.sin(a.u * 26 + k * 1.7) * 0.6 * run)); } },
  // Moumoute's wind-up dentures: they chatter by themselves, hop to the victim and bite piece to piece, the two tusks' holes each time (HIT.DENTIER)
  2: { fait: () => kit.pouvoir.dentier(), vol: 1.5, sc: 1.6, moi: 0.6, recul: 0.06, dure: 5, secoue: true, tremble: true, ordre: [0, 1, 5, 2, 4, 3], vibre: true, son: "arme2.dentier", pose: "arme2.claque", sub: "dentier",
    coup: (a, c) => coup2(a, c, { kind: "pierce", damage: 3.5 }, HIT.DENTIER, "arme2.claque", 0xf4f0e6),
    anime: (a, r, run) => { r.haut.rotation.x = -0.55 * Math.abs(Math.sin(a.u * (run > 0.5 ? 14 : 22))); r.cle.rotation.x = a.u * 9; } },
  // Fenfen's cuddly cactus: it hugs its victim, a squeeze every half second, each piece in turn, spines planted all over (three quills a squeeze)
  4: { fait: () => kit.pouvoir.cactus(), vol: 0.7, sc: 1, moi: 0.75, face: true, dure: 3.6, coups: 6, ordre: [5, 1, 2, 0, 3, 4], son: "arme2.cactus", pose: "arme2.serre", sub: "cactus",
    coup: (a, c) => { a.serre = 1; const w = coup2(a, c, { kind: "pierce", damage: 5.5 }, HIT.QUILL, "arme2.serre", 0xf4eec8); if (w) for (let j = 0; j < 2; j++) heroes.hit(a.t, c.part, "", a.by, skin(c.part, w.D, new THREE.Vector3(vibre(a.n, 6 + j) * 0.1, vibre(a.n, 8 + j) * 0.14, vibre(a.n, 10 + j) * 0.1)), w.D, clock, [HIT.QUILL]); if (w) for (let j = 0; j < 3; j++) { const e = a.r.epines.find((x) => x.visible); if (e) e.visible = false; } }, // three spines in, three off the cactus
    anime: (a, r, run, dt) => { a.serre = Math.max(0, (a.serre ?? 0) - dt * 3); const k = a.on > 0 ? 0.55 + 0.45 * a.serre : -0.3; r.bras.forEach((b, i) => (b.rotation.y = (i ? -1 : 1) * k)); r.corps.scale.set(1 + 0.06 * a.serre, 1 - 0.05 * a.serre, 1 + 0.06 * a.serre); } },
  // Houhou's « Art contemporain » (named so 05/12: an artist's study on a body, not insults): a pictogram cut in each piece, the head first (HIT.TATOU, the shader picks the drawing by the piece), half a second a drawing
  7: { fait: () => kit.pouvoir.plume(), vol: 1.6, sc: 1.4, moi: 0.3, recul: 0.005, dure: 3.6, coups: 6, trace: true, ordre: [0, 5, 1, 2, 3, 4], son: "arme2.plume", pose: "arme2.trait", sub: "plume",
    coup: (a, c) => coup2(a, c, { kind: "cut", damage: 6 }, HIT.TATOU, "arme2.trait", 0x8a1a24),
    anime: () => {} },
};
// the files of six (user 05/12): from the caster to the victim, one after the other, each for its piece (the order), on the ground then a hop onto it; reste: it clings on after its blow (the babies' hug), else it bounces off
const FILE = {
  // Glagla's baby penguins, waddling in single file, each a frozen hug on its piece (the piece frozen breaks at the next blow; not the head nor the torso, a death at the next blow was too much)
  3: { fait: () => kit.pouvoir.poussin(), sc: 1.4, moi: 0.45, recul: 0.07, v: 4.6, tourne: 9, depart: 0.2, ecart: 0.35, vie: 9, reste: 2.2, ordre: [0, 5, 1, 2, 3, 4], son: "arme2.poussins", sub: "poussins",
    coup: (a, c) => { coup2(a, c, { kind: "freeze", damage: 5.5 }, HIT.FROST, "arme2.calin", 0xdff8ff); if (c && (c.part === a.t.head || c.part === a.t.torso)) c.part.userData.frozen = 0; },
    anime: (m, r, va) => { if (va) r.g.rotation.z = Math.sin(m.u * 14) * 0.18; else r.g.rotateZ(Math.sin(m.u * 40) * 0.04); /* after lookAt: its Euler may carry a half turn in z */ r.ailes.forEach((w, i) => (w.rotation.z = (i ? 1 : -1) * (va ? 0.3 + Math.sin(m.u * 14) * 0.2 : -0.7) )); r.ailes.forEach((w) => (w.rotation.x = va ? 0 : -1.1)); } },
  // Boumboum's cheese avalanche: a war horn first, then the wheels rolling out of its bell, bounding, each crushing its piece (bumps, bruises), then off
  6: { fait: () => kit.pouvoir.meule(), sc: 1.2, moi: 0.5, recul: 0.13, v: 8, tourne: 1.8, depart: 1.2, ecart: 0.11, vie: 6, ordre: [5, 0, 1, 2, 3, 4], son: "arme2.cor", sub: "fromages", cor: true, foule: 18, // 18 wheels, one in three on a piece, the rest tumbling round it (user 05/12: « il en faut plus, c'est une avalanche »)
    coup: (a, c) => coup2(a, c, { kind: "blunt", damage: 5.5 }, HIT.DENT, "arme2.fromage", 0xf0c24a),
    anime: (m, r, va, dt) => { r.roue.rotation.x += dt * (va ? 8 / 0.15 : 4); } },
};
const lance2 = (by, w, t, x, z, local) => {
  const nom = ARME2[by.card.name]?.nom, p = ou(by);
  if (w === 0) {
    const g = POUPEE.clone(); scene.add(g);
    armes2.push({ w, by, t, g, u: 0, n: 0, local, plan: t ? EPINGLES.flatMap((E, k) => (entier(E.p(t)) ? [k] : [])) : [] }); // a limb gone, a pin less
    sons.joue("arme2.poupee", oreille(by));
    if (t === body) subi("poupee", by, nom);
  } else if (ACCROCHE[w]) {
    const S = ACCROCHE[w], r = S.fait(); r.g.scale.setScalar(S.vol); vif(r.g); scene.add(r.g);
    armes2.push({ w, by, t, g: r.g, r, u: 0, n: 0, k: 0, local, x0: p.x, y0: p.y + (by.height ?? 1.5) * 0.8, z0: p.z, x, z, T: Math.min(1.1, Math.max(0.35, Math.hypot(x - p.x, z - p.z) / 16)) });
    sons.joue(S.son, oreille(by));
  } else if (FILE[w]) {
    const S = FILE[w], g = new THREE.Group(), a = { w, by, t, g, u: 0, local, x, z, file: Array.from({ length: S.foule ?? 6 }, (_, k) => { const p = (S.foule ?? 6) / 6; return { k, i: k / p, tape: k % p === 0, et: 0, u: 0 }; }) };
    scene.add(g);
    if (S.cor) { a.cor = kit.pouvoir.cor(); vif(a.cor.g); g.add(a.cor.g); }
    armes2.push(a); sons.joue(S.son, oreille(by));
    if (t === body) subi(S.sub, by, nom);
  } else if (w === 5) { // Feufeu's spit: the victim held on the spot, turning over embers (its own machine turns it: a spell of 2.7 s, "broche" in CALE), burnt face after face
    const r = kit.pouvoir.broche(); vif(r.g); scene.add(r.g);
    armes2.push({ w, by, t, g: r.g, r, u: 0, n: 0, k: 0, local });
    sons.joue("arme2.broche", oreille(t ?? by));
    if (t && !t.net && !t.dead) t.sort = { k: "broche", t: 2.7, n: 0, a: t === body ? me.yaw : t.g.rotation.y };
    if (t === body) subi("broche", by, nom);
  }
};
// a burn of the spit: each piece in turn, from a side further round each time (the victim turns)
const rotir = (a) => {
  const t = a.t, k = a.n, part = [t.torso, t.head, t.arms[1], t.arms[0], t.legs[1], t.legs[0]][k]; if (!entier(part)) return;
  const an = k * 2.2 + 0.4, dir = new THREE.Vector3(-Math.sin(an), -0.2, -Math.cos(an)).normalize();
  coup2(a, tenu({ part, point: skin(part, dir), dir }), { kind: "melt", damage: 6, goo: 0x3a1a0c }, HIT.BURN, "arme2.grille", 0xff8a2a);
};
const tire2 = (by, t, x, z) => { const A = ARME2[by.card.name]; lance2(by, A.w, t, x, z, true); envoie({ t: "R", k: idx(by.card), w: A.w, v: t ? idx(t.card) : -1, x: r2(x), z: r2(z) }); };
const arme2 = () => {
  const A = ARME2[body?.card.name];
  if (!A || body.dead || me.fly || flight || arme2T > 0 || rush || shield.on || CALE.has(body.sort?.k)) return;
  const t = aimed(A.r), [fx, fz] = ahead();
  if (!t && A.vise) return announce("Personne en vue", `${A.vise} veut un ennemi dans le viseur`); // nothing spent
  arme2T = ESSAI_R ?? A.every;
  tire2(body, t, t ? t.x : me.x + fx * 14, t ? t.z : me.z + fz * 14);
};
addEventListener("keydown", (e) => e.code === "KeyR" && !e.repeat && arme2());
Object.assign(window, { arme2, armes2 });
const a2Line = actLine.cloneNode(true);
a2Line.classList.add("a2"); actLine.after(a2Line);
let a2Card = null;
kit.ticks.push((dt) => {
  arme2T = Math.max(0, arme2T - dt);
  const A = ARME2[body?.card.name];
  a2Line.style.display = A ? "" : "none";
  if (A) {
    if (a2Card !== body.card) { a2Card = body.card; a2Line.querySelector(".btn svg").outerHTML = ICO2[A.w]; a2Line.querySelector("span").textContent = A.nom; }
    a2Line.style.setProperty("--cd", arme2T / (ESSAI_R ?? A.every)); a2Line.querySelector(".sec").textContent = arme2T > 0 ? Math.ceil(arme2T) : ""; a2Line.classList.toggle("wait", arme2T > 0); a2Line.classList.toggle("ready", arme2T <= 0);
  }
  for (const a of [...armes2]) {
    a.u += dt;
    const t = a.t, by = a.by, fin = () => { spark(a.g.position.x, a.g.position.y, a.g.position.z, 0xf4f0e6, 14, 1.2); a.g.removeFromParent(); armes2.splice(armes2.indexOf(a), 1); };
    if (a.w === 0) { // the doll by its caster's shoulder, facing it; a pin every half second, six at most (EPINGLES)
      const p = ou(by), [fx, fz] = doigt(by), q = t && ou(t);
      const c = by === body && !behind ? camera.position : null; // in first person, low on the right of the view: by the shoulder it was over the eye
      if (c) a.g.position.set(c.x + fx * 0.9 - fz * 0.42, c.y - 0.3 + Math.sin(a.u * 5) * 0.02, c.z + fz * 0.9 + fx * 0.42);
      else a.g.position.set(p.x + fx * 0.55 - fz * 0.35, p.y + (by.height ?? 1.5) * 0.72 + Math.sin(a.u * 5) * 0.03, p.z + fz * 0.55 + fx * 0.35);
      a.g.lookAt(by === body ? camera.position : new THREE.Vector3(p.x, p.y + (by.height ?? 1.5), p.z));
      a.g.scale.setScalar((c ? 0.8 : 1.3) * (1 + Math.max(0, 0.25 - (a.u - 0.4 - (a.n - 1) * 0.5)) * 0.9)); // a jolt at each pin
      if (a.n < a.plan.length && a.u > 0.4 + a.n * 0.5 && t && !t.dead && !by.dead && Math.hypot(q.x - p.x, q.z - p.z) < 45) {
        const vu = sees(by === body ? { x: me.x, z: me.z, g: { position: { y: me.eye - 1.05 } }, height: 1.5 } : { x: p.x, z: p.z, g: { position: { y: p.y } }, height: by.height ?? 1.5 }, { x: q.x, z: q.z, y: q.y, height: t.height ?? 1.5 }); // hidden behind a wall, the pin goes in the cloth only: the parry
        sons.joue("arme2.epingle", oreille(t));
        epingle(a, a.plan[a.n], vu);
        a.n++;
      }
      if (a.u > 0.4 + a.n * 0.5 + 0.4 && (a.n >= a.plan.length || !t || t.dead || by.dead || Math.hypot(q.x - p.x, q.z - p.z) >= 45)) fin();
      continue;
    }
    if (a.w === 5) { // the spit: on the victim, the rod through it turning with it, the embers under it flaming; a burn every 0.4 s, six
      const q = t && !t.dead && ou(t);
      if (!q || a.u > 3) { fin(); continue; }
      const gy = groundAt(q.x, q.z, q.y + 0.5);
      a.g.position.set(q.x, gy, q.z); a.r.tige.scale.y = Math.max(1, ((t.height ?? 1.5) + 0.7) / 2.3); a.r.tige.rotation.y = t === body ? me.yaw : t.g.rotation.y;
      if (Math.random() < dt * 40) spark(q.x + (Math.random() - 0.5) * 0.8, gy + 0.1, q.z + (Math.random() - 0.5) * 0.8, Math.random() < 0.5 ? 0xff7a1a : 0xffc040, 1, 1.4);
      if (a.n < 6 && a.u > 0.3 + a.n * 0.4) { rotir(a); a.n++; }
      continue;
    }
    if (a.file) { // the six, one after the other (FILE)
      const S = FILE[a.w], q = t && !t.dead ? ou(t) : null, [fx, fz] = doigt(by);
      if (a.cor) { // the war horn at the caster's mouth, out before it, till the last wheel is out of its bell
        const moi = by === body && !behind, c = camera.position, pb = ou(by), bouche = moi ? null : vise(by, { p: (t) => t.head, off: [0, -0.17], tilt: [0, 0] })?.point; // the mouthpiece on the lips (user 05/12)
        if (moi) a.cor.g.position.set(c.x + fx * 0.05 + fz * 0.04, c.y - 0.13, c.z + fz * 0.05 - fx * 0.04); else if (bouche) a.cor.g.position.copy(bouche); else a.cor.g.position.set(pb.x + fx * 0.2, pb.y + (by.height ?? 1.5) * 0.85, pb.z + fz * 0.2); // in the eye: low and off to one side, half size, the bell curling up into the corner
        a.cor.g.rotation.set((moi ? 0 : -0.25) + Math.sin(a.u * 20) * 0.01, Math.atan2(fx, fz) + (moi ? 0.75 : 0.6), 0, "YXZ"); a.cor.g.scale.setScalar(moi ? 0.4 : (by.height ?? 1.5) / 1.5); // aslant and raised, the call to battle: end on, nobody read it (user 05/12)
        a.cor.g.visible = a.u < S.depart + a.file.length * S.ecart + 0.3;
      }
      for (const m of a.file) {
        m.u += dt;
        if (m.et === 4) continue;
        const pop = () => { if (m.r) { const P = m.r.g.position; spark(P.x, P.y, P.z, 0xf4f0e6, 12, 1.1); m.r.g.removeFromParent(); } m.et = 4; };
        if (m.et === 0) {
          if (a.u < S.depart + m.k * S.ecart) continue;
          m.r = S.fait(); vif(m.r.g); m.r.g.scale.setScalar(S.sc * (m.tape ? 1 : 0.9 + (vibre(m.k, 9) + 0.5) * 0.7)); a.g.add(m.r.g);
          const P = a.cor ? a.cor.g.localToWorld(new THREE.Vector3(0, 0.3, 0.885)) : (() => { const pb = ou(by); return new THREE.Vector3(pb.x + fx * 0.7, 0, pb.z + fz * 0.7); })();
          Object.assign(m, { et: 1, u: 0, x: P.x, z: P.z, yaw: q ? Math.atan2(q.x - P.x, q.z - P.z) + (m.tape ? 0 : vibre(m.k, 7) * 0.7) : Math.atan2(fx, fz) }); m.r.g.position.set(P.x, groundAt(P.x, P.z, P.y + 1), P.z);
        }
        const g = m.r.g;
        if (m.et === 1) { // on the ground toward the victim (or the spot aimed at), turning as fast as it can
          let tx = q ? q.x : a.x, tz = q ? q.z : a.z;
          if (!m.tape && m.passe == null) { const L = Math.hypot(tx - m.x, tz - m.z) || 1, px = (tz - m.z) / L, pz = -(tx - m.x) / L, o = (vibre(m.k, 7) < 0 ? -1 : 1) * (0.6 + (vibre(m.k, 8) + 0.5) * 1.8); tx += px * o; tz += pz * o; if (Math.hypot(tx - m.x, tz - m.z) < 1) m.passe = m.u; } // the crowd grazes the victim, one side or the other, then rolls on (user 05/12: in the eye they died far off, unseen)
          const dx = tx - m.x, dz = tz - m.z, d = Math.hypot(dx, dz);
          let dy = m.tape || m.passe == null ? Math.atan2(dx, dz) - m.yaw : 0; dy -= Math.round(dy / (2 * Math.PI)) * 2 * Math.PI; m.yaw += Math.max(-S.tourne * dt, Math.min(S.tourne * dt, dy)); // the crowd rolls straight on
          m.x += Math.sin(m.yaw) * S.v * dt; m.z += Math.cos(m.yaw) * S.v * dt;
          g.position.set(m.x, groundAt(m.x, m.z, g.position.y + 0.5) + (a.cor ? Math.abs(Math.sin(m.u * 7)) * 0.25 : 0), m.z); g.rotation.set(0, m.yaw, 0);
          S.anime(m, m.r, true, dt);
          if (m.u > (m.tape ? S.vie : Math.min(S.vie, (m.passe ?? 99) + 1.5)) || (!q && d < 0.8 && m.tape)) pop();
          else if (m.tape && q && d < 0.9 + (t.reach ?? 0.3) * 0.5) { m.c = tenu(vise(t, { ...EPINGLES[S.ordre[m.i]], tilt: [vibre(m.i, 3) * 0.4, -0.1] })) ?? proie({ t, k: m.i }, { ordre: S.ordre }); if (m.c) Object.assign(m, { et: 2, j: 0, from: g.position.clone() }); else pop(); }
          continue;
        }
        if (!q || !entier(m.c.part)) { pop(); continue; }
        const { to, look, sc } = posture(t, m.c, S);
        if (m.et === 2) { // the hop onto its piece
          m.j = Math.min(1, m.j + dt / 0.28);
          g.position.lerpVectors(m.from, to, m.j); g.position.y += Math.sin(m.j * Math.PI) * 0.35; g.lookAt(look); g.scale.setScalar(S.sc + (sc - S.sc) * m.j);
          if (m.j >= 1) { S.coup(a, m.c); Object.assign(m, S.reste ? { et: 3, u: 0 } : { et: 5, u: 0, vy: 3.5, back: g.position.clone().sub(look).setY(0).normalize() }); }
          continue;
        }
        if (m.et === 3) { g.position.copy(to); g.lookAt(look); g.scale.setScalar(sc); S.anime(m, m.r, false, dt); if (m.u > S.reste) pop(); continue; } // hugging, shivering
        m.vy -= 14 * dt; g.position.addScaledVector(m.back, 3 * dt); g.position.y += m.vy * dt; S.anime(m, m.r, false, dt); if (m.u > 0.7) pop(); // off it bounces
      }
      if (a.file.every((m) => m.et === 4) && a.u > S.depart + 6 * S.ecart) fin();
      continue;
    }
    // the clinging ones (ACCROCHE): thrown in an arc at the target (or at the ground), on it its time; each jump of the target shakes it (secoue), then off it runs
    const S = ACCROCHE[a.w];
    if (!a.on && !a.off) {
      const k = Math.min(1, a.u / a.T), q = t && !t.dead ? ou(t) : null, tx = q ? q.x : a.x, tz = q ? q.z : a.z, ty = q ? q.y + (t.height ?? 1.5) * (S.face ? 0 : 0.65) : groundAt(a.x, a.z, a.y0);
      a.g.position.set(a.x0 + (tx - a.x0) * k, a.y0 + (ty - a.y0) * k + 4 * (1 + a.T * 1.5) * k * (1 - k), a.z0 + (tz - a.z0) * k); if (!S.face) a.g.rotation.x += dt * 12;
      if (k < 1) continue;
      a.g.rotation.x = 0;
      if (q) { Object.assign(a, { on: S.dure, bite: 0.25, air: vole(t), cible: S.face ? null : proie(a) }); sons.joue(S.pose, oreille(t), { vol: 1.4, hauteur: 1.3 }); if (t === body) subi(S.sub, by, ARME2[by.card.name]?.nom); } else a.off = 1.2;
    }
    if (a.on) {
      const air = !t.dead && vole(t), moi = t === body && !behind, cam = camera.position, q = ou(t), o = moi ? cam.clone() : new THREE.Vector3(q.x, q.y, q.z);
      if (!S.face && (!a.cible || !entier(a.cible.part))) a.cible = proie(a);
      if (!S.face && !a.cible) a.on = dt;
      else {
        let to, look, sc;
        if (S.face) { // before its victim, its arms round it; on me, low before the eye, looking up at me
          const [fx, fz] = doigt(t), h = (t.height ?? 1.5) / 1.5;
          if (moi) { const F = new THREE.Vector3(0, 0, -1).applyQuaternion(camera.quaternion), U = new THREE.Vector3(0, 1, 0).applyQuaternion(camera.quaternion); sc = S.moi; to = cam.clone().addScaledVector(F, 0.5).addScaledVector(U, -0.95 * sc); look = cam.clone(); }
          else { sc = S.sc * h; to = new THREE.Vector3(q.x + fx * 0.3 * h, q.y, q.z + fz * 0.3 * h); look = new THREE.Vector3(q.x, q.y, q.z); }
        } else ({ to, look, sc } = posture(t, S.trace ? a.trace ?? a.cible : a.cible, S));
        const stylo = S.trace && a.trace && moi && fpVu?.paws.some((w) => w.pc === a.trace.part.pc && !w.stump); // on my forearm, held as a pen: the nib on the drawing, the vane up and aside (user 05/12: the quill floating by the arm was ugly)
        if (stylo) { const R = new THREE.Vector3(1, 0, 0).applyQuaternion(camera.quaternion), U = new THREE.Vector3(0, 1, 0).applyQuaternion(camera.quaternion), ph = 1 - Math.max(0, a.bite) / 0.5, s = Math.sign(look.clone().sub(cam).dot(R)) || 1; to = look.clone().addScaledVector(R, s * 0.05 + (ph - 0.5) * 0.03).addScaledVector(U, 0.05 + Math.sin(ph * 30) * 0.006); a.pen = new THREE.Quaternion().setFromUnitVectors(PENNE, to.clone().sub(look).normalize()); } // a hand's breadth off the skin, its nib on the drawing: the paws in the eye are drawn over all, on the skin it was hidden else a.pen = null;
        if (S.trace && a.trace && !moi) { const { D } = sur(a.trace), rt = new THREE.Vector3().crossVectors(D, UP).normalize(), ph = 1 - Math.max(0, a.bite) / 0.5; to.addScaledVector(rt, (ph - 0.5) * 0.1).addScaledVector(UP, Math.sin(ph * 30) * 0.02); look = to.clone().add(D); } // drawing it, left to right
        if (a.moi !== moi || !a.rel) { a.moi = moi; a.rel = a.g.position.clone().sub(o); }
        const go = to.sub(o), far = a.rel.distanceTo(go);
        a.rel.lerp(go, 1 - Math.exp(-dt * 14)); a.g.position.copy(o).add(a.rel);
        if (a.pen) a.g.quaternion.copy(a.pen); else a.g.lookAt(look); if (S.tremble) a.g.rotateZ(Math.sin(a.u * 30) * 0.15);
        a.g.scale.setScalar(a.g.scale.x + (sc - a.g.scale.x) * (1 - Math.exp(-dt * 10)));
        S.anime(a, a.r, far > 0.04 ? 1 : 0.25, dt); // scurrying to the next piece, at work on this one
      }
      if (S.secoue && air && !a.air) { a.on -= 1.5; spark(a.g.position.x, a.g.position.y, a.g.position.z, 0xc8642a, 6, 1); }
      a.air = air;
      if ((a.bite -= dt) <= 0) { a.bite = 0.5; const c = S.face ? tenu(vise(t, { ...EPINGLES[S.ordre[a.k++ % 6]], tilt: [0, -0.1] })) : a.cible; S.coup(a, c); a.n++; a.trace = c; if (!S.face) a.cible = proie(a); } // every machine: the victim's own takes the harm, a puppet only shows it
      if ((a.on -= dt) <= 0 || t.dead || (S.coups && a.n >= S.coups && a.bite < 0.05)) { a.on = 0; a.off = 1.2; const l = Math.hypot(a.g.position.x - q.x, a.g.position.z - q.z) || 1; a.fx = (a.g.position.x - q.x) / l; a.fz = (a.g.position.z - q.z) / l; a.vy = 4; }
      continue;
    }
    // off: it bounds away and vanishes in a puff
    const p = a.g.position, fx = a.fx ?? 1, fz = a.fz ?? 0;
    a.vy = (a.vy ?? 0) - 18 * dt; p.x += fx * 6 * dt; p.z += fz * 6 * dt; p.y = Math.max(groundAt(p.x, p.z, p.y), p.y + a.vy * dt);
    a.g.rotation.y = Math.atan2(fx, fz); if (S.face) S.anime(a, a.r, 1, dt);
    if ((a.off -= dt) <= 0) fin();
  }
});
// the walker stunned: five chunky cartoon stars turning round the head, seen from inside it (the top of the screen, the far ones small and pale), a gold edge pulsing, the view swaying
const STAR_PATH = "M0-11L3.2-3.6 11-3.4 4.9 1.7 6.9 9.6 0 5.2-6.9 9.6-4.9 1.7-11-3.4-3.2-3.6Z";
const STAR = `<svg viewBox="-13 -13 26 26"><path d="${STAR_PATH}" fill="#FFD84A"/><path d="M0-11L3.2-3.6 11-3.4 4.9 1.7 6.9 9.6 0 5.2Z" fill="#F2A93B"/><circle cx="-2.5" cy="-3" r="1.6" fill="#FFF6C8"/><path d="${STAR_PATH}" fill="none" stroke="#4A2C0C" stroke-width="2.4" stroke-linejoin="round"/></svg>`;
const daze = Object.assign(document.createElement("div"), { innerHTML: STAR.repeat(5), style: "position:fixed;left:50%;top:14%;pointer-events:none" }), dazed = edge("rgba(255,205,70,0.6)");
document.body.append(daze, dazed);
let spin = 0;
kit.ticks.push((dt) => {
  const k = me.fly ? 0 : Math.min(1, (me.stun ?? 0) * 2); // fading out over its last half second
  daze.style.display = k ? "" : "none";
  dazed.style.opacity = k * (0.45 + 0.2 * Math.sin(spin * 3));
  if (!k) return;
  spin += dt * 4;
  [...daze.children].forEach((s, i) => { const a = spin + (i * Math.PI * 2) / 5, front = (Math.sin(a) + 1) / 2; s.style.cssText = `position:absolute;width:clamp(48px,5.5vw,110px);height:clamp(48px,5.5vw,110px);transform:translate(-50%,-50%) translate(${Math.cos(a) * 17}vw,${Math.sin(a) * 3.5}vh) scale(${0.5 + 0.5 * front}) rotate(${spin * 60 + i * 72}deg);opacity:${k * (0.4 + 0.6 * front)};z-index:${Math.round(front * 10)};filter:drop-shadow(0 3px 0 rgba(60,30,0,0.35))`; });
});
// ---- the hearts: the only way to heal (no regeneration). Fixed spots, 3 a territory and 2 in the centre, a chunky red heart turning over a glowing ring;
// the walker passing within 1.2 m with less than full life takes it: +40, burns and frost stop (a lost limb stays lost until death), back 25 s later
const HEAL = 40, AGAIN = 25;
const glowGeo = new THREE.RingGeometry(0.45, 0.7, 6).rotateX(-Math.PI / 2);
const heal = edge("rgba(90,230,110,0.85)");
document.body.append(heal);
const hearts = [...Object.values(HOMES).flatMap(([zone, types], j) => spots(3, 30, 700 + j * 10, on(zone, types), zone)), ...spots(2, 30, 750)].map((c, k) => {
  const y = floor(c.x, c.z), m = token("heart"), ring = new THREE.Mesh(glowGeo, new THREE.MeshBasicMaterial({ color: 0xff5a6e, transparent: true, opacity: 0.6, depthWrite: false }));
  m.castShadow = true;
  ring.position.set(c.x, y + 0.03, c.z);
  scene.add(m, ring);
  return { x: c.x, z: c.z, y, m, ring, gone: -1, u: k * 1.7 };
});
window.hearts = hearts;
let healed = 0;
kit.ticks.push((dt) => {
  healed = Math.max(0, healed - dt * 1.5);
  heal.style.opacity = healed;
  for (const h of hearts) {
    h.u += dt;
    if ((h.gone = Math.max(-1, h.gone - dt)) > 0) continue; // on to -1 once back: stuck just under 0 it stayed 1 % tall, unseen (recette 05/12, B-012)
    const grow = Math.min(1, -h.gone * 2); // back, swelling up in half a second
    h.m.visible = h.ring.visible = true;
    h.m.scale.setScalar(grow * (1 + 0.08 * Math.max(0, Math.sin(h.u * 5)) ** 6)); // a heartbeat
    h.m.position.set(h.x, h.y + 1.1 + Math.sin(h.u * 2) * 0.12, h.z);
    h.m.rotation.y = h.u * 1.8;
    h.ring.material.opacity = 0.45 + Math.sin(h.u * 4) * 0.15;
    const w = [body && { b: body, x: me.x, y: me.y, z: me.z }, ...folk.filter((f) => f.g.parent && !f.net).map((f) => ({ b: f, x: f.x, y: f.g.position.y, z: f.z }))].find((o) => o && !o.b.dead && (o.b.life ?? o.b.build.life) < o.b.build.life && Math.hypot(o.x - h.x, o.z - h.z) < 1.2 && Math.abs(o.y - h.y) < 1.5); // the walker or a bot; a puppet's life is its owner's, it says when it takes one
    if (!w) continue;
    soigne(h, w.b);
    envoie({ t: "V", k: idx(w.b.card), i: hearts.indexOf(h) });
  }
});
const soigne = (h, b) => {
  sons.joue("coeur", oreille(b));
  if (!b.net) {
    b.life = Math.min(b.build.life, b.life + HEAL);
    for (const p of limbsOf(b)) { const u = p.userData; if (u.full) u.hp = Math.min(u.full, u.hp + HEAL * (u.full / b.build.life)); u.burn = 0; if (u.frozen > 0) { u.frozen = 0; stain(p, null, 1); } }
  }
  spark(h.x, h.y + 1, h.z, 0xff5a6e, 24, 2.5);
  if (b === body) healed = 1;
  h.gone = AGAIN;
  h.m.visible = h.ring.visible = false;
};
// ---- the boons (user 2026-11-30: « d'autres bonus disponibles sur la carte », then « 10 s c'est trop court -> 2 min »): 2 spots a territory and 2 in the centre, each with one of
// eight (bonus.js: the models), floating over a ring of its colour. Walked through, it lasts 2 min, a glow at the carrier's feet: Crocs and Carapace the damage dealt and taken,
// Plume the speed and the jump, Rafale the throws, Camouflage seen by the others only within 8 m, Points ×2, Piège a jaw trap sown every 15 s (3 at most);
// Greffe at once: the lost limbs grow back, +20 life. Back 60 s later, maybe another. One at a time: a new one takes the old one's place. Bots take them too, going for one within 18 m
const KINDS = Object.keys(BOONS), BOON = { last: 120, again: 60 }, POWER = { crocs: 1.35, carapace: 0.65, plume: 1.25, rafale: 1.8 }, CAMO = 8, TRAP = { every: 15, most: 3, bite: 25, stun: 2, r: 0.8 };
const boon = (b, kind) => !!b?.boon && b.boon.kind === kind && b.boon.t > 0 && !b.dead;
const clear = (c) => hearts.every((h) => Math.hypot(h.x - c.x, h.z - c.z) > 6); // not on a heart
const boons = [...Object.values(HOMES).flatMap(([zone, types], j) => spots(2, 30, 800 + j * 10, (c) => on(zone, types)(c) && clear(c), zone)), ...spots(2, 30, 850, (c) => ["pave", "market"].includes(c.type) && paving(c.x, c.z) && clear(c))].map((c, k) => {
  const kind = KINDS[k % KINDS.length], y = floor(c.x, c.z), m = token(kind), ring = new THREE.Mesh(glowGeo, new THREE.MeshBasicMaterial({ color: BOONS[kind].css, transparent: true, opacity: 0.6, depthWrite: false }));
  ring.position.set(c.x, y + 0.03, c.z);
  scene.add(m, ring);
  return { x: c.x, z: c.z, y, m, ring, kind, gone: -1, u: k * 1.3 };
});
const regrow = (b) => { // Greffe: the body as built again, its life kept (+20), its boon kept
  const { life, boon: kept } = b, mine = b === body;
  if (mine) embody(SPECIES.findIndex((f) => f.card === b.card) + 1);
  else { const n = build(SPECIES.find((f) => f.card === b.card)); b.g.clear(); b.g.add(...n.g.children); Object.assign(b, { torso: n.torso, head: n.head, ears: n.ears, arms: n.arms, legs: n.legs, tail: n.tail, weapon: n.weapon, hip: n.hip, limp: [], legPace: 1, pace: 1, hits: [], flown: [] }); }
  const w = mine ? body : b;
  Object.assign(w, { life: Math.min(w.build.life, life + 20), boon: kept, ghost: false }); // new limbs: not see-through yet
};
const ghost = (b, on) => { // a camouflaged bot: see-through
  if (!!b.ghost === on) return;
  b.ghost = on;
  b.g.traverse((m) => { if (!m.isMesh) return; if (on) { m.userData.solid = m.material; m.material = Object.assign(m.material.clone(), { transparent: true, opacity: 0.22, depthWrite: false }); } else if (m.userData.solid) { m.material = m.userData.solid; m.userData.solid = null; } });
};
const prendBonus = (o, b) => {
  const B = BOONS[o.kind];
  if (B.now) regrow(b); else b.boon = { kind: o.kind, t: BOON.last, sow: 3 };
  spark(o.x, o.y + 1, o.z, new THREE.Color(B.css).getHex(), 30, 2.5);
  sons.joue("bonus", o);
  if (b === body) announce(B.nick, B.now ? B.say : `${B.say} pendant ${BOON.last / 60} min`, B.css);
  o.gone = BOON.again;
  o.m.visible = o.ring.visible = false;
};
const traps = [];
const sow =(b, x, z) => { // a jaw trap at the carrier's feet, armed a second later
  const mine = traps.filter((t) => t.by === b);
  if (mine.length >= TRAP.most) { scene.remove(mine[0].m); traps.splice(traps.indexOf(mine[0]), 1); }
  const m = new THREE.Group(), t = token("piege", false), y = floor(x, z);
  t.rotation.x = -0.45; // the token's tilt toward the eye undone: flat on the ground
  m.add(t).scale.setScalar(1.3);
  m.position.set(x, y + 0.2, z);
  m.rotation.y = Math.random() * 6;
  scene.add(m);
  traps.push({ x, z, y, m, by: b, t: 0 });
};
const auraGeo = new THREE.RingGeometry(0.55, 0.8, 16).rotateX(-Math.PI / 2), boonEl = vie.querySelector(".boon");
kit.ticks.push((dt) => {
  for (const o of boons) {
    o.u += dt;
    const was = o.gone;
    if ((o.gone = Math.max(-1, o.gone - dt)) > 0) continue; // on to -1 once back, as the hearts (B-012: stuck just under 0, it came back every tick, tiny)
    if (was > 0) { sons.joue("bonus.revient", o); o.kind = o.next ?? KINDS[Math.floor(Math.random() * KINDS.length)]; o.next = null; scene.remove(o.m); scene.add((o.m = token(o.kind))); o.ring.material.color.set(BOONS[o.kind].css); } // back, maybe another
    o.m.visible = o.ring.visible = true;
    o.m.scale.setScalar(Math.min(1, -o.gone * 2));
    o.m.position.set(o.x, o.y + 1.1 + Math.sin(o.u * 2) * 0.12, o.z);
    o.m.rotation.y = o.u * 1.8;
    o.ring.material.opacity = 0.45 + Math.sin(o.u * 4) * 0.15;
    const w = alive().find((a) => !a.b.net && Math.hypot(a.x - o.x, a.z - o.z) < 1.2 && Math.abs(a.y - o.y) < 1.5); // each machine for its own bodies
    if (!w) continue;
    o.next = KINDS[Math.floor(Math.random() * KINDS.length)]; // the one coming back, the same everywhere
    envoie({ t: "B", k: idx(w.b.card), i: boons.indexOf(o), w: o.kind, n: o.next });
    prendBonus(o, w.b);
  }
  for (const a of [body, ...folk].filter(Boolean)) { // the glow at the carrier's feet, as long as it lasts; the traps it sows; a camouflaged bot see-through
    if (a.boon) a.boon.t -= dt;
    const on = boon(a, a.boon?.kind) && !(a === body && me.fly), x = a === body ? me.x : a.x, z = a === body ? me.z : a.z, y = a === body ? me.y : a.g.position.y;
    if (a !== body) ghost(a, boon(a, "camo"));
    if (boon(a, "piege") && (a.boon.sow -= dt) <= 0 && (a !== body || !me.fly)) { a.boon.sow = TRAP.every; sow(a, x, z); }
    if (on && !a.aura) scene.add((a.aura = new THREE.Mesh(auraGeo, new THREE.MeshBasicMaterial({ transparent: true, depthWrite: false }))));
    if (!a.aura) continue;
    a.aura.visible = on && (a === body || !!a.g.parent);
    if (!on) continue;
    a.aura.material.color.set(BOONS[a.boon.kind].css);
    a.aura.material.opacity = Math.min(1, a.boon.t) * (0.5 + 0.25 * Math.sin(clock * 8));
    a.aura.position.set(x, y + 0.05, z);
  }
  for (const t of [...traps]) { // armed after a second; a foe stepping in: bitten, stuck 2 s, scored to the sower
    t.t += dt;
    if (t.t < 1) continue;
    const v = alive().find((a) => !a.b.net && a.b !== t.by && Math.hypot(a.x - t.x, a.z - t.z) < TRAP.r && Math.abs(a.y - t.y) < 1); // the victim's machine says it stepped in
    if (!v) continue;
    envoie({ t: "P", k: idx(v.b.card), x: r2(t.x), z: r2(t.z) });
    blow(v.b, "pierce", TRAP.bite, 0, 0, t.by === body ? undefined : t.by); // blow: no sower for the walker
    shove(v.b, 0, TRAP.stun, 0, 0, t.by);
    spark(t.x, t.y + 0.3, t.z, 0xc8d0dc, 18, 1.5);
    sons.joue("piege", t);
    scene.remove(t.m);
    traps.splice(traps.indexOf(t), 1);
  }
  const mine = body && boon(body, body.boon?.kind) && BOONS[body.boon.kind];
  boonEl.classList.toggle("on", !!mine);
  if (mine) { const t = Math.ceil(body.boon.t); boonEl.style.setProperty("--hue", mine.css); boonEl.textContent = `${mine.nick} · ${Math.floor(t / 60)}:${String(t % 60).padStart(2, "0")}`; }
});
// ---- the territories taken: a rune ring at each region's monument. Alone in it 10 s, a player takes the region (others in it with it: contested, the taking waits; left empty, it fades),
// keeps it until another takes it, fights there as at home (turf), scores +1 at the taking and +1 a minute held.
// The orb, the god's marble: it rolls out by him 45 s in, then 120 s after each use; who takes it carries it over the head (dropped where the carrier falls); brought into a ring of one's own, it wakes
// that region's monster, which strikes the region holding most of the carrier's foes for 3 s after a 5 s warning: 25 a half second, its own kind of harm, kills scored to the carrier
const CAP = 10, HOLD = 60, RING_R = 4, ORB = { first: 45, again: 120 }, NEUTRAL = "#e8e0f0", FURY = { warn: 5, strike: 3, every: 0.5, damage: 16 };
const ZONE = Object.fromEntries(Object.keys(REGIONS).map((z) => [z, nom(z, "le")])), MIDDLE = { froid: [0, -119], desert: [120, 0], montagne: [-120, 0], campagne: [0, 119], centre: [0, 0] };
const FLAG = ico([["M-7 10V-10", "#fff", 2.6], ["M-6-10H8L4-5L8 0H-6Z", "#FFD84A"]]), ORB_ICO = ico([["M0-9L7 0L0 9L-7 0Z", "#C49AFF"], ["M0-5L3 0L0 5L-3 0Z", "#fff"]]);
const nick = (card) => (card === body?.card ? "Toi" : card.nick), subject = (card) => (card === body?.card ? "Tu" : card.nick); // « à Toi », « Tu prends »
const alive = () => [...(body && !body.dead && !me.fly ? [{ b: body, x: me.x, y: me.y, z: me.z }] : []), ...folk.filter((f) => f.g.parent && !f.dead && !f.g.userData.cache).map((f) => ({ b: f, x: f.x, y: f.g.position.y, z: f.z }))];
const score = gain;
const annonce = $("#annonce"), prise = $("#prise"), orbeEl = $("#orbe");
let said = 0, shake = 0;
const carteMonde = (icon, title, text, hue) => { // a world event as a card, first in line, read in time (user 06/12: « plus de cartes "Orbe disponible" »)
  const el = document.createElement("div");
  el.className = "carte evt"; el.style.cssText = `--hue:${hue}`;
  el.innerHTML = `<span class="rieur">${icon}</span><div class="txt"><span class="titre">${title}</span><span class="dit">${text}</span></div>`;
  deck.unshift(el); if (!showing) flip();
};
const announce = (big, small = "", color = "") => { annonce.innerHTML = `${big}${small ? `<small>${small}</small>` : ""}`; annonce.style.color = color; annonce.classList.remove("on"); void annonce.offsetWidth; annonce.classList.add("on"); said = 6; };
const runeGeo = new THREE.RingGeometry(RING_R - 0.6, RING_R, 8, 1).rotateX(-Math.PI / 2).rotateY(Math.PI / 8), innerGeo = new THREE.RingGeometry(1.9, 2.2, 8, 1).rotateX(-Math.PI / 2), poleGeo = new THREE.BoxGeometry(0.16, 5, 0.16).translate(0, 2.5, 0), flagGeo = new THREE.BoxGeometry(1.8, 1.1, 0.08).translate(0.9, 0, 0);
const arcGeo = new Map(), arc = (k) => arcGeo.get(k) ?? arcGeo.set(k, new THREE.RingGeometry(RING_R - 0.6, RING_R + 0.15, 32, 1, Math.PI / 2, (-k / 40) * Math.PI * 2).rotateX(-Math.PI / 2)).get(k); // the taking, clockwise from the north, by fortieths
// where the dead come back (user 2026-11-30): near their monument while their region holds it, else in exile (no longer later: 03/12), 45–70 m from the monument on the side away from
// the centre, so losing home costs time rather than throwing them into the crowd; never at the centre
const NESTS = {}, nests = (zone) => (NESTS[zone] ??= (() => {
  const r = RINGS.find((m) => m.zone === zone), types = Object.values(HOMES).find(([z]) => z === zone)?.[1];
  if (!r || !types) return { safe: [], exile: [] };
  const ok = cells.filter((c) => c.zone === zone && on(zone, types)(c));
  return { safe: ok.filter((c) => { const d = Math.hypot(c.x - r.x, c.z - r.z); return d > 7 && d < 16; }), exile: ok.filter((c) => { const d = Math.hypot(c.x - r.x, c.z - r.z); return d > 45 && d < 70; }).sort((p, q) => Math.hypot(q.x, q.z) - Math.hypot(p.x, p.z)).slice(0, 24) }; // a walk of 45–70 m back, the side away from the centre: the region's far corner was 160 m, half a minute lost
})());
const rebirth = (card, exile) => { const list = card ? nests(HOMES[card.home][0])[exile ? "exile" : "safe"] : []; return list[Math.floor(Math.random() * list.length)]; }; // none: stays where it fell
const RINGS = MONUMENTS.filter((m) => built[m.zone]).map((m) => {
  const y = floor(m.x, m.z), glowMat = (c) => new THREE.MeshBasicMaterial({ color: c, transparent: true, opacity: 0.8, depthWrite: false, side: THREE.DoubleSide });
  const rune = new THREE.Mesh(runeGeo, glowMat(NEUTRAL)), inner = new THREE.Mesh(innerGeo, glowMat(NEUTRAL)), bar = new THREE.Mesh(arc(0), glowMat(NEUTRAL)), pole = new THREE.Mesh(poleGeo, kit.paint("#5a4a3a")), flag = new THREE.Mesh(flagGeo, kit.paint(NEUTRAL));
  rune.position.set(m.x, y + 0.05, m.z); inner.position.set(m.x, y + 0.05, m.z); bar.position.set(m.x, y + 0.07, m.z);
  pole.position.set(m.x + RING_R + 0.4, y, m.z); flag.position.set(0, 4.4, 0); pole.add(flag); pole.castShadow = flag.castShadow = true;
  scene.add(rune, inner, bar, pole);
  return { ...m, y, rune, inner, bar, flag, owner: null, by: null, prog: 0, held: 0, contest: false, u: 0, k: -1 };
});
const take = (m, b) => {
  const was = m.owner;
  Object.assign(m, { owner: b.card, by: null, prog: 0, held: 0 });
  owners[m.zone] = b.card; terres();
  score(b.card, PTS.take, "take");
  sons.joue(b.card.home === body?.card.home ? "capture" : "capture.perdue");
  wave(m.x, m.y + 0.2, m.z, new THREE.Color(b.card.hue).getHex(), 8); spark(m.x, m.y + 1, m.z, new THREE.Color(b.card.hue).getHex(), 40, 6);
  carteMonde(`<img src="${grinUrl(b.card)}">`, `${subject(b.card)} ${b === body ? "prends" : "prend"} ${m.name.replace(/^L/, "l")} !`, `${ZONE[m.zone][0].toUpperCase()}${ZONE[m.zone].slice(1)} ${REGIONS[m.zone][1] === "les" ? "sont" : "est"} ${b === body ? "à ton équipe : chez toi ×1,25" : b.card.home === body?.card.home ? "à ton équipe" : `à l'équipe ${TEAM[b.card.home][0]}`}${was ? ` (repris à ${nick(was)})` : ""}`, b.card.hue);
  const line = document.createElement("div"); line.className = `kill ${b === body ? "mine" : ""}`;
  line.innerHTML = `${chip(b)}<span class="how">${FLAG}</span><b class="lieu">${m.name}</b><em>+${PTS.take}</em>`; note(line);
};
// the orb (user 04/12: « l'orbe est moche », the faceted lilac gem gone): a glass marble with a violet and gold nebula turning slowly inside and a pale rim,
// held by two uneven bronze hoops that turn round it, a few gold motes on their own orbits; over it a soft pillar that fades upward, seen from all over the world
const orbT = { value: 0 };
const orbCore = new THREE.Mesh(new THREE.SphereGeometry(0.4, 40, 24), new THREE.ShaderMaterial({
  uniforms: { t: orbT },
  vertexShader: "varying vec3 vN, vV, vP; void main() { vP = position; vN = normalize(normalMatrix * normal); vec4 m = modelViewMatrix * vec4(position, 1.0); vV = -m.xyz; gl_Position = projectionMatrix * m; }",
  fragmentShader: `uniform float t; varying vec3 vN, vV, vP;
float h3(vec3 p) { p = fract(p * 0.3183 + 0.1); p *= 17.0; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float n3(vec3 x) { vec3 i = floor(x), f = fract(x); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3(i), h3(i + vec3(1, 0, 0)), f.x), mix(h3(i + vec3(0, 1, 0)), h3(i + vec3(1, 1, 0)), f.x), f.y), mix(mix(h3(i + vec3(0, 0, 1)), h3(i + vec3(1, 0, 1)), f.x), mix(h3(i + vec3(0, 1, 1)), h3(i + vec3(1, 1, 1)), f.x), f.y), f.z); }
float fbm(vec3 p) { return 0.55 * n3(p) + 0.3 * n3(p * 2.1 + 3.1) + 0.15 * n3(p * 4.3 + 7.7); }
void main() {
  vec3 n = normalize(vN), v = normalize(vV); float c = cos(t * 0.35), s = sin(t * 0.35);
  vec3 p = vec3(c * vP.x - s * vP.z, vP.y, s * vP.x + c * vP.z) * 4.0;
  float w = fbm(p + vec3(0.0, t * 0.2, 0.0)), sw = fbm(p * 1.4 + w * 2.2 - vec3(t * 0.1)); // the nebula, folded on itself
  float face = max(dot(n, v), 0.0), rim = pow(1.0 - face, 2.6);
  vec3 col = mix(vec3(0.20, 0.09, 0.34), vec3(0.58, 0.32, 0.80), smoothstep(0.32, 0.72, sw));
  col = mix(col, vec3(1.0, 0.82, 0.50), smoothstep(0.6, 0.82, sw) * 0.85); // gold threads
  col += vec3(1.0, 0.86, 0.6) * pow(face, 4.0) * 0.3 * (0.85 + 0.15 * sin(t * 2.0)); // a warm heart
  col = mix(col, vec3(1.0, 0.95, 0.88), rim * 0.8); // the glass's pale rim
  gl_FragColor = vec4(col, 1.0);
}`,
}));
const bronze = kit.paint("#C29A56", { flatShading: false, metalness: 0.5, roughness: 0.32, emissive: 0x3a2810 });
const hoop = (r, k) => { // a hand-bent hoop: its radius and thickness wander a little round it
  const g = new THREE.TorusGeometry(r, 0.048, 10, 64), a = g.attributes.position;
  for (let i = 0; i < a.count; i++) { const x = a.getX(i), y = a.getY(i), z = a.getZ(i), u = Math.atan2(y, x), e = 1 + 0.035 * Math.sin(u * 3 + k) + 0.02 * Math.sin(u * 5 + k * 2.3); a.setXYZ(i, x * e, y * e, z + 0.025 * Math.sin(u * 2 + k)); }
  g.computeVertexNormals(); return new THREE.Mesh(g, bronze);
};
const hoops = [hoop(0.56, 1), hoop(0.62, 4)];
hoops[0].rotation.set(1.2, 0.3, 0); hoops[1].rotation.set(-0.4, 1.1, 0.5);
const motes = Array.from({ length: 6 }, (_, k) => Object.assign(new THREE.Mesh(new THREE.SphereGeometry(0.028 + (k % 3) * 0.008, 8, 6), new THREE.MeshBasicMaterial({ color: k % 2 ? 0xffe6a8 : 0xe8d4ff })), { k }));
const orbM = new THREE.Group(), hoopG = new THREE.Group();
hoopG.add(...hoops); orbM.add(orbCore, hoopG, ...motes);
const beam = new THREE.Mesh(new THREE.CylinderGeometry(0.3, 0.16, 80, 20, 1, true).translate(0, 42.2, 0), new THREE.ShaderMaterial({ // from just over the orb's hoops, so it never covers the orb
  uniforms: { t: orbT, k: { value: 1 } }, transparent: true, depthWrite: false, side: THREE.DoubleSide, fog: false,
  vertexShader: "varying vec2 vU; varying float vF; void main() { vU = uv; vec4 m = modelViewMatrix * vec4(position, 1.0); vec3 n = normalize(normalMatrix * normal); vF = abs(dot(n, normalize(-m.xyz))); gl_Position = projectionMatrix * m; }",
  fragmentShader: "uniform float t, k; varying vec2 vU; varying float vF; void main() { float a = pow(1.0 - vU.y, 1.6) * pow(vF, 1.2) * (0.82 + 0.18 * sin(t * 3.0 - vU.y * 40.0)); gl_FragColor = vec4(mix(vec3(0.55, 0.36, 0.86), vec3(1.0, 0.9, 0.7), pow(vF, 3.0) * 0.6), a * 0.7 * k); }", // violet, its heart pale gold: seen on a bright sky too; strong at the foot, gone at the top, soft at its sides
}));
orbM.visible = beam.visible = false;
scene.add(orbM, beam);
const orb = { state: "wait", t: ORB.first, x: 0, z: 0, y: 0, by: null, u: 0 };
const spawn = (at = place()) => {
  Object.assign(orb, { state: "free", ...at, y: floor(at.x, at.z), by: null });
  sons.joue("orbe");
  carteMonde(ORB_ICO, "Tohu-Bohu a perdu sa bille !", "L'orbe roule près de lui : porte-la dans un anneau à toi pour réveiller un de ses monstres", "#b98aff");
};
const prend = (b) => { Object.assign(orb, { state: "held", by: b }); sons.joue("orbe.prise", oreille(b)); spark(orb.x, orb.y + 1, orb.z, 0xc49aff, 30, 4); if (b === body) announce("Tu portes l'orbe !", RINGS.some((m) => m.owner?.home === body.card.home) ? "Va dans un anneau à toi" : "Prends d'abord un monument", "#d8b4ff"); else announce(`${b.card.nick} a pris l'orbe !`, "", "#d8b4ff"); };
const place = () => { // round the god, off his bed, on open paving
  return [10, 10.6, 11.2].flatMap((r) => [0, 1, 2, 3, 4, 5, 6, 7].sort(() => Math.random() - 0.5).map((k) => ({ x: Math.sin((k * Math.PI) / 4) * r, z: Math.cos((k * Math.PI) / 4) * r }))).find((p) => can(p.x, p.z, floor(p.x, p.z), { ...p, height: 1.5 })) ?? { x: 0, z: 12 };
};
const loose = (x, z) => { if (deep(x, z) || !cellAt(x, z)) return Object.assign(orb, { state: "wait", t: 8, by: null }); Object.assign(orb, { state: "free", x, z, y: floor(x, z), by: null }); }; // lost in lava or the void: back by the god soon
// the monsters, one a ring's region: the heavy ones asleep on the ground near the monument, the flyers circling high over it
const road = (x, z) => ["path", "stairs", "bridge", "passage"].includes(cellAt(x, z)?.type);
const lair = (m, foot) => { let best = null, top = -1; for (const r of [8, 12, 16, 20].map((d) => foot + d)) for (let a = 0; a < 6.28; a += 0.3) { const x = m.x + Math.sin(a) * r, z = m.z + Math.cos(a) * r, y = floor(x, z); if (!can(x, z, y, { x, z, height: 1.5 }) || Math.abs(y - m.y) > 1 || Math.hypot(x - m.home[0], z - m.home[1]) < foot + 12 || road(x, z)) continue; let ok = 0; for (let b = 0; b < 6.28; b += 0.5) for (let s = 2; s <= foot; s += 2) { const px = x + Math.cos(b) * s, pz = z + Math.sin(b) * s; if (can(px, pz, y, { x: px, z: pz, height: 1.5 }) && Math.abs(groundAt(px, pz, y) - y) < 0.8) ok += road(px, pz) ? -3 : 1; } if (ok > top) { top = ok; best = { x, z, y }; } } return best ?? { x: m.x + foot + 12, z: m.z, y: m.y }; }; // the most open ground just past the ring, as wide as the beast, on the ring's own level, clear of the monument and off the roads: an invincible beast with no collision lying on a path would be walked through
await vers("monstres");
const beasts = new Map(RINGS.map((m) => { // shortcut: a monster has no collision, one walks through it; give it solids if it stands in the way
  const mon = MONSTERS[m.zone](), at = mon.fly ? { x: m.home[0], z: m.home[1], y: m.y + 46 } : lair(m, mon.foot);
  mon.g.position.set(at.x, at.y, at.z);
  if (!mon.fly) mon.g.rotation.y = Math.atan2(m.x - at.x, m.z - at.z);
  scene.add(mon.g);
  mon.g.userData.cat = "monstres";
  return [m, Object.assign(mon, { m, lair: at, k: 0, u: Math.random() * 9, a: Math.random() * 6.28 })];
}));
// the god Tohu-Bohu lying on his bed at the centre, facing the Grelotte (−z), where the fountain was (09/12): bored, he breathes and blinks; his moods are the danger zones (lanceRisque)
const dieu = built.centre ? faireDieu() : null, BRUIT_DIEU = { baille: "dieu.baille", rit: "dieu.rit", rote: "dieu.rote", eternue: "dieu.eternue", applaudit: "dieu.claque", tape: "dieu.tape", roule: "dieu.roule" };
if (dieu) {
  dieu.g.position.set(0, 0.14, 0); dieu.g.scale.setScalar(kit.DIEU_TAILLE); dieu.g.userData.cat = "monstres"; scene.add(dieu.g);
  dieu.quand = (a) => { // a god is heard all over the world: placed near him, else flat and softer (his moods strike far from him)
    const k = BRUIT_DIEU[a]; if (!k) return;
    if (Math.hypot(camera.position.x, camera.position.z) < 40) sons.joue(k, { x: 0, y: 2, z: 0 }, { ref: 14 }); else sons.joue(k, null, { vol: 0.45 });
  };
  kit.ticks.push((dt) => dieu.tick(dt));
  window.dieu = dieu;
}
await monstresPrets(); // their bakes ran on the other cores (lisse.bakeAsync)
let fury = null; // the monster awake: { mon, zone, by (the carrier), t (from −5: the warning), next }
const wake = (m, c, at) => { // at: the zone the host chose
  const mon = beasts.get(m), count = {};
  for (const p of alive()) if (p.b !== c) { const z = cellAt(p.x, p.z)?.zone; if (z) count[z] = (count[z] ?? 0) + 1; }
  const zone = at ?? Object.keys(count).sort((p, q) => count[q] - count[p])[0] ?? m.zone; // where most of its foes stand
  fury = { mon, zone, by: c, t: -FURY.warn, next: 0 };
  sons.joue(`monstre.${m.zone}`);
  Object.assign(orb, { state: "wait", t: ORB.again, by: null });
  spark(m.x, m.y + 2, m.z, 0xc49aff, 60, 8); wave(m.x, m.y + 0.2, m.z, 0xc49aff, 14);
  carteMonde(`<img src="${grinUrl(c.card)}">`, `${subject(c.card)} ${c === body ? "réveilles" : "réveille"} ${mon.name} !`, `Il frappe ${ZONE[zone]} dans ${FURY.warn} s : fuis !`, c.card.hue);
  const line = document.createElement("div"); line.className = `kill ${c === body ? "mine" : ""}`;
  line.innerHTML = `${chip(c)}<span class="how">${ORB_ICO}</span><b class="lieu">${mon.name}</b>`; note(line);
};
const quest = (b, dist) => { // what a bot goes for when it has no foe in sight, or must: the orb it carries to a ring of its own (one to take first if none), a free orb within 100 m, else the nearest ring not its own
  if (orb.state === "held" && orb.by === b) { const mine = RINGS.filter((m) => m.owner?.home === b.card.home), to = [...(mine.length ? mine : RINGS)].sort((p, q) => dist(p) - dist(q))[0]; return to && { x: to.x, z: to.z, r: 2.5, must: true }; }
  if (orb.state === "free" && dist(orb) < 100) return { x: orb.x, z: orb.z, r: 0.3, must: true };
  const to = RINGS.filter((m) => m.owner?.home !== b.card.home).sort((p, q) => dist(p) - dist(q))[0];
  return to && { x: to.x, z: to.z, r: 2.5 };
};
const fireGeo = new THREE.IcosahedronGeometry(0.6, 0), fireMat = new THREE.MeshStandardMaterial({ color: 0xffb040, emissive: 0xff4a10, emissiveIntensity: 0.9, flatShading: true }), falling = []; // the dragon's fireballs, flying from its mouth to the ground
const strike = (p, kind, by, mon = fury?.mon) => { // one blow of the cataclysm on one player, with its show; mon: the debug menu's, asleep
  const { x, z } = p, y = p.y;
  sons.joue("monstre.coup", p, { ref: 12 });
  if (kind === "melt") for (let k = 0; k < 3; k++) { const m = new THREE.Mesh(fireGeo, fireMat), fx = x + (Math.random() - 0.5) * 7, fz = z + (Math.random() - 0.5) * 7, from = mon.mouth?.getWorldPosition(new THREE.Vector3()) ?? mon.g.position, T = 0.6 + Math.random() * 0.5; m.position.copy(from); scene.add(m); falling.push({ m, v: new THREE.Vector3(fx - from.x, floor(fx, fz) - from.y, fz - from.z).divideScalar(T), t: T }); }
  if (kind === "freeze") { shards(new THREE.Vector3(x, y + 1.5, z), 5); spark(x, y + 6, z, 0xbfefff, 20, 3); }
  if (kind === "blunt") { dust(x, z, 0x8a6a40, 24, 6); if (p.b) shove(p.b, 6, 0.8, Math.random() - 0.5, Math.random() - 0.5, by ?? body); }
  if (kind === "cut") { wave(x, y + 0.3, z, 0xf2f6ff, 5); for (let k = 0; k < 16; k++) { const a = Math.random() * 6.28, r = 1 + Math.random() * 3; spark(x + Math.sin(a) * r, y + Math.random() * 3, z + Math.cos(a) * r, 0xf2f6ff, 1, 4); } }
  if (p.b) blow(p.b, kind, FURY.damage, Math.random() - 0.5, Math.random() - 0.5, by, MONSTRE[kind]);
};
kit.ticks.push((dt) => {
  const ps = alive();
  if ((said -= dt) <= 0) annonce.classList.remove("on");
  for (const m of RINGS) {
    const inside = ps.filter((p) => Math.hypot(p.x - m.x, p.z - m.z) < RING_R && Math.abs(p.y - m.y) < 3), sides = [...new Set(inside.map((p) => p.b.card.home))]; // a monument is a team's: mates in the ring together take it, and never take it back from each other
    m.contest = sides.length > 1;
    const c = sides.length === 1 && sides[0] !== m.owner?.home ? inside[0].b.card : null;
    if (c && (!m.by || m.by.home === c.home)) { m.by ??= c; if ((m.prog += dt / CAP) >= 1) { if (!NET || NET.hote) { take(m, inside[0].b); envoie({ t: "C", r: RINGS.indexOf(m), k: idx(inside[0].b.card) }); } else m.prog = 1; } } // over the network the host alone says who took it
    else if (!m.contest) { m.prog = Math.max(0, m.prog - ((c ? 2 : 0.5) * dt) / CAP); if (!m.prog) m.by = null; } // another's half-taking undone first, twice as fast; left alone, it fades
    if (m.owner && (m.held += dt) >= HOLD) { m.held = 0; score(m.owner, PTS.hold, "hold"); }
    const hue = m.owner?.hue ?? NEUTRAL, k = Math.round(m.prog * 40);
    m.u += dt;
    m.rune.material.color.set(hue); m.inner.material.color.set(m.by?.hue ?? hue); m.flag.material.color.set(hue);
    m.rune.material.opacity = 0.6 + 0.25 * Math.sin(m.u * (m.by ? 8 : 2));
    m.inner.rotation.y = m.u * (m.by ? 1.5 : 0.3);
    m.flag.rotation.y = Math.sin(m.u * 2.3) * 0.25;
    if (k !== m.k) { m.k = k; m.bar.geometry = arc(k); m.bar.visible = k > 0; }
    m.bar.material.color.set(m.by?.hue ?? hue);
  }
  // the orb
  orb.u += dt;
  const juge = !NET || NET.hote; // over the network the host alone brings the orb, sees who takes it, drops it, wakes the monster, and tells
  if (juge && orb.state === "wait" && (orb.t -= dt) <= 0) { spawn(); envoie({ t: "O", k: 0, s: "spawn", x: r2(orb.x), z: r2(orb.z) }); }
  if (juge && orb.state === "free") { const p = ps.find((p) => Math.hypot(p.x - orb.x, p.z - orb.z) < 1.5 && Math.abs(p.y - orb.y) < 2); if (p) { prend(p.b); envoie({ t: "O", k: idx(p.b.card), s: "held" }); } }
  if (orb.state === "held") {
    const c = orb.by, at = c === body ? me : c;
    if (c.dead || (folk.indexOf(c) < 0 && c !== body)) { if (juge) { loose(at.x, at.z); envoie({ t: "O", k: 0, s: "loose", x: r2(at.x), z: r2(at.z) }); } } // fallen, or the walker left that body
    else {
      Object.assign(orb, { x: at.x, z: at.z, y: (c === body ? me.y : c.g.position.y) + c.height + 0.5 });
      const home = RINGS.find((m) => m.owner?.home === c.card.home && Math.hypot(at.x - m.x, at.z - m.z) < RING_R);
      if (juge && home && !fury) { wake(home, c); envoie({ t: "O", k: idx(c.card), s: "wake", r: RINGS.indexOf(home), zone: fury.zone }); }
    }
  }
  orbM.visible = beam.visible = !film.on() && (orb.state === "free" || orb.state === "held"); // never in the intro nor the end ceremony (user 06/12)
  if (orb.by && orb.by === body && !behind) beam.visible = false; // the walker's own pillar would stand in its eye
  orbM.position.set(orb.x, orb.y + (orb.state === "free" ? 1.2 + Math.sin(orb.u * 2) * 0.15 : 0), orb.z);
  orbT.value = orb.u; orbM.scale.setScalar(orb.state === "held" ? 0.8 : 1);
  hoopG.rotation.set(orb.u * 0.5, orb.u * 0.8, 0); hoops[0].rotation.z = orb.u * 1.3; hoops[1].rotation.z = -orb.u * 0.9;
  for (const m of motes) { const a = orb.u * (0.9 + m.k * 0.23) + m.k * 1.7, r = 0.7 + 0.12 * Math.sin(orb.u * 0.7 + m.k); m.position.set(Math.cos(a) * r, Math.sin(a * 0.6 + m.k) * 0.35, Math.sin(a) * r); }
  beam.position.set(orb.x, orb.y, orb.z);
  { const d = Math.hypot(camera.position.x - orb.x, camera.position.z - orb.z), s = Math.max(1, d / 22); beam.scale.set(s, 1, s); // as wide on screen far off as at 22 m
    beam.material.uniforms.k.value = (orb.state === "free" ? 1 : 0.6) * Math.min(1, Math.max(0.2, (d - 3) / 14)); } // faint close by: the orb is what one looks at
  orbeEl.style.display = orb.state === "held" && orb.by === body ? "block" : "none";
  if (orb.state === "held" && orb.by === body) orbeEl.textContent = fury ? "Un monstre est déjà réveillé : attends" : RINGS.some((m) => m.owner?.home === body.card.home) ? "✦ Tu portes l'orbe : va dans un anneau à toi" : "✦ Tu portes l'orbe : prends d'abord un monument";
  // the monsters: the flyers circle their monument, or the target while awake; the woken one stands up; the strike
  for (const mon of beasts.values()) {
    const mad = fury?.mon === mon, aim = mad ? fury.zone : null;
    mon.u += dt;
    mon.k = Math.max(0, Math.min(1, mon.k + (mad ? dt / 1.5 : -dt / 3)));
    if (mon.k > 0) mon.wake(mon.u, mon.k); else mon.sleep(mon.u);
    if (mon.fly) {
      const [cx, cz] = aim ? MIDDLE[aim] : [mon.lair.x, mon.lair.z], cy = aim ? floor(cx, cz) + 30 : mon.lair.y, R = aim ? 20 : 30;
      mon.a += dt * (aim ? 0.6 : 0.15);
      const tx = cx + Math.sin(mon.a) * R, tz = cz + Math.cos(mon.a) * R, g = mon.g.position, dx = tx - g.x, dz = tz - g.z;
      g.x += dx * Math.min(1, dt * 1.2); g.z += dz * Math.min(1, dt * 1.2); g.y += (cy + Math.sin(mon.u) * 1.5 - g.y) * Math.min(1, dt);
      if (Math.hypot(dx, dz) > 0.01) mon.g.rotation.y = Math.atan2(dx, dz);
    } else if (mad) { const [cx, cz] = MIDDLE[aim], to = Math.atan2(cx - mon.g.position.x, cz - mon.g.position.z); mon.g.rotation.y += Math.atan2(Math.sin(to - mon.g.rotation.y), Math.cos(to - mon.g.rotation.y)) * Math.min(1, dt * 2); }
  }
  if (fury) {
    const F = fury, was = F.t;
    F.t += dt;
    if (F.t < 0 && Math.ceil(-F.t) !== Math.ceil(-was)) { announce(`${F.mon.name[0].toUpperCase()}${F.mon.name.slice(1)} frappe ${ZONE[F.zone]} dans ${Math.ceil(-F.t)} s`, cellAt(me.x, me.z)?.zone === F.zone && F.by !== body ? "Tu es dedans : fuis ou creuse !" : "", "#ff7a5a"); if (!F.mon.fly) wave(F.mon.g.position.x, F.mon.lair.y + 0.3, F.mon.g.position.z, 0xffffff, 12); }
    if (F.t >= 0 && was < 0) announce(`${F.mon.name[0].toUpperCase()}${F.mon.name.slice(1)} frappe ${ZONE[F.zone]} !`, "", "#ff7a5a");
    if (F.t >= FURY.strike) fury = null; // six blows, 96 damage before the home bonus
    else if (F.t >= 0 && (F.next -= dt) <= 0) {
      F.next = FURY.every;
      const by = F.by === body || !folk.includes(F.by) ? undefined : F.by; // the walker's kills go to whatever body it wears
      for (const p of alive()) if (p.b !== F.by && cellAt(p.x, p.z)?.zone === F.zone) strike(juge ? p : { ...p, b: null }, F.mon.kind, by); // a guest only shows it: the host strikes, each victim's machine takes the blow
      if (cellAt(me.x, me.z)?.zone === F.zone) for (let n = 0; n < 2; n++) { shake = F.mon.kind === "blunt" ? 0.5 : 0.2; const a = Math.random() * 6.28, r = 6 + Math.random() * 12; strike({ x: me.x + Math.sin(a) * r, z: me.z + Math.cos(a) * r, y: me.y, b: null }, F.mon.kind, by); } // a blow for the show near the walker
    }
  }
  for (const f of [...falling]) { const p = f.m.position; p.addScaledVector(f.v, dt); f.m.rotation.x += dt * 5; spark(p.x, p.y, p.z, [0xffd040, 0xff6a1f][Math.floor(Math.random() * 2)], 2, 1); if ((f.t -= dt) <= 0) { spark(p.x, p.y + 0.3, p.z, 0xffb040, 30, 6); puddle(p.x, p.z, 0x4a1c0c); flames.push({ x: p.x, z: p.z, t: 2, by: fury?.by === body ? body : fury?.by, vu: !juge }); f.m.removeFromParent(); falling.splice(falling.indexOf(f), 1); } } // it leaves the ground burning 2 s
  if (shake > 0) { shake = Math.max(0, shake - dt * 0.8); camera.position.x += (Math.random() - 0.5) * shake; camera.position.y += (Math.random() - 0.5) * shake * 0.6; camera.position.z += (Math.random() - 0.5) * shake; }
  // the monument the walker stands by, top centre
  const near = RINGS.map((m) => [m, Math.hypot(me.x - m.x, me.z - m.z)]).filter(([m, d]) => d < 14 && Math.abs(me.y - m.y) < 6).sort((p, q) => p[1] - q[1])[0]?.[0];
  prise.style.display = near && body && !me.fly ? "flex" : "none";
  if (prise.style.display === "flex") {
    const who = near.by ?? near.owner, tete = prise.querySelector(".tete");
    tete.classList.toggle("vide", !who); tete.style.setProperty("--hue", who?.hue ?? "#8a7aa0");
    if (who) tete.querySelector("img").src = faceUrl(who);
    prise.querySelector(".lieu").textContent = near.name;
    prise.classList.toggle("contest", near.contest);
    const bar = prise.querySelector(".jauge i");
    bar.style.width = `${(near.by || near.contest ? near.prog : near.owner ? near.held / HOLD : 0) * 100}%`;
    prise.style.setProperty("--cap", (near.by ?? near.owner)?.hue ?? NEUTRAL);
    prise.querySelector(".etat").textContent = near.contest ? "Contesté ! Chasse les autres de l'anneau" : near.by ? `${subject(near.by)} ${near.by === body.card ? "prends" : "prend"}… ${Math.ceil((1 - near.prog) * CAP)} s` : near.owner ? `${near.owner.home === body.card.home ? "À ton équipe" : `À l'équipe ${TEAM[near.owner.home][0]}`} · +1 dans ${Math.ceil(HOLD - near.held)} s` : "Libre · reste seul dans l'anneau 10 s";
  }
});
// the rings and the orb on a map: an octagon in the holder's colour (its face inside on the close map), the taking as an arc round it; the orb a violet gem
const sites = (g, at, k, big) => {
  g.save(); g.lineJoin = "round"; const W = g.canvas.width / g.getTransform().a; // the map's own units (440, 720), its canvas sized to the screen (maps)
  for (const m of RINGS) {
    const [u, v] = at(m.x, m.z), r = big ? Math.max(16, RING_R * k) : 11;
    if (u < -40 || u > W + 40 || v < -40 || v > W + 40) continue;
    g.beginPath(); for (let i = 0; i < 8; i++) { const a = ((i + 0.5) * Math.PI) / 4; g.lineTo(u + Math.cos(a) * r, v + Math.sin(a) * r); } g.closePath();
    g.fillStyle = m.owner?.hue ?? NEUTRAL; g.fill(); g.lineWidth = big ? 2 : 1.5; g.strokeStyle = "#241a2c"; g.stroke();
    if (big && m.owner) { g.save(); g.clip(); g.drawImage(faces.get(m.owner), u - r * 0.85, v - r * 0.85, r * 1.7, r * 1.7); g.restore(); }
    else { g.fillStyle = "#241a2c"; g.fillRect(u - (big ? 2 : 1.5), v - r * 0.55, big ? 4 : 3, r * 1.1); g.beginPath(); g.moveTo(u, v - r * 0.55); g.lineTo(u + r * 0.55, v - r * 0.3); g.lineTo(u, v - r * 0.05); g.fill(); } // a little flag
    if (m.prog > 0) { g.beginPath(); g.arc(u, v, r + (big ? 7 : 5), -Math.PI / 2, -Math.PI / 2 + m.prog * Math.PI * 2); g.lineWidth = big ? 7 : 4; g.strokeStyle = m.by?.hue ?? "#fff"; g.stroke(); }
  }
  g.restore();
};
const gem = (g, at, big) => { // the orb over everything, the faces too: it is what one looks for
  if (orb.state === "free" || orb.state === "held") {
    g.save();
    const [u, v] = at(orb.x, orb.z), r = (big ? 13 : 9) * (1 + 0.12 * Math.sin(orb.u * 5));
    g.shadowColor = "#c49aff"; g.shadowBlur = 16;
    g.beginPath(); g.moveTo(u, v - r); g.lineTo(u + r * 0.75, v); g.lineTo(u, v + r); g.lineTo(u - r * 0.75, v); g.closePath();
    g.fillStyle = "#d8b4ff"; g.fill(); g.shadowBlur = 0; g.lineWidth = 1.5; g.strokeStyle = "#241a2c"; g.stroke();
    g.restore();
  }
};
Object.assign(window, { RINGS, orb, owners, beasts, nests, holds, die, take: (i, b = body) => take(RINGS[i], b), spawnOrb: () => spawn(), wake: (i, c = body) => wake(RINGS[i], c), fury: () => fury, corps: () => body, shield, boons });
// the ground under the feet: the pack ice slides and runs half again as fast, the cold's high plateau deep in powder and the desert's soft dunes (striped all over) slow the walker, the feet sinking in
const soilAt = (x, z) => (F?.floe?.(x, z) ? "ice" : cellAt(x, z)?.zone === "froid" && F?.kind(x, z) === "powder" ? "powder" : cellAt(x, z)?.zone === "desert" && D?.kind(x, z) === "dune" ? "dune" : null);
const PACE = { powder: 0.6, dune: 0.7, ice: 1.5 }, SINK = { powder: 0.3, dune: 0.15 };
window.soilAt = soilAt;
const frame = (dt) => {
  const S = body?.dead ? null : body?.sort?.k, f = S === "piment" ? 1 : keys.has("KeyW") - keys.has("KeyS"), r = (keys.has("KeyD") - keys.has("KeyA")) * (S === "hypnose" ? -1 : 1), soil = soilAt(me.x, me.z); // a spell on the walker: the chilli runs it on, the hypnosis swaps its sides
  if (S === "danse") me.yaw += dt * 5; // turning on the spot
  if (S === "broche") me.yaw += dt * 6; // turned on the spit (R)
  if (S === "boule" && !flight) { const s = body.sort; if (s.n > 0) { for (let i = 0; i < 8; i++) { const a = Math.random() * 7, R = 2.5 + Math.random() * 2.5, x = me.x + Math.sin(a) * R, z = me.z + Math.cos(a) * R; if (can(x, z, me.y)) { flight = { x: me.x, z: me.z, y: me.y, to: { x, z, y: groundAt(x, z, me.y) }, t: 0, h: 2, dur: 0.8 }; s.n--; break; } } } else s.t = 0; } // three bounces, each its own way
  if (fly(dt)) me.eye = me.y + EYE; // in the air the eye keeps with the body
  else {
    if (f || r) me.fly = false;
    const wish = (SPEED * (wet(me.x, me.z, me.y) ? 0.45 : 1) * (PACE[soil] ?? 1) * (body ? (body.dead ? 0 : (body.pace ?? 1) * hopping(body)) : 1) * (boon(body, "plume") ? POWER.plume : 1) * (me.stun > 0 || shield.on || CALE.has(S) ? 0 : S === "gonfle" ? 0.45 : S === "piment" ? 1.4 : 1)) / (Math.hypot(f, r) || 1), sin = Math.sin(me.yaw), cos = Math.cos(me.yaw), from = me.y;
    const grip = soil === "ice" ? Math.min(1, dt * 1.5) : 1; // on the ice the body keeps its way and turns slowly
    me.vx += ((-sin * f + cos * r) * wish - me.vx) * grip;
    me.vz += ((-cos * f - sin * r) * wish - me.vz) * grip;
    if (rush) { me.vx = rush.vx; me.vz = rush.vz; } // a slide or a charge: straight on, the keys do nothing
    if (Math.hypot(me.vx, me.vz) < 0.05) me.vx = me.vz = 0;
    if (!me.fly && (me.vx || me.vz)) {
      const nx = me.x + me.vx * dt, nz = me.z + me.vz * dt, l = Math.hypot(me.vx, me.vz), pass = (x, z) => (me.vy && body && deep(x, z)) || can(x, z, from); // in a jump, over a hole: across it if the leap is long enough
      if (!me.vy) { if (!deep(me.x, me.z)) me.lip = me.y; if (body && !body.dead && !flight && deep(nx, nz)) tumble(nx, nz, me.vx / l, me.vz / l, 0.25, 0.5); } // walked into it: no invisible wall (user 2026-11-30)
      if (pass(me.x + me.vx * dt, me.z)) me.x += me.vx * dt; else me.vx = 0; // one axis at a time, to slide along the walls
      if (pass(me.x, me.z + me.vz * dt)) me.z += me.vz * dt; else me.vz = 0;
      const g = groundAt(me.x, me.z, from);
      if (!me.vy && g < me.y - STEP) me.vy = -0.01; // off a ledge: a fall, not a snap down
      else me.y = me.vy ? Math.max(me.y, g) : g; // in a jump the ground only catches it
    }
    if (me.vy) { // in the air; the owl's fall slowed to a glide
      me.vy -= GRAVITY * dt * (me.vy < 0 && body?.card.name === "Chouette" ? 0.3 : 1);
      me.y += me.vy * dt;
      if (body && !body.dead && !flight && me.vy < 0 && deep(me.x, me.z) && me.y < (me.lip ?? me.y) - 0.6) { const l = Math.hypot(me.vx, me.vz) || 1; me.vy = 0; tumble(me.x, me.z, me.vx / l, me.vz / l, 0, 0.4); } // the leap fell short: down the hole
      const g = groundAt(me.x, me.z, me.y);
      if (me.y <= g) { Object.assign(me, { y: g, vy: 0 }); sons.joue("atterrit"); if (body && !body.dead && !flight && deep(me.x, me.z)) tumble(me.x, me.z, 0, 0, 0, 0.4); } // landed in it
    }
  }
  const legs = body ? body.legs.filter((l) => l.parent).length : 2, crouch = (body?.dead ? 0.2 : legs ? 1 : 0.4), hop = legs === 1 ? (0.3 * body.air - 0.12 * body.squat) * Math.min(1.5, body.height) : 0; // no legs: crawling; one: hopping, a dip as it lands
  if (!me.fly) me.eye += (me.y + EYE * crouch + hop - (SINK[soil] ?? 0) + (S === "gonfle" ? 0.5 : 0) - me.eye) * (me.vy ? 1 : Math.min(1, dt * 12)); // a jump is not smoothed away
  const D0 = body?.dead; // the death cam (user 03/12): its own body seen from outside, its killer in the frame, a slow drift, the mouse turning round it
  if (D0 && D0.yaw === undefined) { const k = D0.by, by = k && Math.hypot(k.g.position.x - me.x, k.g.position.z - me.z) < 25 ? k : null; D0.yaw = me.yaw; me.yaw = by ? Math.atan2(me.x - by.g.position.x, me.z - by.g.position.z) - 0.3 : me.yaw + 2.3; me.pitch = -0.3; const f = D0.yaw + Math.PI - me.yaw; D0.face = Math.atan2(Math.sin(f), Math.cos(f)); } // first its face (user 03/12: the « o » is the fun), then round to the killer (none: a three-quarter view) // beyond the body, the killer: a little to the left (the maps are on the right) so it does not hide it
  if (D0) me.pitch = Math.max(-1.3, Math.min(-0.05, me.pitch));
  if (hud.classList.contains("mortcam") !== !!D0) { hud.classList.toggle("mortcam", !!D0); if (!D0) requestAnimationFrame(tient); }
  if (D0) { const left = Math.max(0, MORT - D0.t), txt = left > 0.4 ? `Retour dans ${Math.ceil(left)}` : "Retour !", r = $("#retour b"); if (r.textContent !== txt) r.textContent = txt; $("#retour u").style.transform = `scaleX(${1 - left / MORT})`; }
  const roll = D0 ? 0 : legs === 1 ? (body.legs[0].parent ? 0.07 : -0.07) : me.stun > 0 ? Math.sin(clock * 5) * 0.05 * Math.min(1, me.stun * 2) : S === "boule" && flight ? clock * 9 : S === "danse" ? Math.sin(clock * 6) * 0.08 : 0; // the view leans toward the missing leg, sways stunned, falls over when down
  const yawC = D0 ? me.yaw + D0.face * (1 - smooth01((D0.t - (D0.lag ?? 0) - 0.5) / 1.1)) + 0.25 * Math.sin(D0.t * 0.7) : me.yaw; // the face till the surprise has played, then it turns to the killer
  camera.rotation.set(me.pitch, yawC, roll);
  if (body?.dead) { red = Math.max(red, 0.25); // a light veil: the death cam is there to watch the death (0.7 hid it, audit 03/12)
  if ((body.dead.t += dt) > MORT) { const { exile } = body.dead, bed = DEBUG ? null : rebirth(body.card, exile), card = body.card; if (bed) Object.assign(me, { x: bed.x, z: bed.z, y: floor(bed.x, bed.z), vx: 0, vz: 0, vy: 0 }); else if (fell) Object.assign(me, fell); fell = null; embody(SPECIES.findIndex((f) => f.card === card) + 1); if (bed && exile) announce("En exil", `${RINGS.find((m) => m.zone === HOMES[card.home][0])?.name ?? "Ton monument"} n'est plus aux tiens : reprends-le pour revenir à l'abri`, "#ff9a6a"); } } // back whole 4 s later at home, 7 s in exile
  if (body) {
    const limbs = limbsOf(body), hot = limbs.find((p) => p.userData.burn > 0);
    frost.style.opacity = ["freeze", "shatter"].includes(body.dead?.how) ? 1 : body.sort?.k === "glacon" ? 0.9 : limbs.some((p) => p.userData.frozen > 0) ? 0.75 : 0;
    scald.style.opacity = hot ? 0.55 + 0.2 * Math.sin(clock * 14) : 0;
    if (hot) scald.style.background = `radial-gradient(ellipse at center,transparent 40%,#${hot.userData.goo.getHexString()}e0)`;
  } else frost.style.opacity = scald.style.opacity = 0;
  if (body) {
    const speed = flight ? 0 : Math.hypot(me.vx, me.vz), gait = Math.min(1, speed / 1.5);
    body.g.visible = behind || !!D0;
    body.g.position.set(me.x, me.eye - EYE * crouch, me.z); // the feet sink with the eye
    Object.assign(body, { x: me.x, z: me.z });
    body.g.rotation.y = (D0 ? D0.yaw : me.yaw) + Math.PI; // dead: it lies the way it fell
    stand(body, (body.u += dt * (legs === 1 ? body.legPace : Math.max(1, speed / 2.5))), gait);
    touchdown(body);
    foule(body, me, gait);
    const mouille = wet(me.x, me.z, me.y); if (mouille && !body.mouille) sons.joue("plouf"); body.mouille = mouille;
    paws(dt, gait);
  }
  held.visible = !!body && !behind && !me.fly && !D0; // no paws on a fixed camera
  if (behind || D0) { // over the right shoulder as in The Witcher 3 (user 03/12): close, the body at ~40 % of the width, half the screen's height; dead: further, round it, centred on it. Pulled in before the first wall between the eye and it
    const d = D0 ? 2.2 + body.height * 1.6 : 0.8 + body.height, c = Math.cos(me.pitch), side = D0 ? 0 : d * 0.3, x = me.x + Math.sin(yawC) * c * d + Math.cos(yawC) * side, z = me.z + Math.cos(yawC) * c * d - Math.sin(yawC) * side;
    const y = Math.max(me.eye + (D0 ? 0.3 : 0.1 + body.height * 0.15) + Math.sin(-me.pitch) * d, floor(x, z) + 0.4), n = Math.ceil(Math.hypot(x - me.x, y - me.eye, z - me.z) / 0.25);
    let k = 0; while (k < n && !blocked(me.x + ((x - me.x) * (k + 1)) / n, me.eye + ((y - me.eye) * (k + 1)) / n, me.z + ((z - me.z) * (k + 1)) / n)) k++;
    const f = k === n ? 1 : Math.max(0, k - 1) / n; // a step short of the wall
    camera.position.set(me.x + (x - me.x) * f, me.eye + (y - me.eye) * f, me.z + (z - me.z) * f);
  } else camera.position.set(me.x, me.eye, me.z);
  weather(dt);
  for (const tick of kit.ticks) try { tick(dt); } catch (e) { plante(e, "tick"); } // one failing no longer stops the others, nor the frames
  hudDt += dt; if (perf?.on("hud") !== false && ++hudN % LEGER.hud === 0) { screen(hudDt); hudDt = 0; } // the light mode: the HUD every other frame, its clocks on the summed time
  veil.material.uniforms.time.value += dt;
  for (const h of heaps) { if (h.down) h.position.y = Math.max(h.wall.base, h.position.y - (h.v += 25 * dt) * dt); h.wall.y = h.down && h.position.y < h.wall.base + 2 ? h.wall.base + 3 : -1e3; } // it falls, and bars the way once down; cleared at once
  for (const g of grilles) { const to = g.down ? 0.25 : 3.3, y = g.position.y; g.position.y = g.wall.y0 = y + Math.max(-dt * 5, Math.min(dt * 1.2, to - y)); } // it falls hard, it rises slowly
  const fc = film.cible(), ax = fc ? fc.x : me.x - Math.sin(me.yaw) * 12, az = fc ? fc.z : me.z - Math.cos(me.yaw) * 12; // where the eye looks, roughly
  if (Math.hypot(ax - sun.target.position.x, az - sun.target.position.z) > 8) { follow(ax, az); renderer.shadowMap.needsUpdate = true; } // by jumps, the shadows' texels not crawling at every step
  for (const s of shady) { const far = (s.g.position.x - camera.position.x) ** 2 + (s.g.position.z - camera.position.z) ** 2 > SHADOW_NEAR * SHADOW_NEAR; if (far === s.on) { s.on = !far; for (const m of s.casters) m.castShadow = s.on; } }
  for (const g of small) { g.visible = !g.userData.cache && (g.position.x - camera.position.x) ** 2 + (g.position.z - camera.position.z) ** 2 < (tiny.has(g) ? NEAR_TINY * NEAR_TINY * LEGER.vie ** 2 : gens.has(g) ? NEAR * NEAR : NEAR * NEAR * LEGER.vie ** 2); if (!gens.has(g)) g.matrixWorldAutoUpdate = g.visible; } // a hidden beast waits: its matrices too (three walks every child each frame); never a player, whose pieces the shots read
  for (const c of kit.chunks) { const d = c.boundingSphere.distanceToPoint(camera.position); c.visible = d < scene.fog.far && (!c.userData.lod || (c.userData.lod === 1) === (d < kit.LOD_D)); } // past the fog, nothing shows; the stones rounded near, boxes far (kit.instances far)
  renderer.shadowMap.needsUpdate ||= ++shadowed % LEGER.ombre === 0; // the shadows drawn every other frame, at once when their box jumps
  vx.U.vxT.value = clock;
  vx.tickWater();
  if (campfire) { campfire.visible = Math.hypot(campfire.position.x - camera.position.x, campfire.position.z - camera.position.z) < scene.fog.far; if (campfire.visible) campfire.step(dt, clock, renderer, camera); }
  // the essences (user 02/12 « ramassage en marchant dessus »): one where a body burnt away, still floating once its owner is back, picked up by the first living hero to walk on it
  for (const b of body ? [body, ...folk] : folk) {
    const D = b.dead; if (!D?.mort || D.soul || D.worth === undefined) continue;
    deathClock(D); if (D.t < D.still) continue;
    D.soul = true; souls.splice(0, souls.length, ...souls.filter((so) => so.b.card !== b.card)); // one a species: a new death takes its place
    souls.push({ b, x: b.g.position.x, y: b.g.position.y, z: b.g.position.z, age: D.t - D.still, got: -1, worth: D.worth });
    sons.joue("essence.nait", b.g.position);
  }
  for (const so of [...souls]) {
    so.age += dt;
    if (so.got >= 0) { if ((so.got += dt) > 0.6) souls.splice(souls.indexOf(so), 1); continue; }
    if (so.age < EDUR || (NET && !NET.hote)) continue; // the body still burning; over the network the host alone sees who walks on it (event E)
    const by = [...(body && !body.dead ? [[body, me.x, me.y, me.z]] : []), ...folk.filter((f) => !f.dead && f.g.parent).map((f) => [f, f.x, f.gy ?? floor(f.x, f.z), f.z])].find(([, x, y, z]) => Math.hypot(x - so.x, z - so.z) < 1 && Math.abs(y - so.y) < 1.6);
    if (!by) continue;
    envoie({ t: "E", k: idx(so.b.card), by: idx(by[0].card) });
    ramasse(so, by[0]);
  }
  if (NET) diffuser(dt);
  const seen = [...(body ? [body, ...folk] : folk), ...staged].filter((b) => b.g.parent && b.g.visible);
  // the paws in the eye, smooth: the slot's copy gives the pose, heros.js draws the arm (the weapon in the fist) where it is; the right one holds, the left once the right is gone
  let fpv = null; cuit.on = false;
  if (heroes.ready && held.visible && body && !body.dead && cuire()) held.visible = false; // baked pictures, shown after the heroes
  else if (heroes.ready && held.visible && body && !body.dead) {
    const used = new Set(), paws = [];
    for (const sl of fp.slots) {
      if (!sl.g.visible || !sl.paw) continue;
      const holding = sl.holds && !fp.out && !used.has(2), pc = holding ? 2 : sl.lost && used.has(3) ? 2 : 3; // the weapon flying: an empty paw; both arms lost, two stumps
      if (used.has(pc)) continue;
      used.add(pc); paws.push({ o: sl.paw, pc, mirror: (sl.i === 0) !== (pc === 2), stump: !!sl.lost });
    }
    fpv = { b: body, k: fp.k, wk: fp.wk, paws };
    fpVu = fpv; // the doll's pins on my arms: the side the eye sees
    held.visible = false; // the old copies only lend their pose
  }
  if (perf) { perf.mark(); if (!perf.on("pattes")) fpv = null; if (!perf.on("ombres")) renderer.shadowMap.needsUpdate = false; }
  const mort = !!body?.dead; if (gris.mort && !mort) grisFlash(0); gris.mort = mort; // grey from the death to the respawn (who killed it stands out), then the colour back in 0.6 s
  grisZones(dt); gris.t += dt; grisK.value = Math.max(gris.base, prolong ? 0.5 : 0, mort ? 1 : 0, gris.t < gris.hold ? 1 : 1 - (gris.t - gris.hold) / 0.6);
  heroes.hide([...seen, ...leurres], renderer.shadowMap.needsUpdate);
  perf?.hide();
  renderer.render(scene, camera);
  perf?.show();
  heroes.draw(perf ? perf.heroes(seen) : seen, camera, scene, SUNDIR, clock, fpv, perf?.on("morts") === false ? [] : souls);
  for (const d of heroes.ready ? leurres : []) { // a fake: its maker's smooth body drawn once more where it stands (one hero a species a draw)
    const g = d.by.g, was = g.position.clone();
    g.position.set(d.x, d.gy + d.lift, d.z); g.updateWorldMatrix(true, true); heroes.draw([d.by], camera, scene, SUNDIR, clock, null, []); g.position.copy(was); g.updateWorldMatrix(true, true);
  }
  heroes.show();
  if (cuit.on) { renderer.autoClear = false; renderer.render(cuit.scene, cuit.cam); renderer.autoClear = true; }
  if (glaces.children.length > 2) { renderer.autoClear = false; renderer.render(glaces, camera); renderer.autoClear = true; } // the ice round the iced, over them
};
// ---- the game over the network (user 02/12: « une machine hôte à un endroit et les autres ailleurs … très sensible à la latence … le strict minimum »). Each body has one owner:
// one's own body is one's machine's, the bots the host's. Elsewhere it is a puppet: moved by its owner's positions (src/etat.js, ~10 bytes, 20–30 a second, on a channel
// that never sends again), shown DELAI ms late, smoothed between two packets. Its throws come as events and fly everywhere; a hit on a puppet only shows, the victim's own
// machine decides the harm and tells its limbs and its death; points are counted by the scorer's machine and told to all. The host passes a guest's events on.
const DELAI = Number(asked.get("interp") ?? 100); // ms: two packets apart at 20 a second, and the jitter
const recus = new Map(), horloge = new Map(); // host: each guest's body as last received, passed on; per sender, its clock against ours (the smallest arrival − sent seen)
let netT = 0;
const idx = (card) => SPECIES.findIndex((f) => f.card === card);
const corpsDe = (k) => { const c = SPECIES[k]?.card; return !c ? null : body?.card === c ? body : folk.find((f) => f.card === c) ?? null; };
const ownsCard = (card) => !NET || card === body?.card || (NET.hote && BOTS.has(card.name));
const envoie = (e) => NET?.evt(e);
const r2 = (v) => Math.round(v * 100) / 100;
const MOT = /^[a-z]{2,12}$/; // a kind, a reason: from another machine, only a short word
const tirs = (b, n) => envoie({ t: "T", k: idx(b.card), p: r2(b.build.power ?? 1), s: shots.slice(-n).map((d) => [d.x, d.y, d.z, d.vx, d.vy, d.vz].map(r2)) });
const diffuser = (dt) => { // our bodies' positions: a guest its own, 30 a second; the host its own, its bots and the guests' last ones, 20 a second
  const every = NET.hote ? 1 / 20 : 1 / 30;
  if ((netT += dt) < every) return;
  netT = Math.min(netT - every, every);
  const list = body ? [{ k: idx(body.card), x: me.x, y: body.g.position.y, z: me.z, yaw: body.g.rotation.y, f: (shield.on ? BOUCLIER : 0) | (me.stun > 0 ? ETOURDI : 0) | sortF(body) }] : [];
  if (NET.hote) { for (const b of folk) if (!b.net) list.push({ k: idx(b.card), x: b.x, y: b.g.position.y, z: b.z, yaw: b.g.rotation.y, f: (b.stun > 0 ? ETOURDI : 0) | sortF(b) }); list.push(...recus.values()); }
  if (!list.length) return;
  const buf = coder(performance.now(), list);
  NET.etat(buf); NET.vu.out++; NET.vu.outB += buf.byteLength;
};
const recevoir = (buf, de) => { // de: the sender (a guest's species for the host)
  const p = decoder(buf); if (!p || !NET) return;
  NET.vu.in++; NET.vu.inB += buf.byteLength;
  const now = performance.now(), o = Math.min((horloge.get(de) ?? Infinity) + 0.02, now - p.t); // creeping up a little: a clock that drifts, a route that changed
  horloge.set(de, o);
  for (const c of p.corps) {
    const b = corpsDe(c.k);
    if (!b?.net || (NET.hote && SPECIES[c.k].card.name !== de)) continue; // a guest moves only its own body
    if (NET.hote) recus.set(c.k, c);
    const t = p.t + o, B = b.buf;
    if (B.length && t <= B.at(-1).t) continue; // out of order: an older one
    B.push({ ...c, t });
    while (B.length > 2 && B[1].t < now - DELAI - 1000) B.shift();
  }
};
const pantin = (b, dt) => { // where its owner was DELAI ms ago, between the two packets round it; past the last one, carried on 0.25 s at its speed, then held
  const B = b.buf, t = performance.now() - DELAI;
  if (!B?.length) return;
  const j = B.findIndex((s) => s.t > t);
  let x, y, z, yaw, f;
  if (j > 0) { const a = B[j - 1], c = B[j], k = (t - a.t) / (c.t - a.t); x = a.x + (c.x - a.x) * k; y = a.y + (c.y - a.y) * k; z = a.z + (c.z - a.z) * k; yaw = cap(a.yaw, c.yaw, k); f = c.f; }
  else if (j === 0 || B.length < 2) ({ x, y, z, yaw, f } = B[0]);
  else { const a = B.at(-2), c = B.at(-1), e = Math.min(t - c.t, 250) / Math.max(1, c.t - a.t); x = c.x + (c.x - a.x) * e; y = c.y; z = c.z + (c.z - a.z) * e; yaw = c.yaw; f = c.f; }
  const speed = Math.hypot(x - b.x, z - b.z) / Math.max(dt, 1e-3);
  Object.assign(b, { x, z, gy: y, h: yaw, netF: f });
  if (f & ETOURDI && Math.random() < dt * 5) spark(x, y + b.height + 0.15, z, 0xffe14a, 1, 0.6); // its stars
  b.g.position.set(x, y, z); b.g.rotation.y = yaw; b.g.userData.cache = !!(f & CACHE); // under the ground, or flying the map: not drawn (the frame's nearness test reads it)
  b.vNet = (b.vNet ?? 0) + (Math.min(speed, 12) - (b.vNet ?? 0)) * Math.min(1, dt * 10); // smoothed: a frame between two packets moves it twice
  stand(b, (b.u += dt * Math.max(1, b.vNet / 2.5)), Math.min(1, b.vNet / 1.5));
  foule(b, b, Math.min(1, b.vNet / 1.5));
};
const tirDe = (e) => { // a throw seen at its owner's: the same shots, from its puppet
  const b = corpsDe(e.k);
  if (!b?.net || !Array.isArray(e.s)) return;
  b.model ??= model(b.shot, b.g.scale.x * (b.shot.size ?? 1));
  for (const a of e.s.slice(0, 12)) {
    if (!Array.isArray(a) || a.length !== 6 || !a.every(Number.isFinite)) continue;
    const [x, y, z, vx, vy, vz] = a, m = b.model.clone();
    scene.add(m);
    shots.push({ s: b.shot, m, x, y, z, vx, vy, vz, t: 0, stuck: 0, roll: 0, power: Math.min(3, Math.max(0, +e.p || 1)), from: b });
  }
  feinte(b, Math.min(12, e.s.length));
  sons.joue(`tir.${b.card?.name}`, oreille(b));
};
const mortDe = (e) => { // a death told by its owner: the puppet dies the same death, the killer's machine scores it
  const b = corpsDe(e.k);
  if (!b?.net || b.dead || !MOT.test(e.how)) return;
  const k = Number.isInteger(e.by) && e.by >= 0 ? corpsDe(e.by) : null;
  Object.assign(b, { by: k, byT: k ? clock : -99 });
  distant++;
  try { die(b, e.how, { mort: MORTS[e.mort] !== undefined ? e.mort : undefined, vx: +e.vx || 0, vz: +e.vz || 0 }); } finally { distant--; }
};
const membreDe = (e) => { // a limb lost at its owner's
  const b = corpsDe(e.k), m = /^(arm|leg)([01])$/.exec(e.w ?? "");
  const part = !b?.net || b.dead ? null : e.w === "head" ? b.head : e.w === "tail" ? b.tail : m ? b[`${m[1]}s`][+m[2]] : null;
  if (!part?.parent) return;
  const k = Number.isInteger(e.by) && e.by >= 0 ? corpsDe(e.by) : null;
  if (k) Object.assign(b, { by: k, byT: clock }); // the blow was seen on the taker's machine only: without it the limb's point went nowhere (net test 03/12)
  distant++;
  try { lose(b, part, MOT.test(e.how) ? e.how : "cut", { vx: 0, vz: 0 }); } finally { distant--; }
};
const pointsDe = (e) => { // points counted on the scorer's machine
  const c = SPECIES[e.k]?.card;
  if (!c || !points.has(c) || !Number.isFinite(e.n) || Math.abs(e.n) > 60) return;
  const by = {};
  for (const [k, v] of Object.entries(e.by ?? {})) if (MOT.test(k) && Number.isFinite(v)) by[k] = v;
  crediter(c, e.n, by);
};
const ramasse = (so, b) => { // an essence walked on: an enemy scores its points (on its own machine, gain sees to it); a teammate (or its owner) only keeps them from the enemy
  so.got = 0;
  sons.joue("essence", so);
  const foe = b.card.home !== so.b.card.home;
  if (foe) gain(b.card, so.worth, "essence");
  if (b === body) announce(foe ? `Essence ramassée · +${so.worth}` : "Essence sauvée", foe ? `celle de ${so.b.card.nick}` : `celle de ${so.b.card.nick} : l'ennemi ne l'aura pas`, "#FFD84A");
};
const ramasseDe = (e) => { // the host saw it walked on
  const of = SPECIES[e.k].card, b = Number.isInteger(e.by) ? corpsDe(e.by) : null, so = souls.find((s) => s.b.card === of && s.got < 0);
  if (!b) return;
  if (so) ramasse(so, b); else { const d = corpsDe(e.k)?.dead; if (d) d.soul = true; } // not risen here yet: it never will
};
const priseDe = (e) => { // the host saw a monument taken
  const m = RINGS[e.r], b = corpsDe(e.k);
  if (m && b && m.owner !== b.card) take(m, b);
};
// a blow, a shove, a pull by an action, a trap, a monster: the machine that saw it tells the target's, which alone plays it (k: who did it, v: the target)
const COUPS = new Set(["blunt", "pierce", "cut", "melt", "freeze"]);
const fini = (...v) => v.every(Number.isFinite);
const cibleDe = (e) => { const t = Number.isInteger(e.v) ? corpsDe(e.v) : null; return t && !t.net && !t.dead ? t : null; };
const coupDe = (e) => {
  const t = cibleDe(e), by = corpsDe(e.k);
  if (!t || !COUPS.has(e.w) || !fini(e.d, e.vx, e.vz)) return;
  blow(t, e.w, Math.min(60, Math.max(0, e.d)), e.vx, e.vz, by === body ? undefined : by, MORTS[e.m] !== undefined ? e.m : undefined, Math.min(3, Math.max(0, +e.p || 1)));
};
const pousseDe = (e) => {
  const t = cibleDe(e), by = corpsDe(e.k);
  if (!t || !by || !fini(e.sv, e.st, e.dx, e.dz)) return;
  shove(t, Math.min(15, Math.max(0, e.sv)), Math.min(3, Math.max(0, e.st)), e.dx, e.dz, by);
};
const MONTRE = { // another machine's action, for the eye only: what it does comes from its owner (H, S, F, W); the charge shows by the body moving, a spell by the target's flags
  Morse: (b) => wave(b.x, b.g.position.y + 0.15, b.z, 0xbfe8ff, 6),
  Manchot: (b, fx, fz, c) => { if (c) givre(b, c); },
  Fennec: (b, fx, fz, c, e) => { const m = Array.isArray(e?.m) && e.m.length === 4 && fini(...e.m) ? [[e.m[0], e.m[1]], [e.m[2], e.m[3]]] : null; if (m && m.every(([x, z]) => Math.hypot(x - b.x, z - b.z) < 12)) setTimeout(() => !b.dead && mirage(b, fx, fz, m), DELAI); }, // checked: numbers, near it
  Varan: (b, fx, fz, c) => { if (c) { const p = ou(c); spark(p.x, p.y + c.height, p.z, 0xff4a10, 16, 1.2); } },
  Chouette: (b, fx, fz) => { const h = Math.atan2(fx, fz); for (let k = 0; k < 40; k++) { const r = 1 + Math.random() * 9, a = h + (Math.random() - 0.5) * 1.2; spark(b.x + Math.sin(a) * r, b.g.position.y + b.height * 0.6 + Math.random(), b.z + Math.cos(a) * r, k % 2 ? 0xb07cff : 0xffffff, 1, 3); } },
  Lapin: (b, fx, fz, c) => { fumee(b); if (c) fumee(c); },
};
const sortRecu = (e) => { const t = cibleDe(e), by = corpsDe(e.k); if (t && by && Number.isInteger(e.s) && SORTK[e.s]) ensorcele(t, SORTK[e.s], by); };
const troqueRecu = (e) => { // the rabbit's hat: this body to where the rabbit stood
  const t = cibleDe(e), by = corpsDe(e.k), at = t && ou(t);
  if (!t || !by || !fini(e.x, e.y, e.z) || Math.hypot(e.x - at.x, e.z - at.z) > 25 || mates(by, t) || (t === body && shield.on)) return;
  poser(t, e.x, e.z, e.y); Object.assign(t, { by, byT: clock }); if (t === body) subi("chapeau", by);
};
const actionDe = (e) => {
  const b = corpsDe(e.k), c = Number.isInteger(e.c) && e.c >= 0 ? corpsDe(e.c) : null;
  if (b?.net && !b.dead && fini(e.fx, e.fz)) MONTRE[b.card.name]?.(b, e.fx, e.fz, c, e);
};
const orbeDe = (e) => { // the host moved the orb on
  const b = corpsDe(e.k), xz = fini(e.x, e.z) && Math.abs(e.x) < 200 && Math.abs(e.z) < 200;
  if (e.s === "spawn" && xz) spawn({ x: e.x, z: e.z });
  else if (e.s === "held" && b) prend(b);
  else if (e.s === "loose" && xz) loose(e.x, e.z);
  else if (e.s === "wake" && b && Number.isInteger(e.r) && RINGS[e.r] && Object.hasOwn(ZONE, e.zone) && !fury) wake(RINGS[e.r], b, e.zone);
};
const coeurDe = (e) => { const h = Number.isInteger(e.i) ? hearts[e.i] : null, b = corpsDe(e.k); if (h && b?.net) soigne(h, b); }; // a heart taken by another machine's body
const bonusDe = (e) => {
  const o = Number.isInteger(e.i) ? boons[e.i] : null, b = corpsDe(e.k);
  if (!o || !b?.net || !Object.hasOwn(BOONS, e.w)) return;
  o.kind = e.w; if (Object.hasOwn(BOONS, e.n)) o.next = e.n;
  prendBonus(o, b);
};
const piegeDe = (e) => { // a trap stepped in at its victim's: gone here too
  const b = corpsDe(e.k), t = fini(e.x, e.z) && traps.filter((t) => Math.hypot(t.x - e.x, t.z - e.z) < 2).sort((p, q) => Math.hypot(p.x - e.x, p.z - e.z) - Math.hypot(q.x - e.x, q.z - e.z))[0];
  if (!b?.net || !t) return;
  spark(t.x, t.y + 0.3, t.z, 0xc8d0dc, 18, 1.5); scene.remove(t.m); traps.splice(traps.indexOf(t), 1);
};
const arme2De = (e) => { const by = corpsDe(e.k), t = Number.isInteger(e.v) && e.v >= 0 ? corpsDe(e.v) : null; if (by && !by.dead && Number.isInteger(e.w) && fini(e.x, e.z) && ARME2[by.card.name]?.w === e.w) lance2(by, e.w, t, e.x, e.z, false); }; // eyes only: the harm comes from the caster's machine (H)
const quitteDe = (e) => { const c = SPECIES[e.k].card; if (HUMAINS.delete(c.name)) BOTS.add(c.name); }; // a guest gone: its body is the host's bot now (still a puppet here)
const finDe = (e) => { // the host's clock: the time left (s 0), the sudden death (1), the end (2) and its winner
  if (over) return;
  if (e.s === 0 && fini(e.r) && compte === 0 && Math.abs(DUREE - (clock - t0) - e.r) > 0.5) t0 = clock - (DUREE - e.r);
  else if (e.s === 1 && !prolong) subite();
  else if (e.s === 2 && SPECIES[e.k]) finir(SPECIES[e.k].card);
};
const introDe = () => { if (film.on() && !film.fin() && compte > 3) { compte = 3; t0 = clock + 3; } }; // the intro skipped by one: by all, straight to 3 2 1
const passer = () => { if (film.fin()) return film.passer(); if (film.on() && compte > 3) { introDe(); if (NET && body) envoie({ t: "I", k: idx(body.card) }); } }; // Espace or Entrée
const EVTS = { I: introDe, X: finDe, Q: quitteDe, R: arme2De, T: tirDe, M: mortDe, L: membreDe, G: pointsDe, C: priseDe, E: ramasseDe, H: coupDe, S: pousseDe, A: actionDe, F: sortRecu, W: troqueRecu, O: orbeDe, V: coeurDe, B: bonusDe, P: piegeDe, Z: risqueDe };
const MONDE = new Set(["C", "E", "O", "Z", "Q", "X"]); // the world's: the host's word only
const evenement = (e, de) => { // true: played, and the host passes it on to the other guests
  if (!NET || !e || typeof e !== "object" || !Object.hasOwn(EVTS, e.t) || !Number.isInteger(e.k) || !SPECIES[e.k]) return false;
  if (NET.hote && (MONDE.has(e.t) || SPECIES[e.k].card.name !== de)) return false; // a guest speaks only for its own body, and never for the world
  EVTS[e.t](e);
  NET.vu.ev[e.t] = (NET.vu.ev[e.t] ?? 0) + 1; // by kind, for P and the report
  return true;
};
// the cost of a frame on this machine, the GPU waited for: bench(60) → ms per frame; bench(60, 0.016) with the life moving
window.bench = (n = 60, dt = 0) => {
  const gl = renderer.getContext(), px = new Uint8Array(4), t0 = performance.now();
  for (let k = 0; k < n; k++) { frame(dt); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); }
  return (performance.now() - t0) / n;
};
window.drawn = () => ({ ...renderer.info.render, geometries: renderer.info.memory.geometries }); // the world's last render: draw calls, triangles
if (DEBUG) window.three = { renderer, scene, camera }; // for the perf measures
// the game's life from the room (accueil.js, user 02/12): one loading, then the room over the world; « Jouer » → lancer() and 3 2 1; the end → the recap → versAccueil()
// lancer: a fresh game with the room's roster, each in its body at home facing the centre, where the room's map showed it; the world stays as it is (monster, boons)
export { GOAL };
export const REGLES = { PTS0, BAREME, CAP, HOLD, ORB, FURY, HEAL, AGAIN, BOON, DEALT, TAKEN, RISQUE, MORT, GUARD, ACTS, ARME2 }; // the rules page (regles.js) reads the numbers here, so it never drifts from the game
export const lancer = ({ room, moi, bots = [], niveau, fin, humains = [], reseau = null, noms = {}, intro = null }) => {
  ROOM = room ?? "local"; ME = moi; NOMS = noms; BOTS = new Set(bots); HUMAINS = new Set(humains); CAST = new Set([moi, ...bots, ...humains].filter(Boolean));
  NET = reseau; recus.clear(); horloge.clear(); netT = 0; if (NET) NET.recu = { etat: recevoir, evt: evenement };
  if (asked.has("sonde")) globalThis.tohu = { corps: () => [...(body ? [{ n: body.card.name, x: me.x, z: me.z, yaw: me.yaw, life: body.life ?? body.build.life, dead: !!body.dead, moi: true }] : []), ...folk.map((b) => ({ n: b.card.name, x: b.x, z: b.z, net: !!b.net, dead: !!b.dead }))], vu: () => NET?.vu }; // ?sonde only (?debug has no room), read-only: the network tests compare a puppet with its body
  Object.assign(BOT, NIVEAUX[niveau] ?? NIVEAUX.normal);
  accueil = false; document.body.classList.remove("accueil");
  for (const b of everyone) b.g.removeFromParent();
  folk.splice(0, folk.length, ...everyone.filter((b) => BOTS.has(b.card.name) || HUMAINS.has(b.card.name)));
  for (const b of everyone) { b.net = HUMAINS.has(b.card.name) || (!!NET && !NET.hote && BOTS.has(b.card.name)); b.buf = []; } // the other humans' bodies, and a guest's bots (the host's), are puppets
  souls.length = 0;
  for (const k in owners) delete owners[k];
  terres();
  for (const m of RINGS) Object.assign(m, { owner: null, by: null, prog: 0, held: 0, contest: false, k: -1 });
  Object.assign(orb, { state: "wait", t: ORB.first, by: null }); orbM.visible = beam.visible = false;
  finRisques();
  const cards = SPECIES.map((f) => f.card), k = cards.findIndex((c) => c.name === moi), bed = k >= 0 && startOf(cards[k], cards);
  for (const b of folk) { b.dead = { t: 99, how: "" }; mourn(b, 0); const at = startOf(b.card, cards); Object.assign(b, { x: at.x, z: at.z, gy: floor(at.x, at.z), path: null }); b.g.position.set(at.x, b.gy, at.z); scene.add(b.g); } // mourn: built again whole
  points.clear(); for (const c of cards) if (CAST.has(c.name)) points.set(c, 0);
  stats.clear(); runs.clear(); tally.clear(); TITRES.clear(); over = blood = false; board();
  $("#morts").replaceChildren();
  embody(k + 1);
  if (bed) view(bed.x, bed.z, (Math.atan2(bed.x, bed.z) * 180) / Math.PI);
  bareme(CAST.size); prolong = false;
  MODE = fin?.mode === "temps" ? "temps" : "score"; DUREE = Math.max(5, Math.min(60, Math.round((MODE === "temps" ? fin?.min ?? 10 : fin?.lim ?? 20)))) * 60; // « score » too has its limit (user 02/12, 20 min by default)
  $("#score .but").innerHTML = MODE === "temps" ? "Au temps" : `Objectif <b>${GOAL}</b>`;
  compte = film.intro(intro); t0 = clock + compte; dit321 = false; COURBE.length = 0; // the clock starts at « Go », after the intro (cine.js) and 3 2 1
};
const subite = () => { prolong = true; grisFlash(1.5); carteMonde("!", "Mort subite !", "Égalité à la fin du temps : le prochain point gagne", "#FFD84A"); };
const chrono = () => { // the time left, top centre (both ends have a clock: « au temps », and the limit of a game « aux points »); at 0 the leading team wins, a tie goes to the next point
  const el = $("#temps");
  const left = ROOM && !accueil ? Math.max(0, DUREE - Math.max(0, clock - t0)) : null;
  const sec = Math.ceil(left ?? 0), txt = left === null ? "" : prolong ? "Mort subite" : `${Math.floor(sec / 60)}:${String(sec % 60).padStart(2, "0")}`;
  if (el.textContent !== txt) { el.textContent = txt; el.classList.toggle("fin", left !== null && left < 60 && !prolong); el.classList.toggle("subite", prolong); }
  if (NET?.hote && left && compte === 0 && clock - (chrono.sync ?? -9) > 5) { chrono.sync = clock; envoie({ t: "X", k: 0, s: 0, r: r2(left) }); } // the guests set their clock on it
  if (left !== 0 || over || prolong) return;
  if (NET && !NET.hote) return; // a network game ends on the host's clock: a slow or hidden machine's runs late (each frame counts 50 ms at most)
  const tops = [...new Set([...points.keys()].map((c) => c.home))].map((h) => [h, team({ home: h })]).sort((p, q) => q[1] - p[1]);
  if (tops.length > 1 && tops[0][1] === tops[1][1]) { subite(); envoie({ t: "X", k: 0, s: 1 }); return; }
  const best = [...points].filter(([c]) => c.home === tops[0][0]).sort((p, q) => q[1] - p[1])[0]?.[0];
  if (best) { envoie({ t: "X", k: idx(best), s: 2 }); finir(best); }
};
// back to the room: nobody in the world, the camera flying round the centre
// S (user 02/12): the walker dies at once, one of the 13 deaths at random; nobody's kill, its essence worth the stray's point
export const suicide = () => {
  if (!body || body.dead || over || compte > 0 || accueil) return;
  body.by = null; body.life = 0;
  die(body, "self", { vx: -Math.sin(me.yaw), vz: -Math.cos(me.yaw), mort: 1 + Math.floor(Math.random() * (MORTS.length - 1)) });
};
export const quitte = (name) => { // the host: a guest left during the game, its body plays on as a bot (it was frozen where it stood, a free target)
  if (!NET?.hote || !HUMAINS.delete(name)) return;
  BOTS.add(name);
  const b = folk.find((f) => f.card.name === name);
  if (b) { b.net = false; b.buf = []; b.path = null; recus.delete(idx(b.card)); envoie({ t: "Q", k: idx(b.card) }); }
};
export const versAccueil = () => {
  document.querySelector("#mode-debug.on")?.click(); // the live perf panel is a game thing (user 02/12): closed on the way back
  accueil = true; document.body.classList.add("accueil"); film.arret();
  if (document.pointerLockElement) document.exitPointerLock();
  for (const b of everyone) b.g.removeFromParent();
  folk.length = 0; souls.length = 0; ROOM = null;
  if (NET) NET.recu = null; NET = null; HUMAINS = new Set(); for (const b of everyone) { b.net = false; b.g.userData.cache = false; }
  embody(0);
};
let tour = 0.6;
const survol = (dt) => { tour += dt * 0.035; const x = Math.sin(tour) * 62, z = Math.cos(tour) * 62; view(x, z, (Math.atan2(x, z) * 180) / Math.PI, -16, 34); }; // the room's backdrop: round the god, high, looking in
for (const t of ["keydown", "mousedown"]) addEventListener(t, (e) => { if (e.target instanceof HTMLInputElement && e.target.type !== "range" && t === "keydown" && e.code !== "Escape") return void e.stopImmediatePropagation(); if (film.on() && !e.repeat && (e.code === "Space" || e.code === "Enter")) passer(); if ((accueil || compte > 0 || film.on()) && !["Escape", "KeyH", "KeyP", "KeyN"].includes(e.code)) e.stopImmediatePropagation(); }, true); // typing a first name: the letters stay in the field // no play in the room nor before « Go » (capture: before every game key); Échap, H (the help), P (the perf panel) and N (the volumes) still work
if (DEBUG) { // the debug menu (user 01/12), while the mouse is free: play any species, take any species' blow on the limb chosen (from straight ahead), heal, set the dummies up again
  const LIMBS = ["Tête", "Torse", "Bras droit", "Bras gauche", "Jambe droite", "Jambe gauche"]; // body.limbs' order
  let limb = 1;
  const WORLD = [["lava", "Lave"], ["fall", "Vide"], ["water", "Eau glacée"], ["icicle", "Glaçon"]], MONS = [...beasts.values()];
  const ACT_AT = { Morse: 3, Manchot: 6, Fennec: 6, Varan: 1.5, Bouquetin: 5, Chouette: 4, Grenouille: 7, Lapin: 8 }; // how far before the walker each dummy acts: inside each action's reach
  if (!asked.has("at")) view(STUDIO.x, STUDIO.z + 5.5); // in the empty studio (user 03/12), facing the dummies 5.5 m off; ?at= wins, to look at something far (the page's own data-at does not)
  const el = Object.assign(document.createElement("div"), { id: "debug" });
  el.innerHTML = `<style>
#debug { position: fixed; right: 16px; bottom: 16px; z-index: 50; width: 330px; max-height: calc(100vh - 32px); overflow: auto; padding: 12px 14px; border: 1px solid #ffffff2e; border-radius: 18px; background: #1c1626e0; backdrop-filter: blur(6px); color: #fff; font: 500 13px Fredoka, sans-serif; }
#debug > b { font: 22px/1 "Lilita One", sans-serif; color: #ffd84a; } #debug h4 { margin: 10px 0 5px; font: 600 12px Fredoka, sans-serif; color: #c9bfdc; text-transform: uppercase; letter-spacing: 0.05em; }
#debug .row { display: flex; flex-wrap: wrap; gap: 4px; } #debug button { display: flex; align-items: center; gap: 4px; padding: 3px 8px 3px 4px; border: 1px solid color-mix(in srgb, var(--hue, #fff) 50%, transparent); border-radius: 12px; background: #ffffff12; color: #fff; font: inherit; cursor: pointer; }
body.cine #debug, body.cine #bancs, body.cine .banc, body.cine .banc-grand, body.cine #perf { display: none !important; } /* a film watched from the debug: nothing over it */
#debug button:hover { background: #ffffff26; } #debug button.on { background: #ffd84a; color: #241a2c; } #debug button:not(:has(img)) { padding: 3px 9px; } #debug img { width: 22px; height: 22px; } #debug label { display: flex; gap: 6px; margin-top: 8px; cursor: pointer; }
</style><b>Jeu</b>
<h4>Jouer</h4><div class="row">${SPECIES.map((f, k) => `<button data-play="${k + 1}" style="--hue:${f.card.hue}"><img src="${faceUrl(f.card)}">${f.card.nick}</button>`).join("")}</div>
<h4>Partie touchée</h4><div class="row">${LIMBS.map((n, j) => `<button data-limb="${j}" class="${j === limb ? "on" : ""}">${n}</button>`).join("")}</div>
<h4>Subir l'arme de</h4><div class="row">${SPECIES.map((f, k) => `<button data-hit="${k}" style="--hue:${f.card.hue}" title="${f.card.weapon}"><img src="${faceUrl(f.card)}">${f.card.weapon.split(/[:(]/)[0].trim()}</button>`).join("")}</div>
<label><input type="checkbox" class="fin"> Coup fatal (la mort de cette arme)</label>
<h4>Subir le monde</h4><div class="row">${WORLD.map(([k, n]) => `<button data-world="${k}">${n}</button>`).join("")}</div>
<h4>Zones à risque</h4><div class="row">${ZR.map((z, i) => `<button data-risk="${i}">${z.name}</button>`).join("")}</div>
<h4>Subir un monstre</h4><div class="row">${MONS.map((m, j) => `<button data-mon="${j}">${m.name.replace(/^l[ea] /, "")}</button>`).join("")}</div>
<h4>Subir l'action (E) de</h4><div class="row">${SPECIES.map((f, k) => `<button data-act="${k}" style="--hue:${f.card.hue}"><img src="${faceUrl(f.card)}">${f.card.nick}</button>`).join("")}</div>
<h4>Subir l'arme secondaire (R) de</h4><div class="row">${SPECIES.map((f, k) => [f, k]).filter(([f]) => ARME2[f.card.name]).map(([f, k]) => `<button data-r="${k}" style="--hue:${f.card.hue}"><img src="${faceUrl(f.card)}">${ARME2[f.card.name].nom}</button>`).join("")}</div>
<h4>Cinématique</h4><div class="row"><button data-cine="court" title="Le titre et la plongée (Espace passe)">Intro</button>${Object.entries(TEAM).map(([h, [n, hue]]) => `<button data-fete="${h}" style="--hue:${hue}" title="La cérémonie de fin, l'équipe ${n} gagne (Espace passe)">Fin : ${n.replace(/^du /, "le ").replace(/^de la /, "la ").replace(/^de l'/, "l'").replace(/^des /, "les ")}</button>`).join("")}</div>
<h4>Remettre</h4><div class="row"><button data-heal>Me soigner</button><button data-reset>Relever les mannequins</button></div>`;
  document.body.append(el);
  document.head.append(Object.assign(document.createElement("style"), { textContent: NIVEAUX_CSS })); el.append(niveauBoutons(niveauLu(asked), (k) => { Object.assign(BOT, NIVEAUX[k]); niveauGarde(k); })); // the bots' level (in a room the host chose it for all)
  document.addEventListener("pointerlockchange", () => (el.style.display = document.pointerLockElement ? "none" : "")); // out of the way while playing
  el.addEventListener("click", (e) => {
    const t = e.target.closest("button"), q = t?.dataset;
    if (!t) return;
    if (q.play) embody(Number(q.play));
    if ((q.cine || q.fete) && !film.on()) { // the intro or the end, watched here (user 06/12: to judge its length); back to where I stood after
      vueDebug = { x: me.x, z: me.z, yaw: (me.yaw * 180) / Math.PI, pitch: me.pitch };
      if (document.pointerLockElement) document.exitPointerLock();
      if (q.cine) { compte = film.intro(q.cine); dit321 = false; } else film.fete(SPECIES.find((f) => f.card.home === q.fete).card, finDebug);
    }
    if (q.limb) { limb = Number(q.limb); el.querySelectorAll("[data-limb]").forEach((x) => x.classList.toggle("on", x === t)); }
    if (q.risk !== undefined) return void lanceRisque(Number(q.risk), Math.floor(Math.random() * 1e6));
    if (q.heal !== undefined && body) embody(SPECIES.findIndex((f) => f.card === body.card) + 1);
    if (q.reset !== undefined) for (const b of folk) if (!b.dead) b.dead = { t: 99, how: "" }; // mourn() builds it again, whole, at its post
    if ((q.world ?? q.mon ?? q.act ?? q.r) !== undefined && (!body || body.dead)) return announce(body ? "À terre" : "Pas de corps", body ? "attends de revenir, ou soigne-toi" : "choisis une espèce à jouer");
    if (q.world === "icicle") { shards(new THREE.Vector3(me.x, me.y + 2.5, me.z - 1), 5); hurt(me.x, me.z - 1, null); } // no zone: nobody immune here
    else if (q.world) { body.life = 0; body.byT = -99; die(body, q.world, { vx: 0, vz: 0 }); } // as walking in: nobody's point
    if (q.mon) { const m = MONS[Number(q.mon)]; strike({ x: me.x, z: me.z, y: me.y, b: body }, m.kind, null, m); }
    if (q.act || q.r) {
      const f = SPECIES[Number(q.act ?? q.r)], b = folk.find((o) => o.card === f.card && !o.dead), D = ACT_AT[f.card.name];
      if (!b) return announce("Mannequin à terre", "relève les mannequins");
      const x = me.x - Math.sin(me.yaw) * D, z = me.z - Math.cos(me.yaw) * D, to = Math.atan2(me.x - x, me.z - z);
      Object.assign(b, { x, z, gy: floor(x, z), h: to, sees: true }); b.g.rotation.y = to;
      if (q.r) tire2(b, body, me.x, me.z); else BOT_DO[f.card.name](b, { x: me.x, z: me.z, y: me.y, who: body }, D, to);
      clearTimeout(b.debugBack); b.debugBack = setTimeout(() => { if (b.dead || b.rush) return; Object.assign(b, { x: b.post.x, z: b.post.z, gy: floor(b.post.x, b.post.z) }); b.g.rotation.y = 0; }, 4000); // back at its post
    }
    if (q.hit === undefined) return;
    const f = SPECIES[Number(q.hit)], from = folk.find((b) => b.card === f.card), part = body?.limbs[limb];
    if (!body || body.dead) return announce(body ? "À terre" : "Pas de corps", body ? "attends de revenir, ou soigne-toi" : "choisis une espèce à jouer");
    if (!inBody(part)) return announce(`${LIMBS[limb]} déjà perdu${limb === 0 ? "e" : ""}`, "choisis une autre partie, ou soigne-toi");
    const s = (from ?? build(f)).shot, fx = -Math.sin(me.yaw), fz = -Math.cos(me.yaw), v = s.speed ?? 20; // as if thrown from straight ahead
    wound({ b: body, part, point: skin(part, new THREE.Vector3(-fx, 0, -fz)), normal: new THREE.Vector3(fx, 0, fz) }, { s: el.querySelector(".fin").checked ? { ...s, damage: 999 } : s, from, vx: -fx * v, vy: 0, vz: -fz * v });
  });
}
let vueDebug = null;
const finDebug = () => { if (!vueDebug) return; poste(true); view(vueDebug.x, vueDebug.z, vueDebug.yaw); me.pitch = vueDebug.pitch; vueDebug = null; }; // the dummies back in their row
if (DEBUG) kit.ticks.push(() => vueDebug && !film.on() && finDebug()); // the intro over (its compte at 0, or skipped)
// the perf panel (perf.js, debug only): its audit's scenes, standing where play happens, embodied (the paws in the eye); the fight last, its four dying held mid-death (the world frozen)
const makePerf = (lite) => perfPanel({ lite, renderer, scene, isBody: (o) => o === body?.g || folk.some((b) => b.g === o) || o.pc !== undefined, scenes: [
  ["Dieu (8 mannequins debout)", 0, 16.5, 0], ["Rue du centre", 10, 0, -90], ["Porte de la campagne", 0, 44, 180], ["Campagne", 6, 92, 160],
].map(([name, x, z, yaw]) => ({ name, stage: async () => { if (!body) embody(1); poste(false); view(x, z, yaw, -4); }, leave: async () => poste(true) })).concat({
  name: "Combat (8 héros dont 4 mourants)",
  stage: async () => { if (!body) embody(1); poste(false); view(0, 17.5, 0, -6); folk.forEach((b, k) => { if (k % 2 && !b.dead) { die(b, "shot", { mort: [2, 5, 9, 11][k >> 1] }); b.dead.t = [0.8, 1.4, 2.2, 3.2][k >> 1]; } }); },
  leave: async () => { for (const b of folk) if (b.dead) b.dead.t = 99; poste(true); }, // mourn() sets them up again, whole, at their post, once the world runs
}) });
let perf = DEBUG ? makePerf() : null;
if (DEBUG) Object.defineProperty(window, "moi", { get: () => body }); // the scripts' handle on the player's body
// a debug report (rapports.js, user 02/12): the machine, the readings, the console; sent to the room's host (accueil.js listens to « tohu-rapport »), kept there for ?debug
const rapport = () => ({ date: new Date().toISOString(), joueur: body?.card.name ?? null, room: ROOM, partie: ROOM ? { mode: MODE, minutes: +((clock - t0) / 60).toFixed(1), points: points.get(body?.card) ?? 0 } : null, page: location.href, machine: machine(renderer), mesures: perf?.mesures() ?? null, console: consoleLue() });
const envoyer = (b) => { const ev = new CustomEvent("tohu-rapport", { detail: rapport() }); dispatchEvent(ev); b.textContent = ev.reponse ?? "Pas d'hôte joignable"; b.disabled = true; setTimeout(() => { b.textContent = "Envoyer à l'hôte"; b.disabled = false; }, 2500); };
const heure = (d) => new Date(d).toLocaleString("fr-FR", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" });
const rapportsVus = (box) => { // ?debug: the table of the reports received, each to copy as JSON
  const l = lus(), errs = (r) => (Array.isArray(r.console) ? r.console.filter((c) => c?.k === "error" || c?.k === "erreur").length : 0);
  const e = (v) => String(v ?? "–").replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`); // a guest wrote these: no HTML of theirs in the host's page
  box.innerHTML = `<button class="x">Fermer</button><b>Rapports reçus (${l.length})</b> <button class="tous">Tout copier</button> <button class="vider">Vider</button>
<table style="white-space:nowrap"><tr><th>Reçu</th><th>De</th><th>Machine</th><th>img/s</th><th>ms</th><th>Erreurs</th><th></th></tr>${l.map((r, k) => `<tr><td>${heure(r.recu ?? r.date)}</td><td>${e(r.de)} · ${e(r.joueur ?? "sans corps")}</td><td title="${e(r.machine?.navigateur)}">${e(r.machine?.plateforme)} · ${e(String(r.machine?.gpu ?? "?").replace(/^ANGLE \(|ANGLE Metal Renderer: |, Unspecified Version|\)$/g, "").slice(0, 32))}</td><td>${e(r.mesures?.imgParS)}</td><td>${e(r.mesures?.ms)}</td><td>${errs(r)}</td><td><button data-k="${k}">Copier</button></td></tr>`).join("")}</table>
${l.length ? "" : `<div class="dim">Aucun rapport : en partie, un joueur ouvre P puis « Envoyer à l'hôte ».</div>`}`;
  box.onclick = async (e) => {
    const k = e.target.dataset?.k, done = (b, ok) => { b.textContent = ok ? "Copié ✓" : "Copie à la main ↓"; };
    if (k !== undefined) done(e.target, await copier(JSON.stringify(l[+k], null, 2), box));
    if (e.target.classList.contains("tous")) done(e.target, await copier(JSON.stringify(l, null, 2), box));
    if (e.target.classList.contains("vider")) { vider(); rapportsVus(box); }
  };
};
// « Diagnostic auto » (accueil.js, user 02/12): the games the host kept, each player's readings over time, to download as JSON for the analysis
const BARRES = "▁▂▃▄▅▆▇█", barres = (l, max) => l.map((v) => (Number.isFinite(v) && max > 0 ? BARRES[Math.max(0, Math.min(7, Math.floor((v / max) * 7.99)))] : "·")).join("");
const telecharger = (o, nom) => { const a = Object.assign(document.createElement("a"), { href: URL.createObjectURL(new Blob([JSON.stringify(o, null, 1)], { type: "application/json" })), download: nom }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000); };
const partiesVues = async (box) => {
  const l = await partiesLues().catch(() => []), e = (v) => String(v ?? "–").replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`), num = (v) => (Number.isFinite(+v) && v !== null ? +v : null);
  const moy = (a) => { const b = a.filter((v) => v != null); return b.length ? Math.round(b.reduce((x, y) => x + y, 0) / b.length) : null; };
  const ligne = (nom, j) => {
    const E = Array.isArray(j.echantillons) ? j.echantillons : [], img = E.map((x) => num(x.img)), ping = E.map((x) => num(x.ping?.[1] ?? null)), errs = E.reduce((n, x) => n + (Array.isArray(x.err) ? x.err.length : 0), 0);
    const pi = ping.filter((v) => v != null), im = img.filter((v) => v != null);
    return `<tr><td>${e(nom)} · ${e(j.espece)}</td><td>${E.length}</td><td>${e(E.at(-1)?.chemin ?? (E.at(-1)?.invites ? "hôte" : "–"))}</td><td>${pi.length ? `${moy(pi)} / ${Math.max(...pi)}` : "–"}</td><td>${im.length ? `${moy(im)} / ${Math.min(...im)}` : "–"}</td><td>${e(Math.max(0, ...E.map((x) => num(x.pireMs) ?? 0)))} ms</td><td>${errs}${j.fin ? " · fin ✓" : ""}</td>
<td style="font-family:monospace" title="images par seconde, une barre toutes les 10 s">${barres(img, 120)}</td><td style="font-family:monospace" title="ping moyen, une barre toutes les 10 s (haut = ${pi.length ? Math.max(...pi) : 0} ms)">${barres(ping, Math.max(0, ...pi))}</td></tr>`;
  };
  box.innerHTML = `<button class="x">Fermer</button><b>Parties en diagnostic auto (${l.length})</b> <button class="dl">Télécharger le JSON</button> <button class="vider">Vider</button>
${l.map((p, k) => `<div style="margin-top:8px">${heure(p.date)} · room ${e(p.room)} · ${p.dureeS ? `${Math.round(p.dureeS / 60)} min` : "pas finie"} · ${Object.keys(p.joueurs ?? {}).length} joueurs <button data-k="${k}">JSON</button></div>
<table style="white-space:nowrap"><tr><th>Joueur</th><th>Mesures</th><th>Chemin</th><th>Ping moy/max</th><th>img/s moy/min</th><th>Pire image</th><th>Erreurs</th><th>img/s</th><th>ping</th></tr>${Object.entries(p.joueurs ?? {}).map(([n, j]) => ligne(n, j)).join("")}</table>`).join("")}
${l.length ? "" : `<div class="dim">Aucune partie : coche « Diagnostic auto » dans la room (hôte) et joue avec au moins un autre joueur.</div>`}`;
  box.onclick = async (ev) => {
    const k = ev.target.dataset?.k, jour = (p) => (p?.date ?? "").slice(0, 16).replace(/[:T]/g, "-");
    if (k !== undefined) telecharger(l[+k], `tohu-diag-${jour(l[+k])}.json`);
    if (ev.target.classList.contains("dl")) telecharger(l, `tohu-diag-${l.length}-parties.json`);
    if (ev.target.classList.contains("vider")) { await partiesVider().catch(() => {}); partiesVues(box); }
  };
};
// the crashes kept on this machine (rapports.js plante, user 06/12): the newest first, each to copy as JSON
const plantagesVus = async (box) => {
  const l = await plantagesLus().catch(() => []), e = (v) => String(v ?? "–").replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
  box.innerHTML = `<button class="x">Fermer</button><b>Plantages (${l.length})</b> <button class="dl">Télécharger le JSON</button> <button class="vider">Vider</button>
<table><tr><th>Quand</th><th>Fois</th><th>Où</th><th>Perso</th><th>Erreur</th><th></th></tr>${l.map((p, k) => `<tr><td style="white-space:nowrap">${heure(p.date)}</td><td>${p.fois}</td><td>${e(p.ou)}</td><td title="${e(JSON.stringify(p.jeu))}">${e(p.jeu?.perso)}${p.jeu?.armesR?.length ? ` · R ${e(p.jeu.armesR.join(" "))}` : ""}</td><td title="${e(p.pile)}">${e(p.m)}<br><small class="dim">${e((p.pile.split("\n").find((x) => /\.js/.test(x)) ?? "").trim().replace(/^at /, "").replace(/https?:\/\/[^/]+\//, ""))}</small></td><td><button data-k="${k}">JSON</button></td></tr>`).join("")}</table>
${l.length ? "" : `<div class="dim">Aucun plantage gardé sur cette machine.</div>`}`;
  box.onclick = async (ev) => {
    const k = ev.target.dataset?.k, done = (b, ok) => { b.textContent = ok ? "Copié ✓" : "Copie à la main ↓"; };
    if (k !== undefined) done(ev.target, await copier(JSON.stringify(l[+k], null, 2), box));
    if (ev.target.classList.contains("dl")) telecharger(l, `tohu-plantages-${l.length}.json`);
    if (ev.target.classList.contains("vider")) { await plantagesVider().catch(() => {}); plantagesVus(box); }
  };
};
// the debug's benches (bancs.js, user 03/12): 1 Jeu = the menu above, 2 Visuel, 3 Perf = the perf panel, 4 Réseau = the tables above, 5 Textes, the charte
const plateau = { tourne: false, rejoue: true, t: 0 }; // the studio's turntable, its deaths played again
const studio = (sujet) => { // the lineup in the empty studio, side by side under one light: the 8 heroes standing, or the deaths 8 at a time (heros.js draws one hero per species); none: back to the dummies
  for (const s of staged) scene.remove(s.g);
  staged.length = 0;
  for (const b of folk) if (sujet) b.g.removeFromParent(); else if (b.card !== body?.card) scene.add(b.g); // the dummies stand in the studio too: out of the way of the lineup, and of its species' draw
  if (!sujet) return void view(STUDIO.x, STUDIO.z + 5.5);
  const from = sujet === "Morts2" ? 9 : 1, l = sujet.startsWith("Morts") ? MORTS.slice(from, from + 8).map((_, k) => [SPECIES[k], from + k]) : SPECIES.map((f) => [f, 0]);
  l.forEach(([f, mort], k) => {
    const b = build(f), x = STUDIO.x + (k - (l.length - 1) / 2) * 1.8;
    Object.assign(b, { x, z: STUDIO.z, gy: 0, u: k, hits: [], flown: [] });
    b.g.position.set(x, 0, STUDIO.z); stand(b, k, 0); scene.add(b.g);
    if (mort) b.dead = { t: 0, how: "shot", exile: false, mort };
    staged.push(b);
  });
  plateau.t = 0;
  if (sujet.startsWith("Morts")) view(STUDIO.x + 1.6, STUDIO.z + 9, 0, -32, 6.2); // the dead lie: seen from above
  else view(STUDIO.x + 1.6, STUDIO.z + 11.5, 0, -7, 1.7); // a little right of the middle: the bench's panel covers the screen's right
  return l.map(([, m]) => MORTS[m]).filter(Boolean);
};
const plateauTourne = (dt) => { if (!staged.length) return; plateau.t += dt; for (const b of staged) { if (plateau.tourne) b.g.rotation.y += dt * 0.6; if (b.dead) b.dead.t = b.dead.still === undefined ? 0 : plateau.rejoue ? plateau.t % (b.dead.still + 1.6) : b.dead.still; } }; // each its own loop, to the end of its burning; not played again: held as it lies, before it burns away
// ---- 6 Équilibre (user 03/12: « une petite arène où on peut faire du 1 contre 1 … on met des bots de même niveau combattre l'un contre l'autre pour s'assurer que statistiquement
// ils ont chacun autant de chance de gagner »): the 24 pairs of rivals (not teammates) fought by bots of one level, 4 duels at once in the 4 arenas (ARENES), each species in one duel a round
// (7 rounds of 4, the circle method), N times, the sides swapped. Neutral ground, no heart, boon nor essence there: each bot's whole kit, weapon and action E. A duel ends on a death,
// a draw after DUEL_MAX. Each species' win rate with its 95 % interval (Wilson): out of 50 % only when the interval says so. The last finished run, by level, kept in this browser (« avant »)
// Fast (user 03/12 « en accéléré »): the world's ticks run again and again between two images, 1/60 s each, as many as ~10 ms of the frame allow (DUEL_VITE at most); off: real time, ≈ 34 s a round
const DUEL_MAX = 60, DUEL_KEY = "tohu-duels";
const rivaux = (i, j) => SPECIES[i].card.home !== SPECIES[j].card.home; // teammates never fight (user 05/12: « pas besoin de faire jouer le morse contre glagla »): 24 pairs, not 28
const duels = { on: false, n: 10, file: [], k: 0, now: [], pause: 0, res: null, vite: true };
const DUEL_VITE = 12;
const duelVite = () => { const t0 = performance.now(); for (let k = 1; k < DUEL_VITE && duels.on && duels.vite && performance.now() - t0 < 10; k++) for (const tick of kit.ticks) tick(1 / 60); }; // the image after shows where they are; the bots' hits update their own matrices (touch)
const duelCorps = (i) => folk.find((f) => f.card === SPECIES[i].card);
const duelArene = ARENES.map((a) => { // its floor: a disc, its rim wavering, over a darker lip
  const disc = (r, hex, y) => { const pts = []; for (let k = 0; k < 96; k++) { const t = (k / 96) * Math.PI * 2, R = bord(a, t) + r; pts.push(new THREE.Vector2(Math.sin(t) * R, -Math.cos(t) * R)); } const m = new THREE.Mesh(new THREE.ShapeGeometry(new THREE.Shape(pts)), new THREE.MeshStandardMaterial({ color: hex, roughness: 0.95 })); m.rotation.x = -Math.PI / 2; m.position.set(a.x, y, a.z); m.receiveShadow = true; m.userData.cat = "decor"; return m; };
  const g = new THREE.Group(); g.add(disc(0.9, 0x8f8576, -0.02), disc(0, 0xc2b49a, 0)); g.name = "arene";
  return g;
});
if (DEBUG) { // a ground under the four: the world's edge cuts the view without it
  const pts = []; for (let k = 0; k < 80; k++) { const t = (k / 80) * Math.PI * 2, R = 48 + Math.sin(t * 2 + 1) * 3 + Math.sin(t * 5) * 1.5; pts.push(new THREE.Vector2(Math.sin(t) * R, -Math.cos(t) * R)); }
  const m = new THREE.Mesh(new THREE.ShapeGeometry(new THREE.Shape(pts)), new THREE.MeshStandardMaterial({ color: 0x9c9a8a, roughness: 1 })); m.rotation.x = -Math.PI / 2; m.position.set(STUDIO.x, -0.05, STUDIO.z + 60); m.receiveShadow = true; m.userData.cat = "decor";
  scene.add(m, ...duelArene);
}
const wilson = (w, n) => { if (!n) return [0, 1]; const z = 1.96, p = w / n, d = 1 + (z * z) / n, c = (p + (z * z) / (2 * n)) / d, h = (z * Math.sqrt((p * (1 - p)) / n + (z * z) / (4 * n * n))) / d; return [c - h, c + h]; };
const duelPose = (b, a, t, side) => { // whole again, 6.5 m from the arena's middle, facing it
  const x = a.x + Math.sin(t) * 6.5 * side, z = a.z + Math.cos(t) * 6.5 * side;
  Object.assign(b, { x, z, gy: floor(x, z) });
  renew(b);
  b.h = b.g.rotation.y = Math.atan2(a.x - x, a.z - z);
  b.g.position.set(x, b.gy, z);
  Object.assign(b, { sort: null, stun: 0, rush: null, push: null, hop: null, path: null, was: null, sees: false, look: 0, reload: 1, acted: 2 + Math.random() * 4, by: null, byT: -99, air: 0 });
};
const duelManche = () => {
  const { paires, rep } = duels.file[duels.k];
  for (const d of shots.filter((d) => folk.includes(d.from))) done(d); // the last round's throws still flying
  for (const l of leurres.filter((l) => folk.includes(l.by))) creve(l);
  for (const b of folk) if (b.g.parent && !paires.some((p) => p.some((i) => duelCorps(i) === b))) { b.duel = null; Object.assign(b, { x: b.post.x, z: b.post.z, gy: floor(b.post.x, b.post.z), rush: null, push: null }); b.g.rotation.y = 0; renew(b); } // out this round (its teammate's pair skipped): back to its post, out of the arenas
  duels.now = paires.map(([i, j], q) => {
    const A = duelCorps(i), B = duelCorps(j), a = ARENES[(q + rep) % 4], t = a.ph + rep * 0.9, s = rep % 2 ? 1 : -1;
    duelPose(A, a, t, s); duelPose(B, a, t, -s);
    A.duel = { foe: B }; B.duel = { foe: A };
    return { i, j, A, B, t: 0, fin: false };
  });
};
const duelLance = (n) => {
  embody(0); // the walker out of the way: every species' bot is in the world
  const tours = [...Array(7)].map((_, r) => [[7, r], ...[1, 2, 3].map((k) => [(r + k) % 7, (r - k + 7) % 7])]);
  Object.assign(duels, { on: true, n, k: 0, pause: 0, t0: performance.now(), avant: duelAvant(niveauActuel()), file: [...Array(n)].flatMap((_, rep) => tours.map((paires) => ({ paires: paires.filter(([i, j]) => rivaux(i, j)), rep }))), res: { niveau: niveauActuel(), n, w: SPECIES.map(() => SPECIES.map(() => 0)), nul: SPECIES.map(() => SPECIES.map(() => 0)), dur: 0, nb: 0 } });
  duelManche();
  duelVue();
  duelPanneau();
};
const duelStop = () => { // every bot back to its post, whole
  duels.on = false;
  for (const b of folk) { b.duel = null; if (!b.g.parent) continue; Object.assign(b, { x: b.post.x, z: b.post.z, gy: floor(b.post.x, b.post.z) }); b.g.rotation.y = 0; renew(b); }
  duelPanneau();
};
const niveauActuel = () => Object.keys(NIVEAUX).find((k) => NIVEAUX[k].off === BOT.off && NIVEAUX[k].slow === BOT.slow) ?? "normal";
const duelGarde = () => { try { const all = JSON.parse(localStorage.getItem(DUEL_KEY) ?? "{}"); all[duels.res.niveau] = { ...duels.res, date: new Date().toISOString() }; localStorage.setItem(DUEL_KEY, JSON.stringify(all)); } catch {} };
const duelAvant = (niveau) => { try { return JSON.parse(localStorage.getItem(DUEL_KEY) ?? "{}")[niveau] ?? null; } catch { return null; } };
kit.ticks.push((dt) => {
  if (!duels.on) return;
  if (duels.pause > 0) { if ((duels.pause -= dt) <= 0) duelManche(); return; }
  let encore = false;
  for (const d of duels.now) {
    if (d.fin) continue;
    d.t += dt;
    const ma = !!d.A.dead, mb = !!d.B.dead;
    if (!ma && !mb && d.t < DUEL_MAX) { encore = true; continue; }
    d.fin = true; d.A.duel = d.B.duel = null; // the winner stands, the loser plays its death
    const R = duels.res;
    if (ma === mb) { R.nul[d.i][d.j]++; R.nul[d.j][d.i]++; } else R.w[ma ? d.j : d.i][ma ? d.i : d.j]++;
    R.dur += d.t; R.nb++;
  }
  if (encore) return;
  duels.k++;
  if (duels.k >= duels.file.length) { duelGarde(); duelStop(); return; }
  duels.pause = 1.5;
  duelPanneau();
});
const equilibre = Object.assign(document.createElement("div"), { className: "banc" });
equilibre.innerHTML = `<b>Équilibre</b><div class="dim">les 8 espèces en duel, bots de même niveau, 4 arènes à la fois ; à forces égales chacune gagne ~50 %</div>
<h4>Duels par paire</h4><div class="row">${[4, 10, 20].map((n) => `<button data-n="${n}" class="${n === 10 ? "on" : ""}">${n} <span class="duree" style="opacity:0.7"></span></button>`).join("")}</div>
<div class="row" style="margin-top:8px"><button class="go">Lancer</button><button class="stop">Arrêter</button><button class="vite on" title="la partie tourne plusieurs fois par image, autant que la machine le permet">Accéléré</button></div>
<h4>Regarder</h4><div class="row"><button data-vue="-1">Les 4 arènes</button>${ARENES.map((_, k) => `<button data-vue="${k}">Arène ${k + 1}</button>`).join("")}</div>
<div class="dim etat" style="margin-top:8px"></div><div class="table"></div>`;
equilibre.insertBefore(niveauBoutons(niveauLu(asked), (k) => { Object.assign(BOT, NIVEAUX[k]); niveauGarde(k); duelPanneau(); }), equilibre.querySelector("h4"));
let duelN = 10;
const duelDurees = () => equilibre.querySelectorAll("[data-n]").forEach((x) => (x.querySelector(".duree").textContent = `≈ ${Math.max(1, Math.round((+x.dataset.n * 7 * (duels.vite ? 1.7 : 34)) / 60))} min`)); // a round: ≈ 34 s in real time, ≈ 1.7 s fast at 100 fps (03/12; a slower machine fits fewer steps a frame)
duelDurees();
const duelVue = (k = -1) => { const a = ARENES[k], c = { x: STUDIO.x, z: STUDIO.z + 60 }; if (a) view(a.x, a.z + 14, 0, -36, 11); else view(c.x, c.z + 40, 0, -44, 40); };
equilibre.addEventListener("click", (e) => {
  const t = e.target.closest("button"), q = t?.dataset;
  if (!t) return;
  if (q.n) { duelN = +q.n; equilibre.querySelectorAll("[data-n]").forEach((x) => x.classList.toggle("on", x === t)); }
  if (t.classList.contains("go")) duelLance(duelN);
  if (t.classList.contains("stop") && duels.on) duelStop();
  if (t.classList.contains("vite")) { t.classList.toggle("on", (duels.vite = !duels.vite)); duelDurees(); }
  if (q.vue !== undefined) duelVue(+q.vue);
});
const duelPanneau = () => {
  const R = duels.res, niveau = R?.niveau ?? niveauActuel(), avant = R ? duels.avant : duelAvant(niveau), pct = (r, i) => { const s = (row) => row.reduce((a, b, j) => a + (rivaux(i, j) ? b : 0), 0), w = s(r.w[i]), l = r.w.reduce((a, row, j) => a + (rivaux(i, j) ? row[i] : 0), 0); return { w, l, n: w + l, nul: s(r.nul[i]) }; };
  const sec = duels.on ? (duels.file.length - duels.k) * (duels.k ? (performance.now() - duels.t0) / 1000 / duels.k : duels.vite ? 1.7 : 34) : 0, reste = sec < 90 ? `${Math.round(sec)} s` : `${Math.round(sec / 60)} min`; // a round waits for its slowest duel: ≈ 34 s measured (03/12)
  equilibre.querySelector(".etat").textContent = !R ? `Aucun tour joué au niveau ${NIVEAUX[niveau].nom}.` : duels.on ? `Manche ${duels.k + 1} sur ${duels.file.length} · niveau ${NIVEAUX[R.niveau].nom} · encore ≈ ${reste}` : `${R.nb} duels joués sur ${R.n * 24} · niveau ${NIVEAUX[R.niveau].nom}${R.nb ? ` · ${Math.round(R.dur / R.nb)} s par duel` : ""}`;
  const show = R ?? avant;
  if (!show) return void (equilibre.querySelector(".table").innerHTML = "");
  const rows = SPECIES.map((f, i) => ({ f, i, ...pct(show, i) })).sort((p, q) => q.w / (q.n || 1) - p.w / (p.n || 1));
  const verdict = (w, n) => { const [lo, hi] = wilson(w, n); return lo > 0.5 ? `<span style="color:#ff9a8a">trop fort</span>` : hi < 0.5 ? `<span style="color:#8ac8ff">trop faible</span>` : n >= 20 ? "juste" : `<span class="dim">à confirmer</span>`; };
  const cell = (i, j) => { if (i === j) return `<td></td>`; if (!rivaux(i, j)) return `<td class="dim" title="même équipe : ils ne se battent pas">=</td>`; const w = show.w[i][j], l = show.w[j][i], n = w + l; if (!n) return `<td class="dim">·</td>`; const p = w / n; return `<td style="background:hsl(${p > 0.5 ? 8 : 210} 70% 50% / ${(Math.abs(p - 0.5) * 1.4).toFixed(2)})" title="${SPECIES[i].card.nick} contre ${SPECIES[j].card.nick} : ${w}–${l}">${w}–${l}</td>`; };
  equilibre.querySelector(".table").innerHTML = `<table style="width:100%;border-collapse:collapse;margin-top:6px;font-size:12px">
<tr class="dim"><th></th><th style="text-align:left">Espèce</th><th title="victoires, défaites, nuls">V–D–N</th><th>%</th><th>avant</th><th></th></tr>
${rows.map(({ f, i, w, l, n, nul }) => { const [lo, hi] = wilson(w, n), a = avant && avant !== show ? pct(avant, i) : null; return `<tr><td><img src="${faceUrl(f.card)}" style="width:20px;height:20px"></td><td>${f.card.nick}</td><td style="text-align:center">${w}–${l}–${nul}</td><td style="text-align:center" title="intervalle à 95 % : ${Math.round(lo * 100)}–${Math.round(hi * 100)} %">${n ? Math.round((w / n) * 100) : "–"}</td><td style="text-align:center" class="dim">${a?.n ? Math.round((a.w / a.n) * 100) : ""}</td><td>${n ? verdict(w, n) : ""}</td></tr>`; }).join("")}
</table>
<h4>Qui bat qui (ligne contre colonne)</h4><table style="border-collapse:collapse;font-size:11px;text-align:center"><tr><th></th>${SPECIES.map((f) => `<th><img src="${faceUrl(f.card)}" style="width:16px;height:16px" title="${f.card.nick}"></th>`).join("")}</tr>
${SPECIES.map((f, i) => `<tr><th><img src="${faceUrl(f.card)}" style="width:16px;height:16px" title="${f.card.nick}"></th>${SPECIES.map((_, j) => cell(i, j)).join("")}</tr>`).join("")}</table>
<div class="dim" style="margin-top:6px">« trop fort » ou « trop faible » : l'intervalle à 95 % ne contient pas 50 % (les nuls, 60 s sans mort, n'y comptent pas). ${show === avant && !R ? "Dernier tour fini à ce niveau, le " + new Date(avant.date).toLocaleString("fr-FR") + "." : ""}</div>`;
};
if (DEBUG) duelPanneau();
// the shot test (user 03/12: « un test qui permet de s'assurer que le tir fonctionne bien »): each species, in the eye then from behind, aims at the middle of every limb of the 7 others at 4, 8 and
// 14 m; a throw passes when one of its volley first strikes the limb the cross is on (the torso's middle is behind the walrus' tusks: then the head is the right answer). The shots are flown at once
// (their tick run frame after frame, the dummies standing still meanwhile) and the whole studio is invincible: a splash or a thunder stone no longer kills the neighbours, nor a harpoon breaks a limb
const visee = { on: false, res: null };
const tirsBloc = Object.assign(document.createElement("div"), { innerHTML: `<h4>Précision des tirs</h4><div class="dim">chaque espèce vise le milieu de chaque membre des 7 autres, à 4, 8 et 14 m, à la première personne puis de dos : le tir doit toucher le membre sous le réticule</div>
<div class="row" style="margin-top:6px"><button class="tirs-go">Tester les tirs</button><button class="tirs-stop">Arrêter</button></div><div class="dim tirs-etat" style="margin-top:6px"></div><div class="tirs-table"></div>` });
const membre = (b, p) => p === b.head ? "tête" : p === b.torso ? "torse" : p === b.tail ? "queue" : b.arms.includes(p) ? `bras ${b.arms.indexOf(p) + 1}` : b.legs.includes(p) ? `jambe ${b.legs.indexOf(p) + 1}` : "autre";
const auPoste = (b) => { Object.assign(b, { x: b.post.x, z: b.post.z, gy: floor(b.post.x, b.post.z), push: null, state: null }); b.g.rotation.y = 0; renew(b); };
const image = () => new Promise((r) => requestAnimationFrame(r));
const tirsLance = async () => {
  if (duels.on) duelStop();
  const avant = body ? SPECIES.findIndex((f) => f.card === body.card) + 1 : 0, vue0 = behind, dummies = folk.filter((b) => b.g.parent && b.post);
  for (const b of dummies) { b.invincible = true; auPoste(b); }
  const plan = [];
  for (const dos of [false, true]) for (let k = 1; k <= 8; k++) for (const t of dummies) if (t.card !== SPECIES[k - 1].card) for (const D of [4, 8, 14]) for (const p of limbsOf(t)) plan.push({ dos, k, t, D, p });
  Object.assign(visee, { on: true, res: [], t0: performance.now(), n: plan.length });
  const etat = tirsBloc.querySelector(".tirs-etat"), V = new THREE.Vector3(), P = new THREE.Vector3(), o = new THREE.Vector3(), d = new THREE.Vector3();
  let k0 = -1;
  for (const [i, x] of plan.entries()) {
    if (!visee.on) break;
    if (x.k !== k0) { embody((k0 = x.k)); await image(); }
    behind = x.dos;
    const { t, p, D } = x, m = flesh(p).map((m) => (m.geometry.boundingSphere ?? m.geometry.computeBoundingSphere(), m)).sort((a, b) => b.geometry.boundingSphere.radius - a.geometry.boundingSphere.radius)[0];
    if (!m) continue;
    Object.assign(me, { x: t.x, z: t.z + D, yaw: 0, pitch: 0 });
    for (let f = 0; f < 4; f++) { // the camera's centre ray onto the limb's middle: from behind the camera moves with the yaw, so a few frames
      await image();
      t.g.updateMatrixWorld(true); P.copy(m.geometry.boundingSphere.center).applyMatrix4(m.matrixWorld);
      camera.updateMatrixWorld(); camera.getWorldPosition(o); camera.getWorldDirection(d); V.copy(P).sub(o).normalize();
      me.yaw += Math.atan2(-V.x, -V.z) - Math.atan2(-d.x, -d.z); me.pitch += Math.asin(V.y) - Math.asin(d.y);
    }
    await image();
    ready = away = 0;
    const T = target(), on = T.on, aimed = T.point.clone(), vus = [];
    tirEspion = (b, part, point, s) => { if (!s.zone) vus.push({ s, b, part, point: point.clone() }); };
    const n0 = shots.length; fire(); const mine = shots.slice(n0);
    for (let f = 0; f < 240 && mine.some((s) => shots.includes(s) && !s.stuck && !s.home); f++) vol(1 / 60);
    tirEspion = null;
    const firsts = mine.map((s) => vus.find((v) => v.s === s)).filter(Boolean), good = on && firsts.find((v) => v.b === on.b && v.part === on.part);
    visee.res.push({ ...x, on: on && membre(on.b, on.part), ok: !on || !!good, sans: !on, err: good ? Math.round(good.point.distanceTo(aimed) * 100) : null, got: firsts[0] ? `${firsts[0].b === t ? "" : firsts[0].b.card.nick + " "}${membre(firsts[0].b, firsts[0].part)}` : "rien" });
    for (let f = 0; f < 300 && (ready > 0 || away > 0); f++) vol(1 / 60); // the reload, at once
    if (i % 8 === 0) etat.textContent = `${i + 1} tirs sur ${plan.length} · encore ≈ ${Math.round((((performance.now() - visee.t0) / (i + 1)) * (plan.length - i - 1)) / 1000)} s`;
  }
  visee.on = false; tirEspion = null; behind = vue0;
  for (const b of dummies) { b.invincible = false; auPoste(b); }
  embody(avant);
  tirsPanneau();
};
const tirsPanneau = () => {
  const R = visee.res, etat = tirsBloc.querySelector(".tirs-etat");
  if (!R) return;
  const vrais = R.filter((r) => !r.sans), rates = vrais.filter((r) => !r.ok), med = (a) => { const v = a.filter((e) => e != null).sort((p, q) => p - q); return v.length ? v[v.length >> 1] : "–"; };
  etat.textContent = `${R.length} tirs sur ${visee.n}${R.length < visee.n ? " (arrêté)" : ""} en ${Math.round((performance.now() - visee.t0) / 1000)} s · ${vrais.length - rates.length} sur ${vrais.length} au bon membre${R.length - vrais.length ? ` · ${R.length - vrais.length} sans membre sous le réticule` : ""}`;
  const ligne = (k) => { const r = vrais.filter((x) => x.k === k), pct = (a) => (a.length ? Math.round((a.filter((x) => x.ok).length / a.length) * 100) + " %" : "–"); return `<tr><td><img src="${faceUrl(SPECIES[k - 1].card)}" style="width:20px;height:20px"></td><td>${SPECIES[k - 1].card.nick}</td><td style="text-align:center">${pct(r.filter((x) => !x.dos))}</td><td style="text-align:center">${pct(r.filter((x) => x.dos))}</td><td style="text-align:center">${med(r.map((x) => x.err))}</td><td style="text-align:center">${Math.max(0, ...r.map((x) => x.err ?? 0))}</td></tr>`; };
  tirsBloc.querySelector(".tirs-table").innerHTML = `<table style="width:100%;border-collapse:collapse;margin-top:6px;font-size:12px"><tr class="dim"><th></th><th style="text-align:left">Tireur</th><th>1re pers.</th><th>de dos</th><th title="écart médian entre l'impact et le point du réticule">écart cm</th><th>pire</th></tr>${[1, 2, 3, 4, 5, 6, 7, 8].map(ligne).join("")}</table>
${rates.length ? `<h4>Ratés (${rates.length})</h4><div style="font-size:12px;line-height:1.5">${rates.slice(0, 40).map((r) => `${SPECIES[r.k - 1].card.nick} → ${r.t.card.nick}, ${r.on}, ${r.D} m${r.dos ? ", de dos" : ""} : ${r.got}`).join("<br>")}${rates.length > 40 ? "<br>…" : ""}</div>` : `<div style="margin-top:6px">Tous les tirs touchent le membre sous le réticule.</div>`}`;
};
if (DEBUG) {
  window.visee = visee; // the results, for a look in the console
  equilibre.append(tirsBloc);
  tirsBloc.addEventListener("click", (e) => { const t = e.target.closest("button"); if (t?.classList.contains("tirs-go") && !visee.on) tirsLance(); if (t?.classList.contains("tirs-stop")) visee.on = false; });
}
if (DEBUG) bancs({
  renderer, scene, camera, view, me, equilibre, quitteEquilibre: () => { if (duels.on) duelStop(); visee.on = false; }, rendre: () => frame(0), studio, tick: plateau, gris: { lu: () => gris.base, pose: (k) => grisPose(k) }, jeu: document.querySelector("#debug"),
  isBody: (o) => o === body?.g || folk.some((b) => b.g === o) || staged.some((b) => b.g === o) || leurres.some((d) => d.g === o),
  regions: [[REGIONS.centre[0], 10, 0, -90, -4], [REGIONS.desert[0], 64, 4, -90, -4], [REGIONS.froid[0], 4, -64, 0, -4], [REGIONS.montagne[0], -64, 4, 90, -4], [REGIONS.campagne[0], 6, 92, 160, -4]],
  reseau: { parties: partiesVues, rapports: rapportsVus, nRapports: () => lus().length, plantages: plantagesVus, nPlantages: () => plantagesLus().then((l) => l.length, () => 0) },
});
// the picture fitted to the machine (user 02/12: « lancer un benchmark avant de jouer et adapter la résolution … pour que ça lag pas dans le pire cas », 20 img/s with 8 heroes by
// the god): the worst case staged once, 8 heroes 5 m off, 4 of them dying, the walker's paws in the eye, the world frozen; measured at full and half resolution, a frame's cost
// taken as a + b × pixels, the resolution chosen for 60 img/s, down to ×0.6 (user 06/12: « il faut que ça marche dans le pire cas »). Since 06/12 the worst case
// also holds the costliest R in flight and its own corpse close up (the death cam); a CPU past 3/4 of a frame alone turns the light mode on (LEGER). Measured at every load (user 02/12): a measure
// kept in the browser outlives the game's changes (nothing tells it the code moved), and ≈ 1 s in the loading costs less than a stale picture
// shortcut: measured in the window as it is: one much smaller than the screen underrates the full-screen cost; measure again on a big resize if it shows
const BUDGET = 1000 / 60;
const setRes = (r) => { renderer.setPixelRatio(r); dispatchEvent(new Event("resize")); };
const calibrate = async () => {
  const full = Math.min(devicePixelRatio, 2), least = Math.min(full, 0.6), gl = renderer.getContext(), px = new Uint8Array(4), was = { ...me }, had = !!body;
  const cost = (r) => { setRes(r); const done = () => gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); let t0 = performance.now(), n = 0; frame(0); frame(0); done(); if (performance.now() - t0 < 400) { for (let k = 0; k < 4; k++) frame(0); done(); } t0 = performance.now(); while (n < 20 && (n < 4 || performance.now() - t0 < 800)) { for (let k = 0; k < 4; k++) frame(0); done(); n += 4; } return (performance.now() - t0) / n; }; // the GPU waited for every four frames: CPU and GPU overlapping, as in play; till 20 frames or 0.8 s (a weak GPU's 300 ms frames made 25 s of loading, 06/12)
  if (!had) embody(1);
  view(0, 17.5, 0, -6);
  [...SPECIES, SPECIES[0]].forEach((f, k) => { // a ring of eight before the eye, every other one dying, each a different death at a different moment; the ninth: its own corpse close up, the death cam
    const b = build(f), x = k < 8 ? (k - 3.5) * 1.25 : 0.4, z = k < 8 ? 12 + Math.abs(k - 3.5) * 0.35 : 15;
    Object.assign(b, { x, z, gy: floor(x, z), u: k, hits: [], flown: [] });
    b.g.position.set(x, b.gy, z); stand(b, k, 0); scene.add(b.g);
    if (k % 2 || k === 8) b.dead = { t: [0.8, 1.4, 2.2, 3.2, 1.4][k >> 1], how: "shot", exile: false, mort: [2, 5, 9, 11, 5][k >> 1] };
    staged.push(b);
  });
  const rs = [], pose = (o, x, z, sc, y = 0) => { const g = o.g ?? o; if (o.g) vif(g); g.scale.setScalar(sc); g.position.set(x, floor(x, z) + y, z); scene.add(g); rs.push(g); return o; }; // the costliest R in flight at once, a bot's and mine (user 06/12: « des ralentissements quand je lance mon pouvoir et que le bot le lance aussi »); their shaders built here, not at the first throw (52 ms then)
  for (let k = 0; k < 18; k++) pose(kit.pouvoir.meule(), -4.5 + k * 0.53 + Math.sin(k * 2.3) * 0.3, 14.2 + Math.cos(k * 1.7) * 0.9, 1.2).roue.rotation.z = k; // the cheese avalanche: 18 wheels and the horn
  pose(kit.pouvoir.cor(), 2.6, 15.2, 1, 1.3);
  pose(kit.pouvoir.broche(), staged[0].x, staged[0].z, 1); // the spit and its embers through a hero
  pose(kit.pouvoir.cactus(), staged[2].x, staged[2].z - 0.3, 0.7, 0.8);
  for (let k = 0; k < 6; k++) pose(kit.pouvoir.poussin(), staged[4].x - 0.8 + k * 0.32, staged[4].z - 0.6, 1.4);
  pose(kit.pouvoir.dentier(), staged[6].x, staged[6].z - 0.3, 1.6, 1.2);
  pose(POUPEE.clone(), -0.6, 16.2, 1.3, 1.1);
  const breathe = () => new Promise((go) => requestAnimationFrame(go)); // the loading screen's text and figures move between the measures
  const r1 = full, r2 = full / 2;
  let t1 = cost(r1); await breathe(); let t2 = cost(r2); await breathe();
  let b = (t1 - t2) / (r1 * r1 - r2 * r2), a = t1 - b * r1 * r1;
  const cpu0 = a, leger = asked.get("leger") === "1" || (asked.get("leger") !== "0" && a > BUDGET * 0.75); // the CPU alone past 3/4 of a frame: no room left for a fight's peaks (?leger=1 / 0 forces it)
  if (leger) { // the light mode (user 06/12: « transparent, l'user n'a rien à faire »), then measured again: what the pixels must still save
    Object.assign(LEGER, { ombre: 4, loin: 0.7, vie: 0.5, hud: 2 }); // measured 06/12 at CPU ×4 in town: each ≈ −1 ms, together 15.9 → 13.3 ms
    t1 = cost(r1); await breathe(); t2 = cost(r2); await breathe();
    b = (t1 - t2) / (r1 * r1 - r2 * r2); a = t1 - b * r1 * r1;
  }
  let r = b > 0 && t1 > BUDGET ? Math.sqrt(Math.max(0, (BUDGET - a) / b)) : full; // a ≥ the budget: the CPU alone is too slow, the pixels cannot save it
  r = Math.max(least, Math.min(full, Math.floor(r * 20) / 20));
  let t = r === r2 ? t2 : cost(r);
  if (t > BUDGET * 1.1 && r > least) t = cost((r = Math.max(least, Math.floor(r * 0.85 * 20) / 20)));
  for (const s of staged) scene.remove(s.g);
  for (const g of rs) g.removeFromParent();
  staged.length = 0;
  if (!had) embody(0);
  Object.assign(me, was); snap = true;
  setRes(r);
  const m = { ratio: r, ms: { full: +t1.toFixed(1), half: +t2.toFixed(1), chosen: +t.toFixed(1), cpu: +cpu0.toFixed(1) }, cpuBound: a >= BUDGET, leger };
  console.info(`[réglage] pire cas : ×${r1} ${m.ms.full} ms, ×${r2} ${m.ms.half} ms → ×${r} ${m.ms.chosen} ms ; part CPU ${m.ms.cpu} ms${leger ? " → mode léger" : ""}${m.cpuBound ? " (limité par le CPU)" : ""}`);
  return m;
};
// the end of the loading: the heroes' shaders built, the world's compiled in the background (the browser's parallel compile), then the picture fitted (its frames also build
// what only a draw builds: the shadow map's, the first target's)
{ // the grey patched in: what was built with the world (before the effects), its life, its sky; never the heroes, the effects, the monsters, the bonuses, the monuments, the lava
  // shortcut: what is added in play (danger zones' rocks, waves) stays in colour, being what plays; patch it as built if some décor comes late
  const done = new Set([D?.glow]), hero = (o) => o === body?.g || folk.some((b) => b.g === o);
  const grey = (m) => {
    if (!m || done.has(m)) return;
    done.add(m);
    const before = m.onBeforeCompile, key = m.customProgramCacheKey();
    m.onBeforeCompile = (sh, r) => {
      before.call(m, sh, r);
      Object.assign(sh.uniforms, grisU);
      const lieu = sh.vertexShader.includes("#include <project_vertex>"); // the built-in shaders: the fragment knows where it stands
      if (lieu) sh.vertexShader = "varying vec3 vGrisW;\n" + sh.vertexShader.replace("#include <project_vertex>", `#include <project_vertex>
  vec4 grisW = vec4(transformed, 1.0);
  #ifdef USE_INSTANCING
  grisW = instanceMatrix * grisW;
  #endif
  vGrisW = (modelMatrix * grisW).xyz;`);
      sh.fragmentShader = `uniform float grisK, grisEye; uniform sampler2D grisMap; uniform vec4 grisBox;${lieu ? " varying vec3 vGrisW;" : ""}\n` + sh.fragmentShader.replace(/}\s*$/, `float grisV = max(grisK, ${lieu ? "texture2D(grisMap, (vGrisW.xz - grisBox.xy) * grisBox.zw).r" : "grisEye"});
gl_FragColor.rgb = mix(gl_FragColor.rgb, vec3(dot(gl_FragColor.rgb, vec3(0.2126, 0.7152, 0.0722))), grisV);
}`);
    };
    m.customProgramCacheKey = () => key + "+gris";
    m.needsUpdate = true;
  };
  scene.children.forEach((o, i) => { if ((i < N_FX && !o.isCamera && !o.isLight && !hero(o)) || o.userData.cat === "vie") o.traverse((x) => [x.material].flat().forEach(grey)); });
}
await vers("shaders");
await heroes.load?.catch(() => {}); // no smooth heroes: the old bodies play
const R2 = new THREE.Group(); // the R powers baked and compiled here, not at the game's first R (user 05/12: the page froze 1.2 s on the first baby penguins)
for (const f of [() => kit.runner("enrage"), ...Object.values(kit.pouvoir)]) { const o = f(), g = o.g ?? o; vif(g); R2.add(g); }
scene.add(R2);
await renderer.compileAsync?.(scene, camera);
R2.removeFromParent();
await vers("reglage");
// the world that never moves, frozen (user 05/12, B-011: updateMatrixWorld was 13 % of the CPU at ×4): three no longer recomposes its matrices each frame;
// what moves in it says so where built (userData.moves, as for kit.batch); the recette's perf.fige checks nothing frozen moved. ?fige=0 to compare
window.figes = [];
if (asked.get("fige") !== "0") {
  const hero = (o) => o === body?.g || folk.some((b) => b.g === o);
  scene.matrixAutoUpdate = false; // the scene stays at the origin: its every-frame recompose forced every matrix of the world
  scene.updateMatrixWorld(true);
  const moves = (o) => { let m = false; o.traverse((x) => (m ||= !!x.userData.moves)); return m; };
  window.figes = scene.children.slice(0, N_FX).filter((o) => !o.isCamera && !o.isLight && !hero(o) && o.userData.cat !== "ciel" && !moves(o));
  for (const o of window.figes) { o.traverse((x) => (x.matrixAutoUpdate = false)); o.matrixWorldAutoUpdate = false; }
}
window.calibration = await calibrate();
if (!DEBUG) versAccueil(); // the room first (user 02/12)
window.chargement?.fin();
let last = performance.now();
const pas = (dt) => { if (accueil) survol(dt); const c0 = Math.ceil(compte); compte = Math.max(0, compte - dt); if (Math.ceil(compte) !== c0 && c0 <= 3) sons.joue(compte > 0 ? "tic" : "go"); if (!dit321 && compte > 0 && compte <= 3) { dit321 = true; dispatchEvent(new Event("tohu-compte")); } if (DEBUG) { plateauTourne(dt); duelVite(); } frame(dt * film.vitesse()); chrono(); musique.update(asked.get("musique") ?? cellAt(me.x, me.z)?.zone, red > 0 || foes(30).length > 0); sons.update(camera, cellAt(camera.position.x, camera.position.z)?.zone); chante(dt); }; // ?musique=froid : le thème de la Grelotte partout
const step = (dt) => { try { pas(dt); } catch (e) { plante(e, "image"); } }; // an exception here stopped three's loop for good (it asks the next frame after the call): the game frozen
contexte(() => ({ perso: body?.card.name ?? null, room: ROOM, mort: !!body?.dead, sort: body?.sort?.k ?? null, armesR: armes2.map((a) => `${a.w}:${a.by?.card.name}→${a.t === body ? "moi" : a.t?.card.name ?? "sol"}`), minute: +((clock - t0) / 60).toFixed(1), x: Math.round(me.x), z: Math.round(me.z) }));
const main = (now) => { step(Math.max(0, Math.min(0.05, (now - last) / 1000))); last = now; }; // rAF's first time can come before `last` (a long load): a negative step stunned the walker ~2 s
if (perf) perf.loop(step);
else renderer.setAnimationLoop(main);
// « Debug » in the room or a game (user 02/12: « pas moyen de ne pas quitter la partie en cours ? »): the perf panel over it, its loop in place of the game's; again: closed
let live = false;
addEventListener("tohu-debug", () => {
  if (DEBUG) return;
  live = !live;
  if (!live) { perf.stop(); perf = null; last = performance.now(); return void renderer.setAnimationLoop(main); }
  renderer.setAnimationLoop(null);
  perf = makePerf(true); // readings only: the full panel stays in ?debug, alone
  perf.loop(step);
  document.querySelector("#perf").append(Object.assign(document.createElement("div"), { className: "envoi" }));
  document.querySelector("#perf .envoi").append(Object.assign(document.createElement("button"), { textContent: "Envoyer à l'hôte", title: "Envoie à l'hôte de la room ta machine, ces mesures et la console du jeu, pour l'aider à corriger un bug", onclick: (e) => envoyer(e.currentTarget) }));
});
