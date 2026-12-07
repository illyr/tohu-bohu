// The tokens floating over the map (user 2026-11-30: « fais de jolies choses … améliore le cœur aussi »): the heart and the eight boons, each a little sculpted
// object, smooth and glossy like candy, over a soft halo of its colour. Parts of one material are merged: one draw call a material.
import * as THREE from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";

export const BOONS = {
  crocs: { nick: "Crocs", say: "dégâts ×1,35", css: "#ff5a4a" },
  carapace: { nick: "Carapace", say: "dégâts reçus ×0,65", css: "#4ab0ff" },
  plume: { nick: "Plume", say: "plus vite, sauts plus hauts", css: "#7ee07a" },
  rafale: { nick: "Rafale", say: "tirs ×1,8", css: "#ffd84a" },
  greffe: { nick: "Greffe", say: "membres repoussés, +20 de vie", css: "#ff8fc8", now: true },
  camo: { nick: "Camouflage", say: "les autres ne te voient qu'à 8 m", css: "#b07cff" },
  double: { nick: "Points ×2", say: "chaque point compte double", css: "#ff9a2a" },
  piege: { nick: "Piège", say: "tu sèmes des pièges à mâchoires", css: "#a8b4c4" },
};

const gloss = (color, extra) => new THREE.MeshStandardMaterial({ color, roughness: 0.3, metalness: 0.05, emissive: color, emissiveIntensity: 0.16, ...extra });
const at = (geo, x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0, s = [1, 1, 1]) => geo.applyMatrix4(new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), new THREE.Quaternion().setFromEuler(new THREE.Euler(rx, ry, rz)), new THREE.Vector3(...s)));
const clean = (g) => { const n = g.index ? g.toNonIndexed() : g; for (const k of Object.keys(n.attributes)) if (!["position", "normal", "uv"].includes(k)) n.deleteAttribute(k); if (!n.attributes.uv) n.setAttribute("uv", new THREE.Float32BufferAttribute(new Float32Array((n.attributes.position.count) * 2), 2)); return n; };
const bake = (parts) => { // [[geometry, material]…] → a group, one mesh a material
  const by = new Map();
  for (const [g, m] of parts) by.set(m, [...(by.get(m) ?? []), clean(g)]);
  const group = new THREE.Group();
  for (const [m, gs] of by) { const mesh = new THREE.Mesh(mergeGeometries(gs), m); mesh.castShadow = true; group.add(mesh); }
  return group;
};
const bend = (g, f) => { const p = g.attributes.position; for (let i = 0; i < p.count; i++) p.setZ(i, p.getZ(i) + f(p.getX(i), p.getY(i))); return g; }; // the normals kept: a gentle bend, still smooth
const puffy = (shape, depth, bevel, segs = 6) => new THREE.ExtrudeGeometry(shape, { depth, bevelEnabled: true, bevelThickness: bevel, bevelSize: bevel * 0.8, bevelSegments: segs, curveSegments: 32 }).translate(0, 0, -depth / 2);
const shine = (x, y, z, r = 0.05) => [at(new THREE.SphereGeometry(r, 12, 8), x, y, z, 0, 0, 0.6, [1.5, 0.8, 0.35]), WHITE];
const WHITE = gloss("#ffffff", { emissiveIntensity: 0.6, roughness: 0.2 }), IVORY = gloss("#fff4dc", { roughness: 0.4 });

const MAKE = {
  heart: () => { // a puffy glossy heart, a gloss on its left lobe
    const s = new THREE.Shape();
    s.moveTo(0, -0.34);
    s.bezierCurveTo(-0.12, -0.24, -0.38, -0.06, -0.36, 0.12);
    s.bezierCurveTo(-0.34, 0.3, -0.12, 0.36, 0, 0.2);
    s.bezierCurveTo(0.12, 0.36, 0.34, 0.3, 0.36, 0.12);
    s.bezierCurveTo(0.38, -0.06, 0.12, -0.24, 0, -0.34);
    const red = gloss("#ff2f50", { roughness: 0.22, emissiveIntensity: 0.25 });
    return [[puffy(s, 0.08, 0.1, 8), red], shine(-0.19, 0.17, 0.17, 0.06), shine(-0.08, 0.25, 0.15, 0.025)];
  },
  crocs: () => { // an open jaw, two big fangs at the front, a tongue
    const gum = gloss("#e2506a"), parts = [];
    for (const up of [1, -1]) {
      const jaw = (g) => at(g, 0, up * 0.1, -0.1, -up * 0.55, 0, 0);
      parts.push([jaw(new THREE.TorusGeometry(0.24, 0.08, 12, 28, Math.PI).rotateX(Math.PI / 2)), gum]);
      for (let a = 0.3; a < Math.PI - 0.25; a += 0.28) { const big = Math.abs(a - Math.PI / 2) > 0.45 && Math.abs(a - Math.PI / 2) < 0.75, h = big ? 0.26 : 0.12; parts.push([jaw(at(new THREE.ConeGeometry(big ? 0.05 : 0.035, h, 8), Math.cos(a) * 0.24, -up * (0.05 + h / 2), Math.sin(a) * 0.24, up > 0 ? Math.PI : 0)), IVORY]); }
    }
    parts.push([at(new THREE.SphereGeometry(0.16, 16, 10), 0, -0.12, 0.0, 0.55, 0, 0, [1, 0.3, 0.9]), gloss("#ff8a9a")]);
    return parts.map(([g, m]) => [at(g, 0, 0, 0, 0.5), m]); // tipped toward the eye: into the open mouth
  },
  carapace: () => { // a turtle's shell: a dome, hexagonal plates, a golden rim
    const shell = gloss("#3a8fd8"), plate = gloss("#8fd0ff", { emissiveIntensity: 0.25 }), A = 0.3, B = 0.2, parts = [[new THREE.SphereGeometry(A, 32, 14, 0, Math.PI * 2, 0, Math.PI / 2).scale(1, B / A, 1), shell]];
    const put = (th, ph) => { const p = new THREE.Vector3(A * Math.sin(th) * Math.cos(ph), B * Math.cos(th), A * Math.sin(th) * Math.sin(ph)), n = new THREE.Vector3(p.x / (A * A), p.y / (B * B), p.z / (A * A)).normalize(); const g = new THREE.CylinderGeometry(0.085, 0.09, 0.03, 6); g.applyQuaternion(new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), n)); return [g.translate(p.x, p.y, p.z), plate]; };
    parts.push(put(0, 0));
    for (let k = 0; k < 6; k++) parts.push(put(0.95, (k * Math.PI) / 3));
    parts.push([new THREE.TorusGeometry(A, 0.035, 10, 40).rotateX(Math.PI / 2), gloss("#ffd27a", { metalness: 0.4 })], [new THREE.CylinderGeometry(A, A * 0.9, 0.05, 32).translate(0, -0.03, 0), gloss("#f0e0a0")]);
    return parts.map(([g, m]) => [at(g, 0, -0.05, 0, 0.45), m]);
  },
  plume: () => { // a curved feather, green at the quill turning pale at the tip
    const s = new THREE.Shape();
    s.moveTo(0, -0.3);
    s.quadraticCurveTo(0.19, -0.05, 0.11, 0.25);
    s.quadraticCurveTo(0.05, 0.4, 0, 0.42);
    s.quadraticCurveTo(-0.07, 0.38, -0.12, 0.22);
    s.quadraticCurveTo(-0.18, -0.06, 0, -0.3);
    const curve = (x, y) => 0.35 * (y * y) - 0.15 * x * x, vane = bend(puffy(s, 0.012, 0.012, 3), curve);
    const tip = new THREE.Shape(); tip.moveTo(0, 0.16); tip.quadraticCurveTo(0.1, 0.27, 0.05, 0.37); tip.quadraticCurveTo(0, 0.43, -0.05, 0.37); tip.quadraticCurveTo(-0.1, 0.27, 0, 0.16);
    const pale = bend(puffy(tip, 0.012, 0.012, 3).translate(0, 0, 0.012), curve), quill = new THREE.TubeGeometry(new THREE.CatmullRomCurve3([-0.48, -0.3, 0, 0.42].map((y) => new THREE.Vector3(0, y, curve(0, y) + 0.016))), 20, 0.013, 6);
    return [[vane, gloss("#4cc85a")], [pale, gloss("#d8ffb8")], [quill, IVORY]].map(([g, m]) => [at(g, 0, 0.04, 0, 0, 0, -0.4, [1.4, 1.1, 1.4]), m]);
  },
  rafale: () => { // a volley of three frisbee discs, a white stripe on each
    const profile = [[0, 0.06], [0.12, 0.065], [0.19, 0.045], [0.21, 0], [0.19, -0.035], [0.05, -0.02], [0, -0.02]].map(([x, y]) => new THREE.Vector2(x, y)), parts = [];
    for (let k = 0; k < 3; k++) { const x = -0.24 + k * 0.24, y = -0.14 + k * 0.14, s = 0.85 + k * 0.2, put = (g) => at(g, x, y, -k * 0.08, 1.0, 0, -0.3, [s, s, s]); parts.push([put(new THREE.LatheGeometry(profile, 32)), gloss("#ffd23a")], [put(new THREE.TorusGeometry(0.15, 0.012, 6, 32).rotateX(Math.PI / 2).translate(0, 0.06, 0)), WHITE]); }
    return parts;
  },
  greffe: () => { // a bone, a pink bandage round its middle with a red cross
    const bone = gloss("#f6ecd6", { roughness: 0.45 }), put = (g) => at(g, 0, 0, 0, 0, 0, 0.8), parts = [[put(new THREE.CylinderGeometry(0.045, 0.045, 0.42, 14)), bone]];
    for (const y of [-0.22, 0.22]) for (const x of [-0.048, 0.048]) parts.push([put(new THREE.SphereGeometry(0.075, 16, 10).translate(x, y, 0)), bone]);
    parts.push([put(new THREE.CylinderGeometry(0.062, 0.062, 0.13, 16)), gloss("#ff8fc8")], [put(new THREE.BoxGeometry(0.055, 0.018, 0.014).translate(0, 0, 0.062)), gloss("#e8263c")], [put(new THREE.BoxGeometry(0.018, 0.055, 0.014).translate(0, 0, 0.062)), gloss("#e8263c")]);
    return parts;
  },
  camo: () => { // a domino mask wrapped round, its ribbons trailing, a ghost of itself shimmering behind
    const s = new THREE.Shape();
    s.moveTo(-0.36, 0.06);
    s.bezierCurveTo(-0.3, 0.2, -0.1, 0.18, 0, 0.1);
    s.bezierCurveTo(0.1, 0.18, 0.3, 0.2, 0.36, 0.06);
    s.bezierCurveTo(0.38, -0.1, 0.22, -0.18, 0.1, -0.1);
    s.bezierCurveTo(0.05, -0.06, -0.05, -0.06, -0.1, -0.1);
    s.bezierCurveTo(-0.22, -0.18, -0.38, -0.1, -0.36, 0.06);
    for (const x of [-0.17, 0.17]) s.holes.push(new THREE.Path().absellipse(x, 0.03, 0.085, 0.055, 0, Math.PI * 2, true));
    const wrap = (x) => -0.9 * x * x, mask = () => bend(puffy(s, 0.03, 0.022, 4), wrap), violet = gloss("#9a5cff");
    const ribbon = (side) => new THREE.TubeGeometry(new THREE.CatmullRomCurve3([[0.35, 0.06, wrap(0.35)], [0.42, 0.02, -0.2], [0.4, -0.12, -0.32], [0.46, -0.24, -0.38]].map(([x, y, z]) => new THREE.Vector3(side * x, y, z))), 16, 0.018, 6);
    return [[mask(), violet], [ribbon(1), violet], [ribbon(-1), violet], [at(mask(), 0.06, 0.05, -0.08, 0, 0, 0, [1.08, 1.08, 1]), gloss("#d6b8ff", { transparent: true, opacity: 0.35, depthWrite: false })]];
  },
  double: () => { // two golden stars, the big one in front
    const star = new THREE.Shape();
    for (let k = 0; k <= 10; k++) { const r = k % 2 ? 0.11 : 0.27, a = Math.PI / 2 + (k * Math.PI) / 5; k ? star.lineTo(Math.cos(a) * r, Math.sin(a) * r) : star.moveTo(Math.cos(a) * r, Math.sin(a) * r); }
    const gold = gloss("#ffb21e", { metalness: 0.45, roughness: 0.28, emissiveIntensity: 0.22 });
    return [[at(puffy(star, 0.05, 0.04, 3), 0.06, -0.04, 0.05), gold], [at(puffy(star, 0.05, 0.04, 3), -0.14, 0.14, -0.06, 0, 0, 0.3, [0.62, 0.62, 0.62]), gold], shine(-0.02, 0.06, 0.12, 0.035)];
  },
  piege: () => { // a jaw trap, half shut: a steel base, two toothed jaws, a red plate, the springs
    const steel = gloss("#9aa6b8", { metalness: 0.6, roughness: 0.35, emissiveIntensity: 0.05 }), dark = gloss("#5a6476", { metalness: 0.5, roughness: 0.45, emissiveIntensity: 0.03 }), parts = [];
    parts.push([new THREE.CylinderGeometry(0.21, 0.23, 0.04, 28).translate(0, -0.2, 0), dark], [new THREE.CylinderGeometry(0.08, 0.08, 0.03, 18).translate(0, -0.17, 0), gloss("#e8263c")]);
    for (const side of [1, -1]) {
      const put = (g) => at(g, 0, -0.2, 0, -side * 0.75, 0, 0);
      parts.push([put(new THREE.TorusGeometry(0.2, 0.022, 8, 28, Math.PI)), steel]);
      for (let a = 0.3; a < Math.PI - 0.2; a += 0.32) parts.push([put(at(new THREE.ConeGeometry(0.022, 0.07, 6), Math.cos(a) * 0.2, Math.sin(a) * 0.2, side * 0.03, side * Math.PI / 2)), steel]);
    }
    for (const x of [-0.24, 0.24]) parts.push([new THREE.TorusGeometry(0.045, 0.014, 6, 16).rotateY(Math.PI / 2).translate(x, -0.18, 0), dark]);
    return parts.map(([g, m]) => [at(g, 0, 0.12, 0, 0.45, 0, 0, [1.35, 1.35, 1.35]), m]); // bigger, tipped toward the eye
  },
};
const glowTex = (() => { const c = document.createElement("canvas"); c.width = c.height = 64; const g = c.getContext("2d"), r = g.createRadialGradient(32, 32, 0, 32, 32, 32); r.addColorStop(0, "rgba(255,255,255,0.9)"); r.addColorStop(0.4, "rgba(255,255,255,0.35)"); r.addColorStop(1, "rgba(255,255,255,0)"); g.fillStyle = r; g.fillRect(0, 0, 64, 64); return new THREE.CanvasTexture(c); })();
const protos = new Map(), halos = new Map();
// a token of that kind: a group to spin and bob; halo false for one lying on the ground (a sown trap)
export const token = (kind, halo = true) => {
  if (!protos.has(kind)) protos.set(kind, bake(MAKE[kind]()));
  const g = protos.get(kind).clone();
  if (halo) {
    if (!halos.has(kind)) halos.set(kind, new THREE.SpriteMaterial({ map: glowTex, color: kind === "heart" ? "#ff4060" : BOONS[kind].css, blending: THREE.AdditiveBlending, depthWrite: false, transparent: true, opacity: 0.7 }));
    const s = new THREE.Sprite(halos.get(kind));
    s.scale.setScalar(1.3);
    g.add(s);
  }
  return g;
};
