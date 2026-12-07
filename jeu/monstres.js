// the four sleeping monsters, one a territory: chunky low-poly bodies, smooth-shaded like the characters (kit.soften). Woken by the orb (vignette.js), each strikes a region once:
// the ice giant (froid) and the earth turtle (campagne) sleep on the ground and stand up; the dragon (désert) and the great eagle (montagne) circle high and dive over their target.
// Each is built from many small parts, then baked: the meshes of a joint sharing a paint merge into one draw call; only the joints (groups) move.
import * as THREE from "three";
import { paint, merge, chamfer, soften } from "./kit.js";
import * as lisse from "./lisse.js";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";

const UP = new THREE.Vector3(0, 1, 0), V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z);
const put = (geo, mat, x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0) => { const m = new THREE.Mesh(geo, mat); m.position.set(x, y, z); m.rotation.set(rx, ry, rz); m.castShadow = true; return m; };
const BEVEL = chamfer(0.22), box = (w, h, d, mat, x, y, z, rx, ry, rz) => Object.assign(put(BEVEL.clone().scale(w, h, d), mat, x, y, z, rx, ry, rz), { userData: { box: [w, h, d] } }); // corners cut: chunky, not Lego; its size kept for lissify
const ball = (r, mat, x, y, z, sx = 1, sy = 1, sz = 1, det = 1) => { const m = put(new THREE.IcosahedronGeometry(r, det), mat, x, y, z); m.scale.set(sx, sy, sz); return m; };
const cone = (r, h, mat, x, y, z, n = 6) => put(new THREE.ConeGeometry(r, h, n), mat, x, y, z);
const cyl = (r0, r1, h, mat, x, y, z, rx, ry, rz, n = 8) => put(new THREE.CylinderGeometry(r1, r0, h, n), mat, x, y, z, rx, ry, rz); // r0 at the bottom
const aim = (m, a, d, len) => { const D = V(...d).normalize(); m.quaternion.setFromUnitVectors(UP, D); m.position.set(...a).addScaledVector(D, len / 2); return m; };
const spike = (r, h, mat, a, d, n = 5) => aim(put(new THREE.ConeGeometry(r, h, n), mat), a, d, h); // base at a, tip along d
const stick = (r0, r1, mat, a, b, n = 6) => { const D = V(...b).sub(V(...a)), l = D.length(); return aim(put(new THREE.CylinderGeometry(r1, r0, l, n), mat), a, D.toArray(), l); };
// a fan of triangles from the first point, each cut fine and sagging between its two outer corners, zero along the spokes (user 02/12: « trop en mode polygone … plus lisse / léché »):
// a soft skin billowed down, not flat plates; soften() then welds the shared points into smooth normals
const sheet = (mat, ...pts) => {
  const P = pts.map((p) => V(...p)), dn = V().crossVectors(P[1].clone().sub(P[0]), P.at(-1).clone().sub(P[0])).normalize(), n = 8, pos = [];
  if (dn.y > 0) dn.negate();
  for (let k = 1; k < P.length - 1; k++) {
    const A = P[0], AB = P[k].clone().sub(A), AC = P[k + 1].clone().sub(A), sag = 0.2 * P[k].distanceTo(P[k + 1]);
    const at = (a, b) => { const u = a / n, v = b / n; return A.clone().addScaledVector(AB, u).addScaledVector(AC, v).addScaledVector(dn, sag * 4 * u * v).toArray(); };
    for (let a = 0; a < n; a++) for (let b = 0; b < n - a; b++) { pos.push(...at(a, b), ...at(a + 1, b), ...at(a, b + 1)); if (b < n - a - 1) pos.push(...at(a + 1, b), ...at(a + 1, b + 1), ...at(a, b + 1)); }
  }
  const g = new THREE.BufferGeometry(); g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)); g.computeVertexNormals(); return put(g, mat);
};
const oval = (w, h, d, mat, x, y, z, rx = 0, ry = 0, rz = 0) => { const m = ball(0.5, mat, x, y, z, w, h, d, 3); m.rotation.set(rx, ry, rz); return m; }; // a feather, a plate: a flat smooth ellipsoid, not a cut box
const pivot = (x, y, z, ...kids) => { const g = new THREE.Group(); g.position.set(x, y, z); if (kids.length) g.add(...kids); return g; };
const glow = (hex) => new THREE.MeshBasicMaterial({ color: hex });
const keep = (m) => ((m.userData.keep = true), m); // a mesh that moves on its own: not baked
const mix = (a, b, k) => a + (b - a) * k;
const bake = (g) => {
  const by = new Map();
  for (const c of [...g.children]) {
    if (c.isMesh && !c.userData.keep) { c.updateMatrix(); by.set(c.material, [...(by.get(c.material) ?? []), c.geometry.clone().applyMatrix4(c.matrix)]); g.remove(c); }
    else if (c.isGroup) bake(c);
  }
  for (const [mat, gs] of by) { const m = new THREE.Mesh(gs.length > 1 ? merge(gs) : gs[0], mat); m.castShadow = true; g.add(m); }
  return g;
};
// the smooth monsters (user 02/12: « les monstres ne sont pas lissés »): in each joint, its balls, cones, cylinders and boxes become signed distances melted together and baked by lisse.js,
// as the beasts; small bits (teeth, claws, little horns) baked apart on a finer grid; the glowing eyes, the see-through ice and the wings' sheets stay as they were
const LISSE = new URLSearchParams(location.search).get("lisse") !== "0";
const shape = (m) => {
  const p = m.geometry.parameters ?? {}, t = m.geometry.type;
  if (m.userData.box) { const [w, h, d] = m.userData.box, r = 0.42 * Math.min(w, h, d), q = [w / 2 - r, h / 2 - r, d / 2 - r];
    return [lisse.rbox(q, r), Math.min(w, h, d)]; }
  if (t === "IcosahedronGeometry") return [lisse.sphere(p.radius), 2 * p.radius];
  if (t === "ConeGeometry" || t === "CylinderGeometry") { const rb = p.radiusBottom ?? p.radius, rt = p.radiusTop ?? 0, h = p.height, rr = 0.2 * Math.min(rb, h / 2); return [lisse.cup([0, -h / 2, 0], h, Math.max(rb, rr * 1.01), Math.max(rt, rr * 1.01), rr), Math.min(2 * Math.max(rb, rt), h)]; }
  return null;
};
// async: the bakes run on the other cores (lisse.bakeAsync, 05/12), every shape is data (lisse.rbox, sphere, cup, xf)
const lissify = async (g) => {
  const parts = [], kids = [];
  for (const m of [...g.children]) {
    if (m.isGroup) { kids.push(lissify(m)); continue; }
    const mat = m.material;
    if (!m.isMesh || m.userData.keep || !mat?.isMeshStandardMaterial || mat.transparent || mat.emissive?.getHex()) continue;
    const sh = shape(m); if (!sh) continue;
    m.updateMatrix(); m.geometry.computeBoundingBox();
    const e = m.matrix.clone().invert().elements, s = Math.min(m.scale.x, m.scale.y, m.scale.z), [f, size] = sh, bb = m.geometry.boundingBox.clone().applyMatrix4(m.matrix);
    const d = Object.assign(lisse.xf(e, s, f), { box: [bb.min.toArray(), bb.max.toArray()] });
    parts.push({ m, d, c: mat.color, size: size * s, vol: bb.getSize(new THREE.Vector3()).toArray().reduce((a, b) => a * b, 1) });
  }
  if (!parts.length) return Promise.all(kids);
  const big = Math.max(...parts.map((q) => Math.max(...q.d.box[1].map((v, i) => v - q.d.box[0][i])))), h = Math.min(0.14, Math.max(0.03, big / 36));
  parts.sort((a, b) => b.vol - a.vol);
  const ext = (q) => Math.max(...q.d.box[1].map((v, i) => v - q.d.box[0][i]));
  // a thin plate (a feather, a fin) stays the chamfered box it was: on a grid fine enough for its thickness it costs seconds, and flat it reads flat anyway
  const used = parts.filter((q) => q.size >= 3 * h || ext(q) < 4 * q.size), main = used.filter((q) => q.size >= 3 * h);
  // the small bits (nails, teeth, eyes) each on its own tight grid: one shared fine grid spanned the whole joint, seconds of bake
  const geos = await Promise.all([...(main.length ? [lisse.bakeAsync(main.map((q) => ({ d: q.d, c: q.c, k: Math.min(0.35, 0.3 * q.size) })), h, 5000)] : []), ...used.filter((q) => q.size < 3 * h).map((q) => lisse.bakeAsync([{ d: q.d, c: q.c }], Math.max(0.008, q.size / 6), 400))]);
  await Promise.all(kids);
  if (!geos.length) return g;
  for (const q of used) g.remove(q.m);
  const m = new THREE.Mesh(geos.length > 1 ? mergeGeometries(geos) : geos[0], lisse.SMOOTH); m.castShadow = true; g.add(m);
  return g;
};
// the joints are there at once (vignette.js places them); their meshes once the bakes are back: vignette.js awaits monstresPrets() before the first frame
const attente = [];
export const monstresPrets = () => Promise.all(attente);
const grow = (body, s) => {
  const g = pivot(0, 0, 0, body), fin = () => { bake(body); body.traverse((m) => m.isMesh && !Array.isArray(m.material) && soften(m)); };
  body.scale.setScalar(s);
  attente.push(LISSE ? lissify(body).then(fin) : fin());
  return g;
};

const giant = () => { // a stocky blue giant crusted with ice: sits hunched over its knees asleep, stands and roars arms up when woken
  const skin = paint("#8EC6E6"), shade = paint("#6A9EC4"), ice = paint("#E2F6FF", { transparent: true, opacity: 0.85 }), frost = paint("#BEE8FF", { emissive: 0x2a6a90 }), fur = paint("#EDE7DA"), furDark = paint("#C2B6A2"), leather = paint("#5A4636"), nail = paint("#2F4A62"), teeth = paint("#F6F3E8"), mouth = paint("#1E3448"), eye = glow(0x7ff4ff);
  const leg = (s) => {
    const knee = pivot(0, -2, 0, box(1.7, 1.3, 1.8, skin, 0, -0.65, 0), box(2.15, 0.9, 2.25, fur, 0, -1.1, 0.05), box(2, 0.55, 2.8, shade, 0, -1.62, 0.45), ...[-0.62, 0, 0.62].flatMap((x) => [box(0.5, 0.45, 0.55, skin, x, -1.68, 1.95), box(0.38, 0.18, 0.2, nail, x, -1.55, 2.25)]));
    return { hip: pivot(s * 1.25, -0.5, 0, box(1.9, 2.1, 2, skin, 0, -1, 0), box(2.1, 0.5, 2.2, furDark, 0, -0.1, 0), knee), knee };
  };
  const arm = (s) => {
    const hand = pivot(0, -2.2, 0, box(1.5, 1.1, 2, shade, 0, -0.55, 0), ...[-0.66, -0.22, 0.22, 0.66].flatMap((z) => [box(0.45, 1, 0.42, skin, 0, -1.5, z), box(0.3, 0.18, 0.34, nail, 0, -2.05, z)]), box(0.5, 0.9, 0.45, skin, -s * 0.5, -0.9, 1.05), ...[-0.5, 0, 0.5].map((z) => spike(0.18, 0.55, frost, [s * 0.75, -0.5, z], [s, 0.3, 0])));
    const elbow = pivot(0, -2.5, 0, box(1.9, 2.2, 1.9, skin, 0, -1, 0), box(2.2, 1, 2.2, frost, 0, -1.4, 0), spike(0.3, 1.1, frost, [s * 1.05, -1.3, 0], [s, 0.25, 0]), hand);
    const shoulder = pivot(s * 3, 4, 0, ball(1.2, skin, 0, 0, 0), ball(1.4, fur, 0, 0.35, 0, 1.05, 0.6, 1.15), spike(0.5, 1.9, frost, [s * 0.4, 0.7, 0], [s * 0.5, 1, 0]), spike(0.4, 1.3, ice, [s * 0.7, 0.5, -0.5], [s * 0.6, 0.8, -0.4]), spike(0.35, 1.1, frost, [s * 0.2, 0.7, 0.6], [s * 0.3, 1, 0.5]), box(1.7, 2.4, 1.7, skin, 0, -1.3, 0), elbow);
    return { shoulder, elbow };
  };
  const jaw = pivot(0, 0.9, -0.3, box(2.4, 0.7, 2.4, skin, 0, -0.35, 0.75), ...[-0.4, 0, 0.4].map((x) => box(0.24, 0.24, 0.15, teeth, x, 0.05, 1.85)), ...[-1, 1].map((t) => spike(0.2, 0.95, teeth, [t * 0.85, -0.1, 1.8], [t * 0.15, 1, 0.1])), ...[[-0.7, 1.1, 1], [-0.25, 1.4, 1.3], [0.25, 1.3, 1.2], [0.7, 1, 0.9], [0, 1.2, 0.8]].map(([x, z, h]) => spike(0.24, h, ice, [x, -0.65, z], [0, -1, 0.15]))); // underbite tusks, a beard of icicles
  const head = pivot(0, 4.9, 0.3, box(1.6, 0.8, 1.6, skin, 0, 0.3, 0), box(2.6, 2.2, 2.4, skin, 0, 2, 0.2), box(2.8, 0.55, 0.8, shade, 0, 2.6, 1.2, -0.15), box(0.6, 0.9, 0.6, shade, 0, 1.75, 1.5, -0.2), box(2, 0.4, 1.8, mouth, 0, 1, 0.5), ...[-0.55, -0.2, 0.2, 0.55].map((x) => box(0.22, 0.3, 0.15, teeth, x, 0.85, 1.35)),
    ...[-1, 1].flatMap((t) => [box(0.5, 0.3, 0.15, eye, t * 0.6, 2.25, 1.42), box(0.6, 0.5, 0.4, skin, t * 1.05, 1.75, 1.3), box(0.3, 0.8, 0.6, skin, t * 1.4, 2.1, 0)]),
    ...[[-0.8, -0.1, -0.3, -0.2, 0.45, 1.6], [0, -0.2, 0, -0.35, 0.55, 2.2], [0.8, -0.1, 0.3, -0.2, 0.45, 1.6], [-0.4, 0.6, -0.1, 0.2, 0.35, 1.2], [0.4, 0.6, 0.1, 0.2, 0.35, 1.2]].map(([x, z, dx, dz, r, h]) => spike(r, h, frost, [x, 3.05, z], [dx, 1, dz])), jaw); // an ice crown
  const arms = [-1, 1].map(arm), legs = [-1, 1].map(leg);
  const torso = pivot(0, 0.75, 0, box(4, 1.8, 3, skin, 0, 0.9, 0.1), box(5, 3, 3.4, skin, 0, 3, 0), box(5.6, 0.9, 3.8, fur, 0, 4.5, -0.1), box(1.6, 1, 0.3, ice, -1.3, 2.3, 1.75, 0, 0, 0.2),
    ...[-1, 1].flatMap((t) => [box(2.1, 1.2, 0.4, shade, t * 1.15, 3.4, 1.72), box(0.9, 0.6, 0.3, shade, t * 0.55, 1.4, 1.6), box(0.9, 0.6, 0.3, shade, t * 0.55, 0.6, 1.6)]),
    ...[[-1.2, 4.2, -1.6, -0.3, 0.8, -0.6, 0.9, 3], [0.5, 4.4, -1.7, 0.1, 1, -0.5, 1.1, 3.6], [1.8, 3.8, -1.5, 0.5, 0.7, -0.6, 0.8, 2.6], [-0.4, 2.6, -1.8, -0.2, 0.3, -1, 0.6, 2], [1, 2.2, -1.8, 0.3, 0.2, -1, 0.7, 2.2], [-1.9, 2.9, -1.6, -0.6, 0.4, -0.8, 0.6, 1.8]].map(([x, y, z, dx, dy, dz, r, h]) => spike(r, h, frost, [x, y, z], [dx, dy, dz])), // crystals grown on its back
    head, ...arms.map((a) => a.shoulder));
  const hips = pivot(0, 4.4, 0, box(4.2, 1.5, 2.9, skin), box(4.6, 0.6, 3.2, leather, 0, 0.55, 0), ball(0.45, frost, 0, 0.55, 1.65, 1, 1, 0.5, 0), box(2.4, 2.2, 0.3, fur, 0, -1, 1.5, -0.1), box(3.4, 2.4, 0.3, fur, 0, -1, -1.5, 0.1), torso, ...legs.map((l) => l.hip));
  const pose = (u, k) => {
    const breath = Math.sin(u * 0.8) * 0.03 * (1 - k);
    hips.position.y = mix(1.4, 4.4, k);
    legs.forEach((l) => { l.hip.rotation.x = mix(-2, 0, k); l.knee.rotation.x = mix(2, 0, k); });
    torso.rotation.x = mix(0.55, -0.15, k) + breath;
    head.rotation.x = mix(0.5, -0.35, k);
    jaw.rotation.x = mix(0, 0.5 + 0.1 * Math.sin(u * 6), k);
    arms.forEach((a, i) => { const s = i ? 1 : -1; a.shoulder.rotation.x = mix(-0.5, -2.6 + 0.25 * Math.sin(u * 6 + i * Math.PI), k) + breath; a.shoulder.rotation.z = s * mix(-0.35, 0.5, k); a.elbow.rotation.x = mix(-1.3, -0.5, k); });
  };
  return { g: grow(hips, 1.35), name: "le Géant de glace", kind: "freeze", foot: 6, sleep: (u) => pose(u, 0), wake: pose };
};

const turtle = () => { // a mossy shell big as a hill with a grove on its back, the head drawn in while it sleeps; it rises on its legs and stamps when woken
  const shellMat = paint("#4E5E2C"), scute = paint("#7E9046"), rim = paint("#8A6A40"), skin = paint("#9AA868"), skinDark = paint("#76864C"), beak = paint("#D8C890"), claw = paint("#E8DCB8"), moss = paint("#8DB048"), grass = paint("#A6CC58"), bark = paint("#6A4A2E"), leaves = paint("#4F8E36"), leaves2 = paint("#78AE48"), rock = paint("#9A9488"), flower = paint("#F2D04A"), nose = paint("#3A2A1A"), eye = glow(0xffe46a);
  const A = 6.25, B = 4, C = 7.25; // the shell's half-axes
  const on = (th, ph, lift = 0) => { const p = V(A * Math.sin(ph) * Math.sin(th), B * Math.cos(ph), C * Math.sin(ph) * Math.cos(th)), n = V(p.x / A / A, p.y / B / B, p.z / C / C).normalize(); return { p: p.addScaledVector(n, lift), n }; };
  const lay = (m, th, ph, lift) => { const { p, n } = on(th, ph, lift); m.position.copy(p); m.quaternion.setFromUnitVectors(UP, n); return m; };
  const shell = put(new THREE.SphereGeometry(1, 14, 7, 0, Math.PI * 2, 0, Math.PI / 2), shellMat); shell.scale.set(A, B, C);
  const skirt = put(new THREE.CylinderGeometry(1.03, 1.08, 0.9, 18), rim); skirt.scale.set(A, 1, C);
  const scutes = [[0, 0, 1.9], ...[0, 1, 2, 3, 4, 5].map((k) => [(k * Math.PI) / 3 + Math.PI / 6, 0.62, 1.75]), ...[...Array(10)].map((_, k) => [(k * Math.PI) / 5, 1.12, 1.5])].map(([th, ph, r]) => lay(put(new THREE.CylinderGeometry(r, r * 1.1, 0.4, 6), scute), th, ph, 0.05));
  const margins = [...Array(18)].map((_, k) => { const th = (k / 18) * Math.PI * 2, { p } = on(th, 1.45); return box(1.9, 1, 0.45, scute, p.x, p.y - 0.2, p.z, 0, th); });
  const tree = (th, ph, h, round) => { const { p } = on(th, ph, -0.2); return pivot(p.x, p.y, p.z, cyl(0.35, 0.22, h, bark, 0, h / 2, 0), ...(round ? [ball(1.5, leaves, 0, h + 0.6, 0, 1, 0.85, 1), ball(1, leaves2, 0.7, h + 1.2, 0.3), ball(0.9, leaves2, -0.6, h + 0.3, -0.5)] : [0, 1, 2].map((i) => cone(1.5 - i * 0.4, 1.6, i % 2 ? leaves2 : leaves, 0, h + 0.3 + i * 0.9, 0)))); };
  const trees = [tree(0.5, 0.3, 2.2, true), tree(3.5, 0.55, 1.8, false), tree(2, 0.78, 1.4, true)];
  const spots = [...Array(22)].map((_, k) => [k * 2.4, 0.25 + ((k * 0.37) % 1) * 1]); // grass and flowers spread over the dome
  const green = [...[[1, 0.9], [5.2, 0.4], [2.6, 1.15], [4, 1.2]].map(([th, ph]) => lay(ball(1.3, moss, 0, 0, 0, 1, 0.22, 1), th, ph, 0.2)), ...[[4.6, 0.7, 0.8], [4.9, 0.85, 0.55], [1.2, 0.95, 1]].map(([th, ph, r]) => lay(ball(r, rock, 0, 0, 0, 1, 0.6, 1, 0), th, ph, 0.2)),
    ...spots.map(([th, ph]) => lay(cone(0.18, 0.7, grass, 0, 0, 0, 4), th, ph, 0.4)), ...spots.filter((_, k) => k % 3 === 0).map(([th, ph]) => lay(ball(0.18, flower, 0, 0, 0, 1, 1, 1, 0), th + 0.2, ph, 0.45))];
  const jaw = pivot(0, -0.25, 1, box(1.2, 0.45, 1.3, beak, 0, -0.2, 0.9));
  const lids = [-1, 1].map((t) => keep(box(0.5, 0.5, 0.3, skinDark, t * 1.25, 0.6, 1.4, 0, t * 0.5)));
  const head = pivot(0, 0.3, 2, ball(1.5, skin, 0, 0.2, 0.6, 1, 0.85, 1.25), box(1.2, 0.25, 0.9, skinDark, 0, 1.35, 0.4), box(1.3, 0.6, 0.9, beak, 0, 0.25, 2.15), spike(0.32, 0.7, beak, [0, 0.1, 2.5], [0, -1, 0.6], 4),
    ...[-1, 1].flatMap((t) => [box(0.8, 0.25, 0.7, skinDark, t * 0.75, 1.1, 0.9, 0, 0, -t * 0.4), box(0.4, 0.4, 0.2, eye, t * 1.25, 0.6, 1.4, 0, t * 0.5), box(0.15, 0.12, 0.1, nose, t * 0.25, 0.5, 2.62)]), ...lids, jaw);
  const neck = pivot(0, 0.6, 6, cyl(1.2, 1.35, 2.2, skinDark, 0, 0, 1, Math.PI / 2), cyl(1.45, 1.45, 0.3, skin, 0, 0, 0.4, Math.PI / 2), cyl(1.4, 1.4, 0.3, skin, 0, 0, 1.4, Math.PI / 2), head);
  const legs = [[-1, 1], [1, 1], [-1, -1], [1, -1]].map(([sx, sz]) => pivot(sx * 5, 0.2, sz * 4.6, cyl(1.5, 1.3, 2.6, skin, 0, -1.1, 0), ...[0.3, -0.5, -1.3].map((y, i) => box(0.9 - i * 0.1, 0.55, 0.3, skinDark, 0, y, 1.35)), ...[0, -0.8].map((y) => box(0.3, 0.55, 0.8, skinDark, sx * 1.4, y, 0)), cyl(1.75, 1.6, 0.6, skinDark, 0, -2.3, 0.15), ...[-0.6, 0, 0.6].map((x) => spike(0.24, 0.7, claw, [x, -2.45, 1.55], [0, -0.15, 1]))));
  const tail = pivot(0, 0.2, -6.9, spike(0.9, 3.2, skin, [0, 0, 0], [0, -0.25, -1]), ...[0.6, 1.4, 2.2].map((d) => spike(0.22, 0.5, skinDark, [0, 0.8 * (1 - d / 3.2) - 0.25 * d, -d], [0, 1, -0.3], 4)));
  const body = pivot(0, 0, 0, shell, skirt, ...scutes, ...margins, ...trees, ...green, neck, ...legs, tail);
  const pose = (u, k) => {
    body.position.y = mix(0.7 + Math.sin(u * 0.6) * 0.06, 2.4 + Math.abs(Math.sin(u * 4.5)) * 0.25, k);
    body.rotation.x = mix(0, -0.12 + Math.sin(u * 9) * 0.03, k);
    legs.forEach((l, i) => { l.scale.y = mix(0.35, 1, k); l.rotation.x = i < 2 ? Math.sin(u * 4.5 + i * Math.PI) * 0.3 * k : 0; });
    neck.position.z = mix(3.8, 6, k); neck.rotation.x = mix(0.1, -0.45, k); head.rotation.x = mix(0.2, 0.15, k); jaw.rotation.x = mix(0, 0.45 + Math.sin(u * 6) * 0.1, k);
    lids.forEach((l) => (l.visible = k < 0.4));
    trees.forEach((t, i) => (t.rotation.z = Math.sin(u * 1.3 + i) * 0.03 + Math.sin(u * 9) * 0.06 * k));
  };
  return { g: grow(body, 1.4), name: "la Tortue de terre", kind: "blunt", foot: 12, sleep: (u) => pose(u, 0), wake: pose };
};

const flap = (wings, u, k, rest, amp0, amp1, f0, f1) => wings.forEach(({ inner, outer }, i) => { const s = i ? 1 : -1, ph = u * mix(f0, f1, k), a = mix(amp0, amp1, k); inner.rotation.z = s * (rest + a * Math.sin(ph)); outer.rotation.z = s * a * 0.7 * Math.sin(ph - 0.8); }); // the tip lags the arm: a whip

const dragon = () => { // a red dragon: horned head on a snaking neck, spined back, bat wings with finger bones, a spade at the tail's end; fire in its open jaws when woken
  const skin = paint("#C8402A"), dark = paint("#7E2420"), belly = paint("#F2C46A"), horn = paint("#F2E6C8"), membrane = paint("#A8382A", { side: THREE.DoubleSide }), spade = paint("#7E2420", { side: THREE.DoubleSide }), teeth = paint("#FFF8E8"), mouth = paint("#3A0E0A"), eye = glow(0xffd040);
  const fire = keep(ball(0.55, glow(0xffa020), 0, -0.3, 2.7, 1, 1, 1, 0));
  const ell = (z) => Math.sqrt(Math.max(0, 1 - (z / 3.4) ** 2));
  const jaw = pivot(0, -0.35, 0, box(1.1, 0.4, 2.6, skin, 0, -0.15, 1.25), box(0.9, 0.2, 2.2, belly, 0, -0.38, 1.1), ...[0, 1, 2].flatMap((i) => [-1, 1].map((t) => spike(0.09, 0.3, teeth, [t * 0.42, 0.05, 1.6 + 0.4 * i], [0, 1, 0], 4))), spike(0.15, 0.6, dark, [0, -0.4, 0.3], [0, -0.6, -1], 4));
  const head = pivot(0, 0, 1, box(1.6, 1.2, 1.8, skin, 0, 0.2, 0.4), box(1.2, 0.75, 1.6, skin, 0, 0.05, 1.9), box(1, 0.3, 2.2, mouth, 0, -0.3, 1.3), spike(0.2, 0.7, dark, [0, 0.8, 0.1], [0, 1, -0.8], 4),
    ...[-1, 1].flatMap((t) => [oval(0.6, 0.4, 1.15, dark, t * 0.6, 0.85, 0.5), box(0.18, 0.15, 0.1, mouth, t * 0.3, 0.35, 2.72), box(0.32, 0.22, 0.12, eye, t * 0.81, 0.55, 0.9, 0, t * 0.3), spike(0.3, 1.8, horn, [t * 0.55, 0.75, -0.2], [t * 0.3, 0.55, -1]), spike(0.18, 0.9, horn, [t * 0.8, 0.3, -0.2], [t * 0.6, 0, -1]), spike(0.2, 0.9, dark, [t * 0.8, -0.05, 0.3], [t, 0.2, -0.6], 4), ...[0, 1, 2].map((i) => spike(0.1, 0.35, teeth, [t * 0.5, -0.3, 1.4 + 0.4 * i], [0, -1, 0], 4))]), jaw, fire);
  const neck = [0, 1, 2, 3].map((i) => pivot(0, i ? 0 : 0.7, i ? 1 : 3, ball(0.85 - i * 0.07, skin, 0, 0, 0.5, 1, 1, 1.7), box(0.8 - i * 0.05, 0.2, 0.8, belly, 0, -0.68 + i * 0.04, 0.5), spike(0.22, 0.7, dark, [0, 0.7 - i * 0.05, 0.3], [0, 1, -0.5], 4)));
  neck.reduce((a, b) => (a.add(b), b)).add(head);
  const tail = [0, 1, 2, 3, 4, 5].map((i) => pivot(0, i ? 0 : 0.1, i ? -1.15 : -3, ball(0.85 - i * 0.11, skin, 0, 0, -0.6, 1, 0.9, 2), spike(0.2, 0.65 - i * 0.05, dark, [0, 0.72 - i * 0.1, -0.4], [0, 1, -0.6], 4)));
  tail.reduce((a, b) => (a.add(b), b)).add(sheet(spade, [0, 0, -0.6], [0.9, 0, -1.3], [0, 0, -2.8], [-0.9, 0, -1.3]));
  const leg = (x, z, big) => pivot(x, -0.8, z, ball(big ? 0.85 : 0.55, skin, 0, -0.2, 0, 1, 1.3, 1), stick(big ? 0.4 : 0.28, big ? 0.3 : 0.2, skin, [0, -0.6, 0], [0, -1.4, -0.9]), box(big ? 0.7 : 0.5, 0.3, 0.9, dark, 0, -1.5, -1.3), ...[-1, 0, 1].map((t) => spike(0.1, 0.5, horn, [t * 0.22, -1.55, -1.75], [0, -0.2, -1], 4))); // tucked back in flight
  const wing = (s, L1, L2) => {
    const W = [s * L1, 0.5, 0.2], Bk = [s * L1 * 0.55, 0.1, -2.6], back = Bk.map((v, i) => v - W[i]);
    const tips = [0.12, 0.5, 0.9, 1.3].map((a, i) => [s * L2 * (1 - i * 0.12) * Math.cos(a), 0.1 - i * 0.1, -L2 * (1 - i * 0.12) * Math.sin(a)]);
    const fan = [[0, 0, 0]]; tips.forEach((t, i) => { const n = tips[i + 1] ?? back; fan.push(t, t.map((v, j) => ((v + n[j]) / 2) * (j === 1 ? 1 : 0.72))); }); fan.push(back); // scalloped between the fingers
    const outer = pivot(...W, ...tips.map((t) => stick(0.18, 0.05, skin, [0, 0, 0], t)), sheet(membrane, ...fan), spike(0.16, 0.8, horn, [0, 0.1, 0.1], [0, 0.6, 1], 4));
    const inner = pivot(s * 1.3, 0.9, 0.8, stick(0.35, 0.22, skin, [0, 0, 0], W), sheet(membrane, [0, 0, 0.4], W, W.map((v, i) => ((v + Bk[i]) / 2) * (i === 1 ? 1 : 0.85)), Bk, [0, 0, -3]), outer);
    return { inner, outer };
  };
  const wings = [-1, 1].map((s) => wing(s, 4, 5.4));
  const torso = pivot(0, 0, 0, ball(2, skin, 0, 0, 0, 1, 0.85, 1.7), ...[2.2, 1.2, 0.2, -0.8, -1.8].map((z, i) => box(1.7 - i * 0.12, 0.25, 0.85, belly, 0, -1.7 * ell(z) - 0.02, z)), ...[2.4, 1.4, 0.4, -0.6, -1.6, -2.6].map((z, i) => spike(0.32, 1.1 - i * 0.08, dark, [0, 1.7 * ell(z) - 0.15, z], [0, 1, -0.5], 4)),
    neck[0], tail[0], leg(-1.3, -1.6, true), leg(1.3, -1.6, true), leg(-1, 2, false), leg(1, 2, false), ...wings.map((w) => w.inner));
  const g = grow(torso, 1.4);
  const pose = (u, k) => {
    flap(wings, u, k, 0.1, 0.3, 0.55, 1.6, 6.5);
    neck.forEach((n, i) => { n.rotation.x = mix(-0.12, -0.05, k) + Math.sin(u * 1.2 - i * 0.5) * 0.06; n.rotation.y = Math.sin(u * 0.9 - i * 0.4) * 0.08; });
    head.rotation.x = mix(0.25, 0.35, k); jaw.rotation.x = mix(0.05, 0.5 + Math.sin(u * 8) * 0.1, k);
    fire.visible = k > 0.5; fire.scale.setScalar(0.8 + Math.random() * 0.4);
    tail.forEach((t, i) => (t.rotation.y = Math.sin(u * 2 - i * 0.6) * 0.12));
    g.rotation.z = 0.35 * (1 - k); // banking round its circle while asleep
  };
  return { g, name: "le Dragon", kind: "melt", fly: true, mouth: fire, sleep: (u) => pose(u, 0), wake: pose };
};

const eagle = () => { // a great eagle: white head with a hooked beak and a fierce brow, layered chest feathers, splayed primaries at the wing tips, a white fanned tail; talons out when woken
  const brown = paint("#6A4A2A"), dark = paint("#3E2A18"), light = paint("#8A6438"), white = paint("#F4F0E6"), cream = paint("#D8D0BE"), beak = paint("#F2C030"), foot = paint("#E8B830"), talon = paint("#2A2420"), eye = glow(0xfff2a0);
  const under = (x, z) => -1.44 * Math.sqrt(Math.max(0, 1 - (x / 1.71) ** 2 - (z / 2.7) ** 2)), over = (x, z) => -under(x, z);
  const jaw = pivot(0, -0.32, 0.9, box(0.45, 0.2, 0.7, beak, 0, -0.05, 0.3));
  const head = pivot(0, 0.8, 2.6, ball(1.1, white, 0, 0, 0, 1, 0.95, 1.15), box(0.6, 0.25, 0.35, beak, 0, 0.2, 0.95), box(0.55, 0.5, 0.9, beak, 0, -0.05, 1.3), spike(0.24, 0.8, beak, [0, -0.05, 1.7], [0, -1, 0.55], 4),
    ...[-1, 1].flatMap((t) => [box(0.55, 0.22, 0.6, cream, t * 0.55, 0.55, 0.75, 0.15, 0, t * 0.35), box(0.3, 0.24, 0.12, eye, t * 0.78, 0.26, 0.85, 0, t * 0.6), box(0.12, 0.12, 0.06, talon, t * 0.85, 0.26, 0.9, 0, t * 0.6), spike(0.22, 0.8, white, [t * 0.25, 0.6, -0.4], [t * 0.2, 0.4, -1], 4)]), jaw);
  const wing = (s, L1, L2) => {
    const prim = [0, 1, 2, 3, 4, 5].map((i) => { const a = -0.12 + 0.16 * i, len = L2 * (0.95 - Math.abs(i - 1.5) * 0.07), r = L2 * 0.3 + len / 2; return oval(len * 1.08, 0.14, 0.75, dark, s * r * Math.cos(a), -0.02 * i, -r * Math.sin(a) - 0.3, 0, s * a, 0); }); // the long fingers at the tip
    const outer = pivot(s * L1, 0, 0, oval(L2 * 0.55, 0.36, 3.3, brown, s * L2 * 0.22, 0, -0.6), oval(L2 * 0.48, 0.16, 2, light, s * L2 * 0.2, 0.16, 0), ...prim);
    const inner = pivot(s * 1.2, 0.5, 0.4, oval(L1 * 1.15, 0.46, 3.7, brown, (s * L1) / 2, 0, -0.4), oval(L1 * 1.0, 0.18, 2.2, light, s * L1 * 0.45, 0.2, 0), ...[0, 1, 2, 3, 4, 5].map((i) => oval(L1 / 4.6, 0.14, 3.1, dark, s * (0.3 + (i * L1) / 6.2), -0.05, -2.8, 0, s * 0.05 * i, 0)), outer);
    return { inner, outer };
  };
  const wings = [-1, 1].map((s) => wing(s, 5, 6.6));
  const tail = pivot(0, 0.1, -2.3, oval(1.6, 0.4, 1, brown, 0, 0.1, 0.2), ...[0, 1, 2, 3, 4, 5, 6].map((i) => { const b = (i - 3) * 0.14; return oval(0.62, 0.14, 3.3, white, Math.sin(b) * 1.5, -0.01 * Math.abs(i - 3), -1.5 * Math.cos(b), 0, -b, 0); }));
  const legs = [-1, 1].map((t) => pivot(t * 0.7, -1.1, -0.7, ball(0.6, brown, 0, 0, 0, 1, 1.3, 1), stick(0.18, 0.15, foot, [0, -0.5, 0], [0, -0.8, -0.8]), box(0.45, 0.2, 0.4, foot, 0, -0.82, -0.85), ...[-1, 0, 1].map((x) => spike(0.1, 0.55, talon, [x * 0.18, -0.85, -0.95], [x * 0.3, -0.4, -1], 4))));
  const torso = pivot(0, 0, 0, ball(1.8, brown, 0, 0, 0, 0.95, 0.8, 1.5),
    ...[0, 1, 2].flatMap((r) => [-1, 0, 1].map((c) => { const x = c * 0.6, z = 1.9 - r * 0.8; return oval(0.9, 0.16, 0.7, light, x, under(x, z) - 0.02, z, -0.3); })), // the chest's feather chevrons
    ...[1, 0.1, -0.8, -1.7].flatMap((z) => [-0.55, 0.55].map((x) => oval(1, 0.16, 1, dark, x, over(x, z) + 0.02, z, 0.2))),
    ...[...Array(8)].map((_, a) => { const c = Math.cos((a * Math.PI) / 4), s = Math.sin((a * Math.PI) / 4); return spike(0.35, 1.1, white, [c * 0.9, 0.5 + s * 0.8, 2], [c * 0.6, s * 0.6, -1]); }), // a white ruff round the neck
    head, tail, ...legs, ...wings.map((w) => w.inner));
  const g = grow(torso, 1.3);
  const pose = (u, k) => {
    const beat = Math.max(0, Math.sin(u * 0.5)) ** 6; // asleep it soars, a few flaps now and then
    flap(wings, u, k, 0.12, 0.05 + 0.35 * beat, 0.6, 3, 6);
    head.rotation.y = Math.sin(u * 0.7) * 0.3 * (1 - k); head.rotation.x = mix(0.1, 0.25, k); jaw.rotation.x = mix(0, 0.2 + 0.2 * Math.sin(u * 5), k);
    tail.rotation.x = Math.sin(u * 0.8) * 0.05;
    legs.forEach((l) => (l.rotation.x = mix(0, -1.2, k))); // talons forward for the strike
    g.rotation.z = 0.35 * (1 - k);
  };
  return { g, name: "le Grand Aigle", kind: "cut", fly: true, mouth: head, sleep: (u) => pose(u, 0), wake: pose };
};

export const MONSTERS = { froid: giant, campagne: turtle, desert: dragon, montagne: eagle };
