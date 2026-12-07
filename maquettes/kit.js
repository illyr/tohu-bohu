// The LBA-style detail kit: textures painted on canvases, irregular low-poly pieces, prop families drawn by instancing.
// Made for the vignette (vignette.js), to dress the game's zones later: every piece takes metres and draws its randomness from the grid's hash.
import * as THREE from "three";
import { mergeGeometries, mergeVertices, toCreasedNormals } from "three/addons/utils/BufferGeometryUtils.js";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";
import * as lisse from "./lisse.js";
import { souder } from "./soudure.js";
import { HALF, M, STOREY, at, cellAt, cells, hash, noise, roofOf, shade, walkable } from "./carte.js";

export const STONE = "#8E9AAE", PINK = "#E8A0A0", TEAL = "#2F8F8A", VIOLET = "#6E5A8A", OLIVE = "#6E7A30", WOOD = "#7A4A2A", CREAM = "#F2E8D8";

// ---- helpers
export const paint = (color, extra) => new THREE.MeshStandardMaterial({ color, flatShading: true, roughness: 0.9, ...extra });
const UP = new THREE.Vector3(0, 1, 0);
export const place = (x, y, z, sx, sy, sz, ry = 0) => new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), new THREE.Quaternion().setFromAxisAngle(UP, ry), new THREE.Vector3(sx, sy, sz));
// a stair's step laid as two or three stones (user 02/12: « moins industrielles »): each its own width, nudged, a hair turned, its top a little off; the walking solids stay the flight's own
export const tread = (blocks, x, y0, y, z, d, w, alongX, colour, seed, n = 2 + Math.floor(hash(seed, 1) * 3)) => { // n: how many stones (or boards) across
  const cuts = [0, ...Array.from({ length: n - 1 }, (_, k) => (k + 1) / n + (hash(seed, k + 2) - 0.5) * 0.5 / n), 1]; // 2 to 4 stones, cut anywhere
  for (let k = 0; k < n; k++) {
    const a = -w / 2 + cuts[k] * w, b = -w / 2 + cuts[k + 1] * w, c = (a + b) / 2, top = y + (hash(seed, k + 5) - 0.3) * 0.07, off = (hash(seed, k + 6) - 0.5) * 0.1, dd = d * (0.93 + hash(seed, k + 7) * 0.12), ry = (hash(seed, k + 8) - 0.5) * 0.14, gap = 0.02 + hash(seed, k + 10) * 0.05; // some sunk a little, some proud, each turned its own way
    blocks.push([alongX ? place(x + off, (y0 + top) / 2, z + c, dd, top - y0, b - a - gap, ry) : place(x + c, (y0 + top) / 2, z + off, b - a - gap, top - y0, dd, ry), shade(colour, (hash(seed, k + 9) - 0.5) * 0.2)]);
  }
};
// one mesh per 64 m block, so what lies out of the eye's and the shadows' frustum, or past the fog, is not drawn: no gain on a strong GPU, insurance for a weak one
export const chunks = [], CHUNK = 64;
// what casts a shadow need not be what is seen: a stone's 108 triangles drawn again in the sun's pass, ×30 000 in the centre, for an outline a plain box gives within a texel.
// proxy: that box, on a layer only the sun's shadow camera sees (vignette.js enables it there; the mirror skips it), sharing the stones' matrices
export const SHADOW_ONLY = 3, BOX = globalThis.location?.search.includes("proxy=0") ? null : new THREE.BoxGeometry(1, 1, 1); // ?proxy=0: the stones cast their own, to compare
const PROXY = new THREE.MeshBasicMaterial();
// far: [geometry, material], the stones' plain boxes: blocks of LOD_CELL, each drawn rounded within LOD_D of the eye, boxes past it (vignette.js frame: userData.lod 1 / 2).
// The town's 30 000 stones of 108 triangles cost the laptop's iGPU 4 ms in their vertices alone: thrown out of the clip box in the shader they cost the same (06/12)
export const LOD_D = 30, LOD_CELL = 16;
export const instances = (scene, geometry, material, list, shadow = true, proxy = null, far = null) => {
  const cell = far ? LOD_CELL : CHUNK;
  const by = new Map(), at = new THREE.Vector3(), per = Object.entries(geometry.attributes).filter(([, a]) => a.isInstancedBufferAttribute);
  list.forEach(([m], k) => { at.setFromMatrixPosition(m); const key = `${Math.floor(at.x / cell)},${Math.floor(at.z / cell)}`; (by.get(key) ?? by.set(key, []).get(key)).push(k); });
  for (const ks of by.values()) {
    const g = per.length ? geometry.clone() : geometry; // a per-instance attribute (the leaves' seed) is cut along with the instances
    for (const [n, a] of per) g.setAttribute(n, new THREE.InstancedBufferAttribute(new a.array.constructor(ks.flatMap((k) => [...a.array.subarray(k * a.itemSize, (k + 1) * a.itemSize)])), a.itemSize));
    const mesh = new THREE.InstancedMesh(g, material, ks.length);
    ks.forEach((k, j) => { mesh.setMatrixAt(j, list[k][0]); if (list[k][1]) mesh.setColorAt(j, new THREE.Color(list[k][1])); });
    mesh.castShadow = shadow && !proxy;
    mesh.receiveShadow = true;
    mesh.computeBoundingSphere();
    scene.add(mesh);
    chunks.push(mesh);
    if (far) { const f = new THREE.InstancedMesh(far[0], far[1], ks.length); f.instanceMatrix = mesh.instanceMatrix; f.instanceColor = mesh.instanceColor; f.receiveShadow = true; f.computeBoundingSphere(); f.userData.lod = 2; mesh.userData.lod = 1; scene.add(f); chunks.push(f); }
    if (shadow && proxy) {
      const p = new THREE.InstancedMesh(proxy, PROXY, ks.length);
      p.instanceMatrix = mesh.instanceMatrix;
      p.castShadow = true;
      p.layers.set(SHADOW_ONLY);
      p.userData.shadowOnly = true;
      p.computeBoundingSphere();
      scene.add(p);
    }
  }
};
export const canvasTexture = (w, h, draw) => {
  const cv = Object.assign(document.createElement("canvas"), { width: w, height: h });
  draw(cv.getContext("2d"), w, h);
  const t = new THREE.CanvasTexture(cv);
  t.colorSpace = THREE.SRGBColorSpace;
  t.anisotropy = 8;
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  return t;
};
// what moves on its own every frame, run by vignette.js: the water's textures sliding downstream, the spray thrown up at a fall's foot
export const ticks = [];
export const wind = { value: 0 }; // the wind's clock, read by the swaying crowns and the leaves on the ground
ticks.push((dt) => (wind.value += dt));
export const flowing = (texture, du, dv) => { const t = texture.clone(); t.userData.flow = true; ticks.push((dt) => t.offset.set((t.offset.x + du * dt) % 1, (t.offset.y + dv * dt) % 1)); return t; }; // du, dv: uv a second, the copy sharing the painted canvas
export const spray = (scene, feet, y) => { // feet: [x, z, a, b], the fall's foot and the way it falls out; white motes thrown up and out of the pool, fading
  const pos = [], seed = [];
  feet.forEach(([x, z, a, b], f) => { for (let k = 0; k < 40; k++) { const out = 0.4 + hash(f, k) * 2.2, side = (hash(k, f + 3) - 0.5) * 2.4; pos.push(x + a * out - b * side, y, z + b * out + a * side); seed.push(hash(k, f + 7)); } });
  const g = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)).setAttribute("seed", new THREE.Float32BufferAttribute(seed, 1));
  const m = new THREE.ShaderMaterial({ transparent: true, depthWrite: false, uniforms: { time: { value: 0 } },
    vertexShader: `uniform float time; attribute float seed; varying float vA;
void main() { float t = fract(seed * 7.3 + time * (0.35 + seed * 0.3)); vec3 p = position; p.y += t * (2.5 + seed * 3.0) - t * t * 1.5; p.xz += (vec2(fract(seed * 13.1), fract(seed * 29.7)) - 0.5) * t * 3.0;
  vA = (1.0 - t) * min(1.0, t * 6.0); vec4 mv = modelViewMatrix * vec4(p, 1.0); gl_PointSize = min(64.0, (120.0 + seed * 120.0) * (1.0 + t) / -mv.z); gl_Position = projectionMatrix * mv; }`,
    fragmentShader: "varying float vA; void main() { vec2 d = gl_PointCoord - 0.5; float r = dot(d, d) * 4.0; if (r > 1.0) discard; gl_FragColor = vec4(1.0, 1.0, 1.0, vA * 0.75 * (1.0 - r)); }",
  });
  const points = new THREE.Points(g, m);
  points.frustumCulled = false;
  points.userData.cat = "eau";
  scene.add(points);
  ticks.push((dt) => (m.uniforms.time.value += dt));
};
export const surf = (scene, spots, y) => { // spots: [x, z, a, b, top], a cliff's foot, the way out to sea, its top; a wall of water a few metres over the cliff's top rolls in slowly from 120 m out, its lip curling over from one end to the other, and crashes on the cliff's face; its spray falls no further than the coastal path
  const PROFILE = [[6, 0, "#2E9EA8"], [3.5, 0.35, "#2A98A3"], [1.8, 0.7, "#2E9EA8"], [0.6, 0.93, "#3AA8B0"], [-0.4, 1, "#7CCFCB"], [-1.4, 0.92, "#F2FAF8", -0.55, 0.85], [-1.8, 0.72, "#D8F2EF", -0.7, 0.65], [-1, 0.6, "#9EDCD6", -0.75, 0.5], [-0.3, 0.45, "#3FB0B4", -0.8, 0.35], [-0.4, 0.15, "#2E9EA8", -0.85, 0.15], [-0.9, 0, "#BFE9E4"]]; // the crest's cross-section, sea side first, each colour the band ending at its point (flat shading takes a face's last corner), the lip thrown out then the hollow under it; the last pair, where the lip still stands as a steep face
  const W = Array.from({ length: 33 }, (_, i) => i / 16 - 1);
  const bent = (k, f) => { const P = PROFILE.map((q) => (f ? [q[3] ?? q[0], q[4] ?? q[1]] : [q[0], q[1]])), a = P[Math.max(k - 1, 0)], b = P[Math.min(k + 1, P.length - 1)]; return [b[1] - a[1], a[0] - b[0]]; }; // a profile point's normal in (out, up), straight (f) or curled: the crest shaded round (user 02/12)
  const fog = (vs) => [vs.replace("void main() {", "#include <fog_pars_vertex>\nvoid main() {").replace("gl_Position = projectionMatrix * mv;", "gl_Position = projectionMatrix * mv; vec4 mvPosition = mv;\n#include <fog_vertex>\n"), "#include <fog_pars_fragment>\n"];
  const state = `uniform float time;
float height(float u, float c, float Hm, float k, float wx) { return Hm * (0.15 + 0.85 * pow(u, 1.5)) * (1.0 - smoothstep(0.68, 0.74, c)) * (1.0 - k * k * k * k) * (0.9 + 0.07 * sin(k * 4.0 + wx * 20.0 + time * 0.3) + 0.03 * sin(k * 17.0 + wx * 9.0)); }`; // ragged along its length
  const cycle = "float P = 45.0 + wave.x * 20.0, c = fract(time / P + wave.x * 7.0), u = clamp(c / 0.7, 0.0, 1.0), Hm = max(wave.y - position.y, 6.0) + 4.0 + wave.x * 6.0, hw = 30.0 + wave.x * 20.0; vec2 dir = spot.zw, side = vec2(-dir.y, dir.x);"; // each spot its own beat: rolling in for 70 % (~4 m/s), then the burst; its crest 4 to 10 m over the cliff's top
  const pos = [], spot = [], wave = [], local = [], face = [], tint = [], index = [], nrm = [];
  spots.forEach(([x, z, a, b, top], f) => {
    const base = pos.length / 3;
    W.forEach((w, i) => PROFILE.forEach(([d, h, colour, fd = d, fh = h], j) => {
      const col = new THREE.Color(d > 1 && hash(i + f * 31, j + 175) < 0.2 ? "#5FC2C0" : colour).multiplyScalar(0.94 + hash(j + f * 17, i + 176) * 0.12); // foam streaks down its back, every face its own shade
      pos.push(x, y, z); spot.push(x, z, a, b); wave.push(hash(f, 160), top); local.push(w, d, h); face.push(fd, fh); tint.push(col.r, col.g, col.b); nrm.push(...bent(j, true), ...bent(j, false));
    }));
    for (let i = 0; i + 1 < W.length; i++) for (let j = 0; j + 1 < PROFILE.length; j++) { const p = base + i * PROFILE.length + j, q = p + PROFILE.length; index.push(p, q, p + 1, p + 1, q, q + 1); }
  });
  const g = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)).setAttribute("spot", new THREE.Float32BufferAttribute(spot, 4)).setAttribute("wave", new THREE.Float32BufferAttribute(wave, 2)).setAttribute("local", new THREE.Float32BufferAttribute(local, 3)).setAttribute("face", new THREE.Float32BufferAttribute(face, 2)).setAttribute("tint", new THREE.Float32BufferAttribute(tint, 3)).setAttribute("nrm", new THREE.Float32BufferAttribute(nrm, 4)).setIndex(index);
  const uniforms = THREE.UniformsUtils.merge([THREE.UniformsLib.fog, { time: { value: 0 } }]), [vs, fs] = fog(`${state} attribute vec4 spot; attribute vec2 wave, face; attribute vec3 local, tint; attribute vec4 nrm; varying vec3 vC, vN; varying vec3 vW;
void main() { ${cycle} float k = local.x, H = height(u, c, Hm, k, wave.x), S = 0.7 + H * 0.25, e = wave.x > 0.5 ? (1.0 - k) * 0.5 : (k + 1.0) * 0.5, curl = clamp((u - 0.5 - 0.25 * e) / 0.2, 0.0, 1.0), D = mix(120.0, 2.0, u) + 1.8 * S; // the lip peels from one end to the other; at the end its tip stands 2 m off the cliff
  vec2 dh = mix(face, local.yz, curl), xz = spot.xy + dir * (D + dh.x * S) + side * (k * hw + sin(time * 0.4 + k * 2.0 + wave.x * 9.0) * 1.0);
  vC = tint * (0.85 + 0.15 * u); vec2 n2 = mix(nrm.xy, nrm.zw, curl); vN = normalize(vec3(dir.x, 0.0, dir.y) * n2.x / S + vec3(0.0, n2.y / max(H, 0.3), 0.0)); vW = vec3(xz.x, position.y - 0.2 + dh.y * H, xz.y); vec4 mv = modelViewMatrix * vec4(vW, 1.0); gl_Position = projectionMatrix * mv; }`);
  const crests = new THREE.Mesh(g, new THREE.ShaderMaterial({ uniforms, fog: true, side: THREE.DoubleSide, vertexShader: vs, fragmentShader: `${fs}varying vec3 vC, vN; varying vec3 vW; void main() { vec3 n = normalize(vN); n *= sign(n.y + 1e-3); gl_FragColor = vec4(vC * (0.8 + 0.12 * n.y + 0.12 * max(dot(n, normalize(vec3(0.3, 1.0, 0.5))), 0.0)), 1.0); // shaded round, its bands blended\n#include <fog_fragment>\n}` }));
  const pp = [], ps = [], pw = [], seed = [];
  spots.forEach(([x, z, a, b, top], f) => { for (let k = 0; k < 300; k++) { pp.push(x, y, z); ps.push(x, z, a, b); pw.push(hash(f, 160), top); seed.push(hash(k, f + 161)); } });
  const pg = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(pp, 3)).setAttribute("spot", new THREE.Float32BufferAttribute(ps, 4)).setAttribute("wave", new THREE.Float32BufferAttribute(pw, 2)).setAttribute("seed", new THREE.Float32BufferAttribute(seed, 1));
  const [pvs, pfs] = fog(`${state} attribute vec4 spot; attribute vec2 wave; attribute float seed; varying float vA;
void main() { ${cycle} float t = (c - 0.68 - seed * 0.05) / 0.27, peak = (wave.y - position.y) * 0.5 + Hm * (0.2 + fract(seed * 7.7) * 0.4), s = 1.0; vA = 0.0; vec3 p = position;
  if (t > 0.0 && t < 1.0) { p.y += peak * sin(3.1416 * pow(t, 0.55)); p.xz = spot.xy + dir * (0.8 + fract(seed * 13.1) * 6.0 - t * 4.5 * fract(seed * 5.3)) + side * (fract(seed * 29.7) - 0.5) * 2.0 * hw * (0.7 + t * 0.6); vA = (1.0 - t) * min(1.0, t * 10.0) * 0.85; } // the burst, falling back short of the path's far side
  else if (c < 0.68 && seed < 0.35) { float k = fract(seed * 29.7) * 1.6 - 0.8, H = height(u, c, Hm, k, wave.x), S = 0.7 + H * 0.25, f = fract(time * 0.35 + seed * 17.0); vec2 crest = spot.xy + dir * (mix(120.0, 2.0, u) + 1.4 * S + f * 9.0) + side * k * hw; p = vec3(crest.x, position.y + H * 0.97 + f * 2.5, crest.y); vA = (1.0 - f) * min(1.0, f * 6.0) * 0.55 * smoothstep(0.3, 0.7, u); s = 0.35; } // spindrift blown back off the crest
  vec4 mv = modelViewMatrix * vec4(p, 1.0); gl_PointSize = vA > 0.0 ? min(256.0, s * (3000.0 + seed * 6000.0) * (0.6 + max(t, 0.0)) / -mv.z) : 0.0; gl_Position = projectionMatrix * mv; }`);
  const pm = new THREE.ShaderMaterial({ uniforms: { ...uniforms, time: uniforms.time }, fog: true, transparent: true, depthWrite: false, vertexShader: pvs, fragmentShader: `${pfs}varying float vA; void main() { vec2 d = gl_PointCoord - 0.5; float r = dot(d, d) * 4.0; if (r > 1.0 || vA < 0.01) discard; gl_FragColor = vec4(0.97, 0.99, 1.0, vA * (1.0 - r * r));\n#include <fog_fragment>\n}` });
  const burst = new THREE.Points(pg, pm);
  for (const o of [crests, burst]) { o.frustumCulled = false; o.userData.cat = "eau"; scene.add(o); }
  ticks.push((dt) => (uniforms.time.value += dt));
  return (px, pz) => { // the push, in m/s, of a wave's burst falling on (px, pz), the same beat as the shaders: inland, while the spray comes down on the cliff's top
    for (const [[x, z, a, b], f] of spots.map((p, f) => [p, f])) {
      const w = hash(f, 160), v = uniforms.time.value / (45 + w * 20) + w * 7, c = v - Math.floor(v), out = (px - x) * a + (pz - z) * b, along = (pz - z) * a - (px - x) * b;
      if (c > 0.69 && c < 0.77 && out > -9 && out < 2 && Math.abs(along) < (30 + w * 20) * 0.85) { const k = 7 * Math.sin((Math.PI * (c - 0.69)) / 0.08); return [-a * k, -b * k]; }
    }
    return null;
  };
};
export const vents = (scene, spots) => { // spots: [x, y, z] on the lava; a bubble swells and bursts, a puff of steam rises where it burst
  const pos = [], seed = [], kind = [];
  spots.forEach(([x, y, z], f) => { for (let k = 0; k < 7; k++) { pos.push(x + (k ? (hash(f, k) - 0.5) * 0.5 : 0), y + 0.04, z + (k ? (hash(k, f) - 0.5) * 0.5 : 0)); seed.push(hash(f, 11)); kind.push(k); } }); // k 0 the bubble, 1..6 its steam
  const g = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(pos, 3)).setAttribute("seed", new THREE.Float32BufferAttribute(seed, 1)).setAttribute("kind", new THREE.Float32BufferAttribute(kind, 1));
  const m = new THREE.ShaderMaterial({ transparent: true, depthWrite: false, uniforms: { time: { value: 0 } },
    vertexShader: `uniform float time; attribute float seed, kind; varying float vA, vK;
void main() { float c = fract(seed * 5.0 + time / (2.5 + seed * 2.5)), t = (c - 0.3 - kind * 0.03) / 0.6, s; vec3 p = position; vK = kind;
  if (kind < 0.5) { s = c < 0.3 ? 0.3 + c * 3.0 : 0.0; vA = 1.0; }
  else { t = clamp(t, 0.0, 1.0); p.y += t * (3.0 + seed * 2.0); p.x += sin(kind * 2.1 + seed * 9.0) * t * 1.2; s = 0.8 + t * 2.6; vA = (1.0 - t) * min(1.0, t * 8.0) * 0.8; }
  vec4 mv = modelViewMatrix * vec4(p, 1.0); gl_PointSize = min(256.0, s * 900.0 / -mv.z); gl_Position = projectionMatrix * mv; }`,
    fragmentShader: `varying float vA, vK;
void main() { vec2 d = gl_PointCoord - 0.5; float r = dot(d, d) * 4.0; if (r > 1.0 || vA < 0.01) discard;
  if (vK < 0.5) { gl_FragColor = vec4(mix(vec3(1.0, 0.9, 0.45), vec3(0.75, 0.22, 0.08), r * r) + step(length(d + 0.18), 0.08) * 0.5, 1.0); }
  else gl_FragColor = vec4(0.93, 0.89, 0.84, vA * (1.0 - r)); }`,
  });
  const points = new THREE.Points(g, m);
  points.frustumCulled = false;
  points.userData.cat = "eau";
  scene.add(points);
  ticks.push((dt) => (m.uniforms.time.value += dt));
};
export const rainbow = (scene, x, y, z, r, ry = 0) => { // a faint arc in the spray, red outside, violet inside, light added to the sky behind it
  const w = r * 0.14, g = new THREE.RingGeometry(r - w, r, 64, 1, 0, Math.PI);
  const m = new THREE.ShaderMaterial({ transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, side: THREE.DoubleSide, uniforms: { r0: { value: r - w }, r1: { value: r } },
    vertexShader: "varying vec2 vP; void main() { vP = position.xy; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }",
    fragmentShader: `uniform float r0, r1; varying vec2 vP;
void main() { float t = (length(vP) - r0) / (r1 - r0), h = (1.0 - t) * 0.78; vec3 c = clamp(abs(mod(h * 6.0 + vec3(0.0, 4.0, 2.0), 6.0) - 3.0) - 1.0, 0.0, 1.0);
  gl_FragColor = vec4(c * sin(t * 3.1416) * 0.5 * smoothstep(0.0, 0.25, vP.y / r1), 1.0); }`,
  });
  const arc = new THREE.Mesh(g, m);
  arc.position.set(x, y, z);
  arc.rotation.y = ry;
  scene.add(arc);
};
const rgb = (hex) => { const n = parseInt(hex.slice(1), 16); return [n >> 16, (n >> 8) & 255, n & 255]; };

// a unit box with its edges cut: nothing in LBA has a sharp edge
export const chamfer = (b = 0.12) => {
  const s = 0.5 - b, shape = new THREE.Shape([new THREE.Vector2(-s, -s), new THREE.Vector2(s, -s), new THREE.Vector2(s, s), new THREE.Vector2(-s, s)]);
  return new THREE.ExtrudeGeometry(shape, { depth: 1 - 2 * b, bevelEnabled: true, bevelThickness: b, bevelSize: b, bevelSegments: 1 }).translate(0, 0, b - 0.5);
};
// only positions and face normals, so any pieces merge together
const solid = (g) => {
  g = g.index ? g.toNonIndexed() : g;
  for (const n of Object.keys(g.attributes)) if (n !== "position") g.deleteAttribute(n);
  g.computeVertexNormals();
  return g;
};
// every corner moved a little: the jitter comes from the corner's position, so the faces sharing it stay joined
export const rough = (geometry, amount, seed = 0) => {
  const g = solid(geometry), p = g.attributes.position;
  for (let k = 0; k < p.count; k++) {
    const x = p.getX(k), y = p.getY(k), z = p.getZ(k), q = Math.round(x * 1000) * 7 + Math.round(y * 1000) * 13 + Math.round(z * 1000) * 31 + seed;
    p.setXYZ(k, x + (hash(q, 1) - 0.5) * amount, y + (hash(q, 2) - 0.5) * amount, z + (hash(q, 3) - 0.5) * amount);
  }
  g.computeVertexNormals();
  return g;
};
const FAR_BOX = new THREE.BoxGeometry(1, 1, 1); // the stones past LOD_D: 12 triangles
const STONES = rough(new RoundedBoxGeometry(1, 1, 1, 1, 0.25), 0.06, 1); // rounded on every edge by roundedBlocks, jittered a little (chamfer() tried 02/12 for its 44 triangles: faceted, hard creases; kept round)

// ---- textures
// an irregular rounded stone (user 02/12: « trop linéaire … des formes arrondies et irrégulières, moins industrielles »): corners pulled in and rounded, each by its own amount, sides bowed a little; the path only, the caller fills it
export const pebble = (g, x, y, w, h, s, round = 0.35) => {
  const j = (k, a) => hash(s, k) * a, R = Math.min(w, h) * round * (0.6 + j(9, 0.8));
  const c = [[x + j(1, w * 0.06), y + j(2, h * 0.1)], [x + w - j(3, w * 0.06), y + j(4, h * 0.1)], [x + w - j(5, w * 0.06), y + h - j(6, h * 0.1)], [x + j(7, w * 0.06), y + h - j(8, h * 0.1)]];
  const toward = (p, q) => { const d = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1, t = Math.min(R, d / 2.2) / d; return [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]; };
  const side = (a, b, k) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, o = (j(10 + k, 0.1) - 0.05) * l; g.quadraticCurveTo((a[0] + b[0]) / 2 - ((b[1] - a[1]) / l) * o, (a[1] + b[1]) / 2 + ((b[0] - a[0]) / l) * o, b[0], b[1]); };
  g.beginPath();
  let last, first;
  for (let i = 0; i < 4; i++) {
    const p = c[i], a = toward(p, c[(i + 3) % 4]), b = toward(p, c[(i + 1) % 4]);
    if (i) side(last, a, i); else { g.moveTo(a[0], a[1]); first = a; }
    g.quadraticCurveTo(p[0], p[1], b[0], b[1]); last = b;
  }
  side(last, first, 4);
  g.closePath();
};
export const stoneTexture = canvasTexture(256, 256, (g, w) => {
  g.fillStyle = "#5E6676";
  g.fillRect(0, 0, w, w);
  for (let y = 0, row = 0; y < w; row++) {
    const h = Math.min(w - y, 30 + Math.floor(hash(row, 4) * 16));
    for (let x = -Math.floor(hash(row, 5) * 60), k = 0; x < w; k++) {
      const sw = 34 + Math.floor(hash(row, k + 6) * 62), s = row * 97 + k, up = hash(s, 20) * 4, down = hash(s, 21) * 4; // each stone its own height in the row: the joints wander
      for (const dx of x < 0 ? [0, w] : x + sw > w ? [0, -w] : [0]) { // wraps, so the texture tiles
        g.fillStyle = shade(STONE, (hash(k, row + 3) - 0.5) * 0.3);
        pebble(g, x + dx + 2, y + 2 + up, sw - 4, h - 4 - up - down, s); g.fill();
        g.save(); g.clip(); g.fillStyle = "rgba(255,255,255,0.12)"; g.fillRect(x + dx, y + up, sw, 6); g.restore(); // the light on its top, inside its outline
      }
      x += sw;
    }
    y += h;
  }
});
export const plankTexture = canvasTexture(128, 128, (g, w) => { // boards a little warped: seams that wave (one whole wave across, so it tiles), a slanted butt joint, round knots
  g.fillStyle = "#3E2618"; g.fillRect(0, 0, w, w);
  const seam = (k, x) => k * 16 + Math.sin((x / w) * 6.283 + hash(k % 8, 3) * 6.283) * 1.6;
  for (let k = 0; k < 8; k++) {
    g.fillStyle = shade("#8A5A34", (hash(k, 1) - 0.5) * 0.25);
    g.beginPath(); g.moveTo(0, seam(k, 0) + 0.5);
    for (let x = 4; x <= w; x += 4) g.lineTo(x, seam(k, x) + 0.5);
    for (let x = w; x >= 0; x -= 4) g.lineTo(x, seam(k + 1, x) - 1.5);
    g.fill();
    const cut = Math.floor(hash(k, 2) * w), lean = (hash(k, 4) - 0.5) * 5;
    g.strokeStyle = "#3E2618"; g.lineWidth = 1.6; g.beginPath(); g.moveTo(cut, seam(k, cut)); g.lineTo(cut + lean, seam(k + 1, cut)); g.stroke();
    g.fillStyle = "#2A1A10"; g.beginPath(); g.ellipse((cut + 10 + hash(k, 5) * 30) % w, k * 16 + 6 + hash(k, 6) * 4, 1.4 + hash(k, 7) * 1.4, 1 + hash(k, 8), 0, 0, 7); g.fill();
  }
});
const tileTexture = canvasTexture(128, 128, (g, w) => { // light, so the roof's colour tints it
  g.fillStyle = "#B8ACA4";
  g.fillRect(0, 0, w, w);
  for (let y = 0, row = 0; y < w; y += 16, row++) for (let x = (row % 2) * -10, k = 0; x < w; x += 20, k++) {
    const a = (hash(k, row + 30) - 0.5) * 3, b = (hash(row, k + 31) - 0.5) * 3, d = 15 + hash(k + 32, row) * 4; // each tile a little off: its sides, its droop
    g.fillStyle = shade("#F4EEE8", (hash(k, row) - 0.5) * 0.22);
    g.beginPath();
    g.moveTo(x + 1, y);
    g.lineTo(x + 19, y);
    g.quadraticCurveTo(x + 20, y + 5, x + 19 + b * 0.4, y + 10 + b);
    g.quadraticCurveTo(x + 10 + (a - b), y + d, x + 1 + a * 0.4, y + 10 + a);
    g.quadraticCurveTo(x, y + 5, x + 1, y);
    g.fill();
  }
});
const terraces = new Map();
const terrace = (kind) => terraces.get(kind) ?? terraces.set(kind, kind === "planks" ? plankTexture : canvasTexture(256, 256, (g, w) => { // a terrace floor, 3 m a tile: terracotta tiles or stone flags, uneven
  const [joint, tile, rows] = kind === "tiles" ? ["#6E3426", "#B8604A", [26, 40]] : ["#5E5E64", "#B4AEA4", [44, 72]];
  g.fillStyle = joint; g.fillRect(0, 0, w, w);
  for (let y = 0, row = 0; y < w; row++) {
    const h = Math.min(w - y, rows[0] + Math.floor(hash(row, 61) * (rows[1] - rows[0])));
    for (let x = -Math.floor(hash(row, 62) * 40), k = 0; x < w; k++) {
      const tw = Math.round(h * (0.9 + hash(row, k + 63) * 0.9));
      g.fillStyle = shade(tile, (hash(k, row + 64) - 0.5) * 0.3);
      for (const dx of x < 0 ? [x, x + w] : [x]) { // wraps, so the texture tiles
        pebble(g, dx + 2, y + 2, tw - 4, h - 4, row * 89 + k + (kind === "tiles" ? 0 : 5000), kind === "tiles" ? 0.2 : 0.3); g.fill();
      }
      x += tw;
    }
    y += h;
  }
})).get(kind);
const matTexture = canvasTexture(160, 112, (g) => { // a doormat in the shape of a shield, as in front of LBA's shops
  const shield = (s, col) => {
    g.fillStyle = col;
    g.beginPath();
    g.moveTo(80 - 70 * s, 56 - 46 * s);
    g.lineTo(80 + 70 * s, 56 - 46 * s);
    g.quadraticCurveTo(80 + 70 * s, 56 + 30 * s, 80, 56 + 52 * s);
    g.quadraticCurveTo(80 - 70 * s, 56 + 30 * s, 80 - 70 * s, 56 - 46 * s);
    g.fill();
  };
  shield(1, "#F0E6D0"); shield(0.78, PINK); shield(0.6, "#F0E0A0"); shield(0.38, TEAL);
});
const signTexture = canvasTexture(256, 144, (g, w, h) => { // a shop sign: the disc as emblem, three lines in a made-up script
  g.fillStyle = "#EFE4CC"; g.fillRect(0, 0, w, h);
  for (let k = 0; k < 60; k++) { g.fillStyle = "rgba(90,60,30,0.08)"; g.fillRect(hash(k, 1) * w, hash(k, 2) * h, 6 + hash(k, 3) * 20, 3); }
  g.strokeStyle = "#5A3A22"; g.lineWidth = 8; g.strokeRect(4, 4, w - 8, h - 8);
  for (const [r, c] of [[32, VIOLET], [20, PINK], [7, "#EFE4CC"]]) { g.fillStyle = c; g.beginPath(); g.arc(56, 72, r, 0, 7); g.fill(); }
  g.strokeStyle = "#3E2A1E"; g.lineWidth = 4; g.lineCap = "round";
  for (let line = 0; line < 3; line++) for (let x = 104, k = 0; x < w - 30; k++) {
    const y = 36 + line * 34, n = 2 + Math.floor(hash(line, k) * 2);
    g.beginPath();
    for (let s = 0; s < n; s++) { const a = hash(k + s, line + 5) * 12, b = hash(line + s, k + 9) * 16; s ? g.lineTo(x + a, y + b) : g.moveTo(x + a, y + b); }
    g.stroke();
    x += 16 + (hash(k, line + 2) < 0.2 ? 10 : 0); // a gap between words
  }
});

// ---- the ground, drawn by the GPU from each point's position: warm paving, mostly bare with flat stones strewn over it as in LBA, laid stones by patches; earth with olive patches and pebbles.
// Only the kinds are sampled on the CPU, 4 a metre: nothing to paint at load, the same cost for any size of map.
export const GROUND = { pave: "#CDBEA2", market: "#DCCBAC", skirt: "#D2C2A6", earth: "#7E5634", house: "#B8B2A8", water: "#2E6A6A", bridge: "#8A5A34", out: "#9A8A72", sand: "#EAC888", dirt: "#A06A54", track: "#E6B470", snow: "#E6EDF6", floe: "#DDEFF6", mud: "#6E5048", trail: "#C98AA2", grass: "#CDB84E", path: "#B89A6A", meadow: "#8A9A3C", flagstones: "#C4C0A2", powder: "#F2F6FB", dune: "#EED2A2" }, SOILS = Object.keys(GROUND);
const vec = (hex) => `vec3(${rgb(hex).join(".,")}.)`; // a colour for GLSL, 0-255
const GROUND_GLSL = `
uniform sampler2D kinds; uniform vec4 kindBox; uniform vec2 rosettes[3]; uniform int nRosettes;
varying vec3 vGW;
const vec3 CREAM = ${vec(CREAM)}, PINK = ${vec(PINK)}, PINKD = ${vec(shade(PINK, -0.08))}, GOLD = ${vec("#E0B050")}, GREY = ${vec("#6E6A66")}, VIOLET = ${vec(VIOLET)};
const vec3 GRASS = ${vec("#6E7A30")}, RIM = ${vec("#56622A")}, TAN = ${vec("#94683E")}, CLOD = ${vec("#4A3424")}, GRIT = ${vec("#A07A50")};
const vec3 SALMON = ${vec("#E8A070")}, SALMOND = ${vec("#D88A60")}, CRACK = ${vec("#6A3E34")}, DUST = ${vec("#B88468")}; // the desert's
const vec3 SAND0 = ${vec("#F2DCB0")}, SAND1 = ${vec("#DCB07A")}, SAND2 = ${vec("#D2A898")}; // the sand's other tones: cream, ochre, a pinkish mauve
const vec3 SNOW0 = ${vec("#F4F7FB")}, SNOW1 = ${vec("#D6E0EE")}, SNOWD = ${vec("#AEBCD6")}, ICE0 = ${vec("#EEF8FC")}, ICE1 = ${vec("#CFE6F1")}, ICEC = ${vec("#94BED6")}, MUDD = ${vec("#553C3A")}, CHIP = ${vec("#EEF2F8")}; // the cold's
const vec3 GOLD0 = ${vec("#DCC862")}, GOLD1 = ${vec("#B89E3E")}, MOSS = ${vec("#7A8A30")}, MOSSD = ${vec("#5E6A26")}, SHARD = ${vec("#F0EAD0")}; // the mountain's
const vec3 LEAF0 = ${vec("#A4AE4E")}, LEAF1 = ${vec("#6C7E32")}, CLOVER = ${vec("#647634")}, CLOVERD = ${vec("#4E5E2A")}, PETAL = ${vec("#F2BCC6")}, TURF = ${vec("#6E8A34")}; // the countryside's: a lighter and a darker olive, pink petals
const vec3 ODD0 = ${vec("#D8AFA0")}, ODD1 = ${vec("#B8A8B8")}, ODD2 = ${vec("#E2CC98")}; // a pinkish, a lilac, a golden stone among the others
const float J = 0.035; // a joint's width, in metres
float ghash(int i, int j) { uint h = uint(i) * 374761393u + uint(j) * 668265263u; h = (h ^ (h >> 13u)) * 1274126177u; return float(h ^ (h >> 16u)) / 4294967296.; } // carte.js's hash
float gnoise(vec2 p, float s) { // carte.js's noise
  vec2 f = p / s + 100., u = fract(f), w = u * u * (3. - 2. * u); ivec2 c = ivec2(floor(f));
  float a = ghash(c.x, c.y), b = ghash(c.x + 1, c.y), d = ghash(c.x, c.y + 1), e = ghash(c.x + 1, c.y + 1);
  return a + (b - a) * w.x + (d - a) * w.y + (a - b - d + e) * w.x * w.y;
}
// a stone's id and whether the point lies on a joint, each a different way of laying the stones; false on bare ground
bool edge(vec2 d, vec2 s, int id, float r0, float rv) { // d: a point in a stone of size s; on its joint? each stone its own joint and its own round corners (user 02/12: less industrial)
  float h = J * (0.35 + 0.4 * ghash(id, 9)), R = r0 + rv * ghash(id, 8); vec2 e = min(d, s - d);
  return e.x < h || e.y < h || (e.x < R && e.y < R && length(vec2(R) - e) > R - h);
}
bool bond(vec2 p, float rh, float l0, float lv, out int id, out bool joint) { // running bond, a stone length per row
  int row = int(floor(p.y / rh)); float l = l0 + ghash(row, 1) * lv, u = p.x + ghash(row, 2) * l; int col = int(floor(u / l));
  id = col * 7919 + row; joint = edge(vec2(u - float(col) * l, p.y - float(row) * rh), vec2(l, rh), id, 0.06, 0.08); return true;
}
bool herringbone(vec2 p, out int id, out bool joint) { // bricks two units long, alternate staircases of lying and standing ones; each brick with its own joints and corners (03/12: they were ruled)
  const float u = 0.17; vec2 g = p / u, f = fract(g); int i = int(floor(g.x)), j = int(floor(g.y)), m = (i - j) & 3;
  if (m < 2) { id = (i - m) * 7919 + j; joint = edge(vec2(float(m) + f.x, f.y) * u, vec2(2. * u, u), id, 0.02, 0.035); }
  else { id = (i * 7919 + j - int(m == 2)) * 3 + 1; joint = edge(vec2(f.x, float(m == 2) + f.y) * u, vec2(u, 2. * u), id, 0.02, 0.035); }
  return true;
}
bool basket(vec2 p, out int id, out bool joint) { // pairs of bricks, turned a quarter at each square; each brick with its own joints and corners (03/12)
  const float u = 0.25; int i = int(floor(p.x / (2. * u))), j = int(floor(p.y / (2. * u))); vec2 f = p - vec2(i, j) * 2. * u; bool across = ((i + j) & 1) == 1; float t = across ? f.x : f.y;
  id = (i * 7919 + j) * 2 + int(t >= u); vec2 d = f - (across ? vec2(t >= u ? u : 0., 0.) : vec2(0., t >= u ? u : 0.));
  joint = edge(d, across ? vec2(u, 2. * u) : vec2(2. * u, u), id, 0.025, 0.045); return true;
}
bool strewn(vec2 p, out int id, out float tone) { // bare ground with flat stones strewn over it, each a skewed quad turned any way, with its own shade
  const float c = 0.9; int i0 = int(floor(p.x / c)), j0 = int(floor(p.y / c));
  for (int i = i0 - 1; i <= i0 + 1; i++) for (int j = j0 - 1; j <= j0 + 1; j++) {
    if (ghash(i, j + 40) > 0.5) continue;
    float a = ghash(i + 43, j) * 6.283; vec2 d = p - (vec2(i, j) + 0.2 + vec2(ghash(i, j + 41), ghash(i + 42, j)) * 0.6) * c;
    float v = -d.x * sin(a) + d.y * cos(a), u = d.x * cos(a) + d.y * sin(a) + v * (ghash(i, j + 44) - 0.5);
    float hu = u / (0.18 + ghash(i + 45, j) * 0.14), hv = v / (0.13 + ghash(i, j + 46) * 0.1); if (hu * hu * hu * hu + hv * hv * hv * hv < 1.) { id = i * 7919 + j; tone = ghash(i + 47, j) < 0.7 ? -30. : 18.; return true; }
  }
  return false;
}
bool lay(vec2 p, int kind, out int id, out bool joint, out float tone) { // the laying, per kind, picked by a slow noise: pave strewn, herringbone, flags; market flags, strewn, basket; skirt strewn
  float n = clamp((gnoise(p, 7.) - 0.2) / 0.6, 0., 0.999); int k = int(n * (kind == 0 ? 5. : 4.));
  joint = false; tone = 999.;
  p += (vec2(gnoise(p, 0.7), gnoise(p + 23., 0.7)) - 0.5) * 0.11; // the courses wander a few centimetres: laid by hand, not ruled
  if (kind == 0 && k == 1) return herringbone(p, id, joint);
  if ((kind == 0 && k == 3) || (kind == 1 && k == 0)) return bond(p, 0.62, 0.6, 0.5, id, joint);
  if (kind == 1 && k == 2) return basket(p, id, joint);
  return strewn(p, id, tone);
}
vec3 rosette(vec2 d) { // painted as on LBA's squares: rings of coloured stones, petals, a violet heart
  float r = length(d), s = atan(d.y, d.x) / 0.19635;
  vec3 c = r < 0.8 ? CREAM : r < 1.02 ? PINKD : r < 1.06 ? GREY : r < 1.26 ? CREAM : GREY;
  for (int k = 0; k < 8; k++) { float a = float(k) * 0.785; vec2 e = (vec2(d.x * cos(a) + d.y * sin(a), d.y * cos(a) - d.x * sin(a)) - vec2(0.42, 0.)) / vec2(0.3, 0.12); if (dot(e, e) < 1.) c = k % 2 == 1 ? PINK : GOLD; }
  if (r < 0.22) c = r < 0.1 ? CREAM : VIOLET;
  if (r > 1.06 && abs(s - round(s)) * 0.19635 * r < 0.016) c = mix(c, vec3(60., 50., 45.), 0.55); // the joints between the outer ring's stones
  return c;
}
vec3 groundColour(vec2 p) {
  float fw = max(fwidth(p.x), fwidth(p.y)), fine = 1. - smoothstep(0.02, 0.06, fw), mid = 1. - smoothstep(0.06, 0.2, fw); // what a pixel covers fades out, not to shimmer far off
  vec2 t = (p - kindBox.xy) * kindBox.zw + (vec2(gnoise(p, 1.1), gnoise(p + 37., 1.1)) - 0.5) * 2.4; ivec2 size = textureSize(kinds, 0); // warped by ±1.2 texels: the kinds' edges wander organically instead of stepping texel by texel
  vec2 b0 = floor(t - 0.5), f = t - 0.5 - b0; int ks[4]; float ws[4] = float[4]((1. - f.x) * (1. - f.y), f.x * (1. - f.y), (1. - f.x) * f.y, f.x * f.y); // the kind whose four nearest texels weigh most: edges along smooth curves, not the texels' stairs (user 02/12)
  for (int q = 0; q < 4; q++) ks[q] = int(texelFetch(kinds, clamp(ivec2(b0) + ivec2(q & 1, q >> 1), ivec2(0), size - 1), 0).a * 255. + 0.5);
  int kind = ks[0]; float most = -1.;
  for (int q = 0; q < 4; q++) { float w = 0.; for (int r = 0; r < 4; r++) w += ks[r] == ks[q] ? ws[r] : 0.; if (w > most) { most = w; kind = ks[q]; } }
  vec3 c = texture(kinds, t / vec2(size)).rgb * 255.; // the kinds' colours, blended at their edges
  float v = (ghash(int(floor(p.x * 48.)), int(floor(p.y * 48.))) - 0.5) * 8. * fine + (gnoise(p, 0.6) - 0.5) * 14.;
  if (kind == 3) { // earth: olive patches with a darker rim, tan bare spots, pebbles and clods
    float n = gnoise(p, 1.7) + (gnoise(p, 0.35) - 0.5) * 0.2;
    c = n > 0.6 ? (n < 0.63 ? RIM : GRASS) : n < 0.24 ? TAN : c;
    ivec2 q = ivec2(floor(p / 0.5)); vec2 d = p - (vec2(q) + 0.2 + vec2(ghash(q.x, q.y + 21), ghash(q.x + 22, q.y)) * 0.6) * 0.5;
    if (ghash(q.x, q.y + 20) < 0.8 && length(d) < (0.03 + ghash(q.x + 23, q.y) * 0.06) * (0.88 + 0.12 * sin(5. * atan(d.y, d.x) + ghash(q.x, q.y + 24) * 6.))) c = ghash(q.x + 25, q.y) < 0.7 ? CLOD : GRIT;
  } else if (kind == 8 || kind == 20) { // sand: big flat polygons in several tones, dune stripes painted flat in salmon over them, each a zigzag, by patches; the soft dunes: striped all over, thicker
    const float g = 4.5; ivec2 q = ivec2(floor(p / g)), m = q; float d1 = 99.;
    for (int i = -1; i <= 1; i++) for (int j = -1; j <= 1; j++) { ivec2 e = q + ivec2(i, j); float d = distance(p, (vec2(e) + 0.1 + vec2(ghash(e.x, e.y + 70), ghash(e.x + 71, e.y)) * 0.8) * g); if (d < d1) { d1 = d; m = e; } }
    float t = ghash(m.x + 72, m.y); c = t < 0.3 ? SAND0 : t < 0.55 ? c : t < 0.85 ? SAND1 : SAND2;
    vec2 r = mat2(0.87, 0.5, -0.5, 0.87) * p; float u = r.x + abs(fract(r.y / 1.6) - 0.5) * 1.1 + gnoise(p, 9.) * 5., s = fract(u / 2.8);
    float on = kind == 20 ? 1.6 : smoothstep(0.38, 0.5, gnoise(p, 6.));
    if (s < 0.13 * on) c = s < 0.035 * on ? SALMOND : SALMON;
  } else if (kind == 9 || kind == 18) { // dirt: brown, cracked into plates, dust in the hollows; the countryside's flagstones: pale wide plates, grass in the joints
    if (kind == 9) c = mix(c, DUST, smoothstep(0.55, 0.8, gnoise(p, 2.3)) * 0.7);
    float g = kind == 9 ? 0.8 : 1.1; ivec2 q = ivec2(floor(p / g)); float d1 = 9., d2 = 9.; // the plates: cells round jittered points, cracked where two are nearly as near
    for (int i = -1; i <= 1; i++) for (int j = -1; j <= 1; j++) { ivec2 e = q + ivec2(i, j); float d = distance(p, (vec2(e) + 0.15 + vec2(ghash(e.x, e.y + 60), ghash(e.x + 61, e.y)) * 0.7) * g); if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) d2 = d; }
    if (kind == 18) { if (d2 - d1 < 0.09) c = TURF; v *= 0.5; } else if (d2 - d1 < 0.045) c = mix(c, CRACK, 0.35 + 0.65 * fine);
  } else if (kind == 11 || kind == 12 || kind == 19) { // snow: wide soft facets in pale blues, each a soft mound; the pack ice: smaller plates, cracked between them; the deep powder: wider, puffier mounds, bluer hollows
    float g = kind == 11 ? 3.2 : kind == 19 ? 4.2 : 2.6, d1 = 99., d2 = 99.; ivec2 q = ivec2(floor(p / g)), m = q;
    for (int i = -1; i <= 1; i++) for (int j = -1; j <= 1; j++) { ivec2 e = q + ivec2(i, j); float d = distance(p, (vec2(e) + 0.1 + vec2(ghash(e.x, e.y + 80), ghash(e.x + 81, e.y)) * 0.8) * g); if (d < d1) { d2 = d1; d1 = d; m = e; } else if (d < d2) d2 = d; }
    float t = ghash(m.x + 82, m.y);
    if (kind != 12) { c = t < 0.35 ? SNOW0 : t < 0.7 ? c : SNOW1; c = mix(c, SNOWD, smoothstep(0.15, 0.75, d1 / g) * (kind == 19 ? 0.55 : 0.3)); v *= 0.35; }
    else { c = t < 0.3 ? ICE0 : t < 0.65 ? c : ICE1; if (d2 - d1 < 0.05) c = mix(c, ICEC, 0.4 + 0.6 * fine); v *= 0.5; }
  } else if (kind == 13) { // frozen earth: brown, darker hollows, white chips of snow strewn over it
    c = mix(c, MUDD, smoothstep(0.5, 0.8, gnoise(p, 1.9)) * 0.6);
    ivec2 q = ivec2(floor(p / 0.6)); vec2 d = p - (vec2(q) + 0.2 + vec2(ghash(q.x, q.y + 90), ghash(q.x + 91, q.y)) * 0.6) * 0.6; float a = ghash(q.x + 92, q.y) * 6.283;
    d = mat2(cos(a), sin(a), -sin(a), cos(a)) * d;
    if (ghash(q.x, q.y + 93) < 0.3 && abs(d.x) + abs(d.y) * 1.6 < 0.06 + ghash(q.x + 94, q.y) * 0.1) c = CHIP;
  } else if (kind == 15 || kind == 17) { // the mountain's grass: wide flat facets in yellows, olive moss by patches with a darker rim, pale shards strewn; the countryside's meadow: the same in greens, clover for the moss, yellow petals for the shards
    const float g = 2.8; float d1 = 99.; ivec2 q = ivec2(floor(p / g)), m = q;
    for (int i = -1; i <= 1; i++) for (int j = -1; j <= 1; j++) { ivec2 e = q + ivec2(i, j); float d = distance(p, (vec2(e) + 0.1 + vec2(ghash(e.x, e.y + 100), ghash(e.x + 101, e.y)) * 0.8) * g); if (d < d1) { d1 = d; m = e; } }
    float t = ghash(m.x + 102, m.y), n = gnoise(p, 2.1) + (gnoise(p, 0.4) - 0.5) * 0.2;
    bool green = kind == 17;
    c = t < 0.3 ? (green ? LEAF0 : GOLD0) : t < 0.7 ? c : (green ? LEAF1 : GOLD1); // the old patterns, in the muted olives (user, 2026-11-30: « le sol aussi complexe qu'avant mais avec les mêmes couleurs qu'après »)
    if (n > 0.64) c = n < 0.67 ? (green ? CLOVERD : MOSSD) : (green ? CLOVER : MOSS);
    ivec2 r = ivec2(floor(p / 0.7)); vec2 d = p - (vec2(r) + 0.2 + vec2(ghash(r.x, r.y + 103), ghash(r.x + 104, r.y)) * 0.6) * 0.7; float a = ghash(r.x + 105, r.y) * 6.283;
    d = mat2(cos(a), sin(a), -sin(a), cos(a)) * d;
    if (ghash(r.x, r.y + 106) < 0.22 && abs(d.x) * 0.5 + abs(d.y) * 2. < 0.07 + ghash(r.x + 107, r.y) * 0.08) c = green ? PETAL : SHARD;
    v *= 0.6;
  } else if (kind == 14) { v *= 0.4; // the pink trail: flat, as painted
  } else if (kind < 3 || kind == 10 || kind == 16) { // the paved kinds, the desert's track and the mountain's path: bare with flat stones strewn
    int id; bool joint; float tone;
    if (lay(p, kind, id, joint, tone)) {
      float r = ghash(id & 0x7fffffff, 5);
      if (r < 0.06) c = r < 0.02 ? ODD0 : r < 0.04 ? ODD1 : ODD2;
      v += joint ? -30. * fine : (tone == 999. ? (r - 0.5) * 26. : tone) * mid; // soft joints: warm, not drawn in ink
    }
    for (int k = 0; k < nRosettes; k++) if (distance(p, rosettes[k]) < 1.3) { c = rosette(p - rosettes[k]); v = 0.; }
  }
  return clamp(c + v, 0., 255.) / 255.;
}
vec3 gLinear(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }
`;
export const groundMaterial = (kind, x0, z0, x1, z1, ppm = 4) => {
  const w = Math.round((x1 - x0) * ppm), h = Math.round((z1 - z0) * ppm), data = new Uint8Array(w * h * 4), names = [], at = new Uint8Array(w * h);
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const k = kind(x0 + (i + 0.5) / ppm, z0 + (j + 0.5) / ppm); let n = names.indexOf(k); if (n < 0) n = names.push(k) - 1; at[j * w + i] = n; }
  const R = Math.round(1.25 * ppm), W1 = w + 1, sat = names.map((_, n) => { // the kinds' edges rounded (user 02/12, all smooth): each texel takes the kind most found within 1.25 m, so the cells' stairs turn to curves
    const t = new Int32Array(W1 * (h + 1));
    for (let j = 0; j < h; j++) for (let i = 0, row = 0; i < w; i++) { row += at[j * w + i] === n; t[(j + 1) * W1 + i + 1] = t[j * W1 + i + 1] + row; }
    return t;
  });
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
    const a = Math.max(i - R, 0), b = Math.min(i + R + 1, w), c = Math.max(j - R, 0), d = Math.min(j + R + 1, h);
    let best = at[j * w + i], most = -1;
    for (let n = 0; n < names.length; n++) { const t = sat[n], v = t[d * W1 + b] - t[c * W1 + b] - t[d * W1 + a] + t[c * W1 + a]; if (v > most || (v === most && n === at[j * w + i])) { most = v; best = n; } } // a tie keeps its own
    const k = names[best];
    data.set([...rgb(GROUND[k]), SOILS.indexOf(k)], (j * w + i) * 4);
  }
  const kinds = new THREE.DataTexture(data, w, h);
  kinds.magFilter = kinds.minFilter = THREE.LinearFilter;
  kinds.needsUpdate = true;
  const rosettes = [];
  for (let n = 0; n < 400 && rosettes.length < 3; n++) { // a few rosettes, on paving wide enough around them
    const x = x0 + 2 + hash(n, 31) * (x1 - x0 - 4), z = z0 + 2 + hash(n, 32) * (z1 - z0 - 4), k = kind(x, z);
    if ((k !== "pave" && k !== "market") || rosettes.some((r) => Math.hypot(x - r.x, z - r.y) < 8)) continue;
    if (Array.from({ length: 12 }, (_, a) => kind(x + Math.cos(a * 0.52) * 1.6, z + Math.sin(a * 0.52) * 1.6)).some((q) => q !== k)) continue;
    rosettes.push(new THREE.Vector2(x, z));
  }
  const m = paint(0xffffff, { flatShading: false });
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { kinds: { value: kinds }, kindBox: { value: new THREE.Vector4(x0, z0, ppm, ppm) }, nRosettes: { value: rosettes.length }, rosettes: { value: [0, 1, 2].map((k) => rosettes[k] ?? new THREE.Vector2()) } });
    s.vertexShader = "varying vec3 vGW;\n" + s.vertexShader.replace("#include <project_vertex>", "#include <project_vertex>\n  vGW = (modelMatrix * vec4(transformed, 1.0)).xyz;");
    s.fragmentShader = GROUND_GLSL + s.fragmentShader.replace("#include <map_fragment>", "#include <map_fragment>\n  diffuseColor.rgb *= gLinear(groundColour(vGW.xz));");
  };
  m.customProgramCacheKey = () => "ground";
  m.userData.sol = { kinds, data, w, h, x0, z0, ppm };
  return m;
};
// a ground's kinds repainted where f(x, z, kind index) names another kind, the others as built; only within r of (cx, cz); f null: all as built (cine.js: the winners' soil spreads over the town)
export const repeindre = (m, f, cx = 0, cz = 0, r = Infinity) => {
  const s = m?.userData.sol; if (!s) return;
  const { data, w, h, x0, z0, ppm } = s, d0 = (s.data0 ??= data.slice()), cache = {};
  const i0 = Math.max(0, Math.floor((cx - r - x0) * ppm)), i1 = Math.min(w, Math.ceil((cx + r - x0) * ppm)), j0 = Math.max(0, Math.floor((cz - r - z0) * ppm)), j1 = Math.min(h, Math.ceil((cz + r - z0) * ppm));
  for (let j = j0; j < j1; j++) for (let i = i0; i < i1; i++) {
    const o = (j * w + i) * 4, k = f?.(x0 + (i + 0.5) / ppm, z0 + (j + 0.5) / ppm, d0[o + 3]);
    if (k) data.set((cache[k] ??= [...rgb(GROUND[k]), SOILS.indexOf(k)]), o); else data.set(d0.subarray(o, o + 4), o);
  }
  s.kinds.needsUpdate = true;
};

// ---- kerbs: marching squares over the edge of `inside`, blurred first so the line curves; one short stone per segment
export const kerbs = (stones, inside, x0, z0, x1, z1, colour = PINK, step = 0.25) => {
  const nx = Math.ceil((x1 - x0) / step) + 1, nz = Math.ceil((z1 - z0) / step) + 1;
  let f = new Float32Array(nx * nz);
  for (let j = 0; j < nz; j++) for (let i = 0; i < nx; i++) f[j * nx + i] = inside(x0 + i * step, z0 + j * step) ? 1 : 0;
  for (let pass = 0; pass < 2; pass++) {
    const b = new Float32Array(f.length);
    for (let j = 0; j < nz; j++) for (let i = 0; i < nx; i++) {
      let s = 0, n = 0;
      for (let dj = -1; dj <= 1; dj++) for (let di = -1; di <= 1; di++) { const a = i + di, c = j + dj; if (a >= 0 && c >= 0 && a < nx && c < nz) { s += f[c * nx + a]; n++; } }
      b[j * nx + i] = s / n;
    }
    f = b;
  }
  const v = (i, j) => f[j * nx + i], cross = (a, b) => (0.5 - a) / (b - a);
  for (let j = 0; j < nz - 1; j++) for (let i = 0; i < nx - 1; i++) {
    const [a, b, c, d] = [v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1)], pts = [];
    if ((a < 0.5) !== (b < 0.5)) pts.push([i + cross(a, b), j]);
    if ((b < 0.5) !== (c < 0.5)) pts.push([i + 1, j + cross(b, c)]);
    if ((c < 0.5) !== (d < 0.5)) pts.push([i + 1 - cross(c, d), j + 1]);
    if ((d < 0.5) !== (a < 0.5)) pts.push([i, j + 1 - cross(d, a)]);
    for (let k = 0; k + 1 < pts.length; k += 2) {
      const [p, q] = [pts[k], pts[k + 1]].map(([u, w]) => [x0 + u * step, z0 + w * step]), len = Math.hypot(q[0] - p[0], q[1] - p[1]);
      stones.push([place((p[0] + q[0]) / 2, 0.04, (p[1] + q[1]) / 2, len + 0.08, 0.17, 0.24, Math.atan2(-(q[1] - p[1]), q[0] - p[0])), colour]);
    }
  }
};

// irregular stones along a segment: a quay's coping, a parapet, a house's plinth
export const edging = (stones, [ax, az], [bx, bz], { y = 0, h = 0.4, w = 0.4, out = [0, 0], colour = STONE, seed = 0 } = {}) => {
  const len = Math.hypot(bx - ax, bz - az), ry = Math.atan2(-(bz - az), bx - ax);
  for (let t = 0, k = 0; t < len - 0.05; k++) {
    const l = Math.min(len - t, 0.5 + hash(seed, k) * 0.6), f = (t + l / 2) / len, hh = h * (0.85 + hash(k, seed) * 0.3);
    stones.push([place(ax + (bx - ax) * f + out[0], y + hh / 2, az + (bz - az) * f + out[1], l - 0.04, hh, w * (0.9 + hash(k + 9, seed) * 0.2), ry + (hash(seed + 3, k) - 0.5) * 0.06), shade(colour, (hash(k, seed + 5) - 0.5) * 0.16)]);
    t += l;
  }
};

// a rope fence along segments [[ax, az], [bx, bz]]: wooden posts about every 2.4 m, a rope sagging between them; a post shared by two segments is set once
export const fence = (scene, props, segments, y = 0) => {
  const ropes = [], posts = new Set();
  for (const [[ax, az], [bx, bz]] of segments) {
    const n = Math.max(1, Math.round(Math.hypot(bx - ax, bz - az) / 2.4)), f = (k) => (k % n ? k / n + (hash(Math.round(ax * 10) + k, Math.round(bz * 10) + 11) - 0.5) * 0.45 / n : k / n), at = (t) => [ax + (bx - ax) * t, az + (bz - az) * t]; // posts set by hand: unevenly spaced
    const tall = ([x, z]) => 0.85 + hash(Math.round(x * 10), Math.round(z * 10) + 7) * 0.3; // each post its own height, the rope tied at its top
    for (let k = 0; k <= n; k++) {
      const [x, z] = at(f(k)), key = `${x.toFixed(2)},${z.toFixed(2)}`;
      if (!posts.has(key)) { posts.add(key); props.push(["post", x, y, z, tall([x, z]), hash(posts.size, 4) * 6.283]); }
    }
    for (let k = 0; k < n; k++) {
      const [p, q] = [at(f(k)), at(f(k + 1))], sag = 0.08 + hash(ax + k, bz) * 0.16, yp = y + 0.92 * tall(p), yq = y + 0.92 * tall(q); // the control point sits 2 × sag down, so the middle hangs sag down
      ropes.push(solid(new THREE.TubeGeometry(new THREE.QuadraticBezierCurve3(new THREE.Vector3(p[0], yp, p[1]), new THREE.Vector3((p[0] + q[0]) / 2, (yp + yq) / 2 - 2 * sag, (p[1] + q[1]) / 2), new THREE.Vector3(q[0], yq, q[1])), 8, 0.04, 4)));
    }
  }
  if (!ropes.length) return;
  const mesh = new THREE.Mesh(mergeGeometries(ropes), paint("#C8B080"));
  mesh.castShadow = true;
  scene.add(mesh);
};

// props spread by a density per kind of ground: rules = { earth: { tuft: 0.2, tree: [0.004, 2] } }, the 2 a clearance in metres
export const scatter = (props, kind, rules, x0, z0, x1, z1, step = 0.5) => {
  for (let z = z0; z < z1; z += step) for (let x = x0; x < x1; x += step) {
    const i = Math.round(x / step), j = Math.round(z / step), px = x + hash(i, j) * step, pz = z + hash(j, i) * step, k = kind(px, pz), r = rules[k];
    if (!r) continue;
    let acc = 0;
    const h = hash(i + 7, j * 3);
    for (const [name, rule] of Object.entries(r)) {
      const [p, clear = 0] = [rule].flat();
      if (h >= (acc += p)) continue;
      if (clear && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => kind(px + a * clear, pz + b * clear) !== k)) break;
      props.push([name, px, 0, pz, 0.7 + hash(i, j + 5) * 0.6, hash(i + 3, j) * 6.283]);
      break;
    }
  }
};

// the side stairs: earth steps edged with timber down a storey over 6 m from a terrace's edge, irregular stones along their sides, two blocks at their foot;
// at both ends of each edge and halfway to the road, on flat ground clear of anything built, landing on the same lower ground: the road's flight is not the only way up
// flat: the cells a stair may stand on; top: a cell's height; returns clear(x, z), false on a stair, and the stones to draw at their own height
export const climbs = (parts, box, flat, top, { earth, wood }) => {
  const mine = new Set(box), level = (c, h) => mine.has(c) && flat(c) && Math.abs(top(c) - h) < 0.01, along = (c) => (c.zone === "desert" || c.zone === "montagne" ? c.z : c.x); // along its edges: the road runs on x = 0 north and south, on z = 0 east and west
  const busy = [...parts.solids, ...parts.keep], free = (c) => !busy.some((b) => c.x > b.x0 - 2 && c.x < b.x1 + 2 && c.z > b.z0 - 2 && c.z < b.z1 + 2), ends = [], boxes = [], props = [];
  for (const u of box) if (flat(u)) for (const [a, b] of DIRS) {
    const y = top(u) - STOREY, run = [1, 2, 3, 4].map((k) => at(u.i + a * k, u.j + b * k)), side = [[-b, a], [b, -a]];
    if (run.every((c) => level(c, y) && side.every(([p, q]) => level(at(c.i + p, c.j + q), y))) && side.every(([p, q]) => level(at(u.i + p, u.j + q), top(u))) && [u, ...run].every(free)) ends.push({ u, a, b, y, run });
  }
  for (const h of new Set(ends.map((e) => top(e.u)))) {
    const e = ends.filter((n) => top(n.u) === h), xs = e.map((n) => along(n.u)), lo = Math.min(...xs), hi = Math.max(...xs);
    const picks = [];
    for (const x of [lo, lo / 2, hi / 2, hi]) { const n = e.reduce((m, o) => (Math.abs(along(o.u) - x) < Math.abs(along(m.u) - x) ? o : m)); if (!picks.some((p) => Math.hypot(p.u.x - n.u.x, p.u.z - n.u.z) < 16)) picks.push(n); } // two stairs side by side are one too many
    for (const { u, a, b, y, run } of picks) {
      const n = 8, d = 6 / n, w = 1.9, ex = u.x + a, ez = u.z + b, on = (s, t) => [ex + a * s - b * t, ez + b * s + a * t]; // s down the stair from its head, t across
      for (let k = 0; k < n; k++) {
        const yk = y + ((k + 1) * STOREY) / n, far = 6 - k * d, [mx, mz] = on(far - d / 2, 0), [lx, lz] = on(far - 0.1, 0);
        parts.blocks.push([place(mx, (y + yk) / 2 + 0.02, mz, a ? d + 0.02 : w, yk - y + 0.04, a ? w : d + 0.02), shade(earth, (hash(k, u.i + u.j) - 0.5) * 0.14)]);
        parts.blocks.push([place(lx, yk - 0.06, lz, a ? 0.2 : w + 0.1, 0.22, a ? w + 0.1 : 0.2, (hash(k, u.j) - 0.5) * 0.08), shade(wood, (hash(u.i, k) - 0.5) * 0.16)]); // the timber holding the step's earth
        parts.solids.push({ x0: Math.min(ex, ex + a * far) - (a ? 0 : 1), z0: Math.min(ez, ez + b * far) - (b ? 0 : 1), x1: Math.max(ex, ex + a * far) + (a ? 0 : 1), z1: Math.max(ez, ez + b * far) + (b ? 0 : 1), y: yk }); // each step runs on under the higher ones
        const t = (k % 2 ? 1 : -1) * (w / 2 - 0.25), [sx, sz] = on(far - d / 2 + (hash(k, u.i) - 0.5) * 0.3, t);
        props.push(["rock", sx, yk - 0.2, sz, 0.55 + hash(k, u.j) * 0.35, hash(u.i, k) * 6.28]);
      }
      for (const t of [-1.6, 1.6]) { const [bx, bz] = on(6.4, t); props.push(["boulder", bx, y, bz, 0.55 + hash(u.i, t + 3) * 0.2, hash(u.j, t + 3) * 6.28]); }
      const f = run[3];
      boxes.push({ x0: Math.min(u.x, f.x + a) - 2, z0: Math.min(u.z, f.z + b) - 2, x1: Math.max(u.x, f.x + a) + 2, z1: Math.max(u.z, f.z + b) + 2 });
    }
  }
  return { clear: (x, z) => !boxes.some((b) => x > b.x0 && x < b.x1 && z > b.z0 && z < b.z1), props };
};

// ---- prop families: parts of one colour, each merged into one geometry and drawn by instancing; the outside of a wall prop is its -z
const glyphs = (odd) => [0, 1, 2, 3].flatMap((f) => { // the obelisk's carvings on face f: six rows of a disc, a diamond, a bar, an eye, gold and teal by turns; a frieze of three dots at the foot and under the collar
  const face = (y) => (0.4 - (0.14 * (y - 0.4)) / 3) * Math.SQRT1_2 + 0.012, on = (g, x, y) => g.translate(x, y, face(y)).rotateY((f * Math.PI) / 2);
  const rows = [0.85, 1.12, 1.39, 1.66, 1.93, 2.2].map((y, k) => [y, k + f]).filter(([, n]) => n % 2 === odd).map(([y, n]) => on([C(0.06, 0.06, 0.03, 8).rotateX(Math.PI / 2), B(0.12, 0.12, 0.03, 0.02).rotateZ(Math.PI / 4), B(0.2, 0.045, 0.03, 0.02), B(0.17, 0.075, 0.03, 0.04)][n % 4], 0, y));
  const dots = [[0.7, 1], [3.08, 0]].filter(([, k]) => k === odd).flatMap(([y]) => [-0.1, 0, 0.1].map((x) => on(C(0.028, 0.028, 0.03, 6).rotateX(Math.PI / 2), x, y)));
  return [...rows, ...dots];
});
const part = (colour, pieces, extra) => ({ colour, extra, geometry: extra?.map ? pieces[0] : mergeGeometries(pieces.map(solid)) }); // a textured part is one piece and keeps its uv
const C = (rt, rb, h, s = 8) => new THREE.CylinderGeometry(rt, rb, h, s);
const B = (w, h, d) => new RoundedBoxGeometry(w, h, d, 2, Math.min(w, h, d) * 0.25); // every edge rounded, a quarter of the thinnest side (user, 2026-11-30: « plus arrondi, pas Lego »); the old 4th argument, a bevel in fractions, is ignored
const ball = (r, d = 0) => new THREE.IcosahedronGeometry(r, d);
const limb = (a, b, r0, r1 = r0 * 0.4) => { const d = new THREE.Vector3(b[0] - a[0], b[1] - a[1], b[2] - a[2]), l = d.length(); return C(r1, r0, l, 7).translate(0, l / 2, 0).applyQuaternion(new THREE.Quaternion().setFromUnitVectors(UP, d.normalize())).translate(...a); }; // a stick from a to b, r0 thick at a
const chain = (pts, r0, r1) => pts.slice(1).map((b, k) => limb(pts[k], b, r0 + ((r1 - r0) * k) / (pts.length - 1), r0 + ((r1 - r0) * (k + 1)) / (pts.length - 1))); // sticks end to end, thinning
const lathe = (pts, s) => new THREE.LatheGeometry(pts.map(([x, y]) => new THREE.Vector2(x, y)), s);
const smooth = (g) => { g = mergeVertices(solid(g), 1e-3); g.computeVertexNormals(); return g; }; // one normal a corner: shaded round, not in facets
const pleats = (r, h, seed) => { // a tier: a cone drooping at its rim, its radius waving round it in nine folds, closed underneath
  const g = lathe([[0, 0.2], [r * 0.95, -0.05], [r, 0.05], [r * 0.6, h * 0.45], [r * 0.2, h * 0.85], [0, h]], 27), p = g.attributes.position;
  for (let k = 0; k < p.count; k++) { const x = p.getX(k), z = p.getZ(k), f = 1 + 0.13 * Math.cos(Math.atan2(z, x) * 9 + seed) * Math.min(1, Math.hypot(x, z) / r); p.setX(k, x * f); p.setZ(k, z * f); }
  return g;
};
// the smooth vegetation (user 02/12: « attaques les arbres en mode lisse, la végétation au sens large »): volumes melted from signed distances (lisse.js), coloured in their vertices, the whole plant one draw; thin sticks and blades keep their pieces, shaded round
const soft = (layers, h, most = 900, extra) => ({ colour: "#FFFFFF", extra: { vertexColors: true, flatShading: false, ...extra }, geometry: lisse.bake(layers, h, most) });
const sleek = (colour, pieces, extra) => { let g = mergeGeometries(pieces.map(solid)); g.deleteAttribute("normal"); g = mergeVertices(g, 1e-4); g.computeVertexNormals(); return { colour, extra: { flatShading: false, ...extra }, geometry: g }; };
const blobs = (list, c, k) => list.map(([x, y, z, r, sy = 1, sz = 1]) => ({ d: lisse.ell([x, y, z], [r, r * sy, r * sz]), c, k })); // a crown, a bush: balls melted together
const lobes = (c, r, n, lr, col, seed, k = 0.12) => [{ d: lisse.ell(c, r), c: col }, ...Array.from({ length: n }, (_, i) => { const a = i * 2.4 + hash(i, seed) * 0.8, v = 0.15 + 0.7 * ((i + 0.5) / n), y = c[1] + r[1] * (1.6 * v - 0.75), w = Math.sqrt(Math.max(0, 1 - ((y - c[1]) / r[1]) ** 2)), s = lr * (0.8 + 0.4 * hash(i, seed + 1)); return { d: lisse.ball([c[0] + Math.cos(a) * r[0] * w * 0.85, y, c[2] + Math.sin(a) * r[2] * w * 0.85], s), c: shade(col, i % 2 ? -0.1 : 0.06), k }; })]; // a crown: a core, lobes round its skin from bottom to top, one shade darker by turns
const sun = (y, c, fade) => ({ d: (x, yy) => y - yy, c, paint: true, fade }); // a crown's top paler, from y up over fade metres
const flowers = (at, c, r) => at.map((p) => ({ d: lisse.ball(p, r), c, k: r * 0.3 }));
const cut = (f, x) => Object.assign((px, py, pz) => Math.max(f(px, py, pz), Math.abs(px) - x), { box: f.box }); // a log's ends cut flat at ±x
// a palm's trunk: n ringed segments 0.72 long, each fat at its foot (rb, narrowing by 8 mm a segment), bending by bend a segment and drifting by drift·k² in x
const ringed = (n, c, rb, rt, bend, drift) => Array.from({ length: n }, (_, k) => { const u = [Math.sin(bend * k) * 0.36, Math.cos(bend * k) * 0.36], m = [drift * k * k, 0.36 + k * 0.66]; return { d: lisse.cone([m[0] - u[0], m[1] - u[1], 0], [m[0] + u[0], m[1] + u[1], 0], rb - k * 0.008, rt - k * 0.008), c, k: 0.02 }; });
const BLOOM = Array.from({ length: 7 }, (_, k) => { const a = k * 0.9 + hash(k, 110) * 0.5, r = 0.7 + hash(k, 111) * 0.6; return [[Math.cos(a) * r * 0.55, 2.9 + hash(k, 112) * 0.5, Math.sin(a) * r * 0.55], [Math.cos(a) * r, 3.4 + hash(k, 113) * 0.7, Math.sin(a) * r]]; }); // the bulb tree's branches: an elbow, a tip
// the cottage's shapes: its plan rounded at the corners; its walls leaning in and bulging; its thatch's outer face across its depth, drooping past the walls; the thatch's profile, 0.6 thick, rounded at its eaves; the gable filling under it
const roundRect = (w, d, r) => { const x = w / 2, y = d / 2, s = new THREE.Shape(); s.moveTo(-x + r, -y); s.lineTo(x - r, -y); s.quadraticCurveTo(x, -y, x, -y + r); s.lineTo(x, y - r); s.quadraticCurveTo(x, y, x - r, y); s.lineTo(-x + r, y); s.quadraticCurveTo(-x, y, -x, y - r); s.lineTo(-x, -y + r); s.quadraticCurveTo(-x, -y, -x + r, -y); return s; };
const swell = (t) => 1 - 0.05 * t + 0.03 * Math.sin(Math.PI * t);
const bulge = (g, h) => { const p = g.attributes.position; for (let k = 0; k < p.count; k++) { const s = swell(p.getY(k) / h); p.setX(k, p.getX(k) * s); p.setZ(k, p.getZ(k) * s); } g.computeVertexNormals(); return g; };
const THATCH = (u) => 3.5 + 3.4 * (1 - Math.pow(Math.abs(u) / 3.4, 1.3));
const thatch = () => {
  const s = new THREE.Shape(), us = Array.from({ length: 17 }, (_, k) => -3.4 + k * 0.425);
  s.moveTo(-3.4, THATCH(-3.4)); us.slice(1).forEach((u) => s.lineTo(u, THATCH(u)));
  s.quadraticCurveTo(3.7, 3.1, 3.3, THATCH(3.3) - 0.6); [...us.slice(1, -1).reverse(), -3.3].forEach((u) => s.lineTo(u, THATCH(u) - 0.6));
  s.quadraticCurveTo(-3.7, 3.1, -3.4, THATCH(-3.4));
  return s;
};
const gable = (w, len) => new THREE.ExtrudeGeometry(new THREE.Shape([[-w / 2, 4.2], [w / 2, 4.2], ...Array.from({ length: 9 }, (_, k) => w / 2 - (k * w) / 8).map((u) => [u, THATCH(u) - 0.65])].map(([x, y]) => new THREE.Vector2(x, y))), { depth: len, bevelEnabled: false }).translate(0, 0, -len / 2).rotateY(Math.PI / 2);
const PROPS = {
  lamp: [
    part(VIOLET, [C(0.05, 0.08, 3.4, 6).translate(0, 1.9, 0), C(0.16, 0.22, 0.35, 6).translate(0, 0.17, 0), C(0.12, 0.05, 0.16, 6).translate(0, 3.66, 0)]),
    part(CREAM, [new THREE.SphereGeometry(0.2, 8, 6).scale(1, 1.45, 1).translate(0, 4, 0)], { emissive: "#FFE6B0", emissiveIntensity: 0.45 }),
  ],
  bench: [part(VIOLET, [B(1.8, 0.1, 0.46).translate(0, 0.46, 0), B(1.8, 0.36, 0.08).rotateX(-0.2).translate(0, 0.8, 0.24), B(0.12, 0.46, 0.42).translate(-0.7, 0.23, 0), B(0.12, 0.46, 0.42).translate(0.7, 0.23, 0)])],
  barrel: [
    part(WOOD, [C(0.3, 0.26, 0.75, 10).translate(0, 0.375, 0)]),
    part("#3E2A1E", [C(0.31, 0.3, 0.06, 10).translate(0, 0.18, 0), C(0.31, 0.31, 0.06, 10).translate(0, 0.6, 0)]),
    soft([...blobs([[0, 0.98, 0, 0.42, 0.85], [0.18, 1.12, 0.12, 0.22], [-0.2, 1.08, -0.1, 0.22]], "#5E7A2E", 0.1), ...flowers([0, 1.3, 2.5, 3.8, 5].map((a, k) => [Math.cos(a) * 0.4, 1.02 + (k % 2) * 0.16, Math.sin(a) * 0.4]), PINK, 0.07)], 0.05, 500),
  ],
  rock: [part("#8A8274", [rough(new THREE.DodecahedronGeometry(0.5), 0.3, 5).scale(1, 0.6, 0.8).translate(0, 0.12, 0)])],
  slab: [part("#E4D8C0", [B(0.55, 0.07, 0.4, 0.2).translate(0, 0.02, 0)])], // a pale flat stone a little proud of the paving
  pebble: [part("#4A3A2E", [rough(new THREE.TetrahedronGeometry(0.08), 0.05, 6).translate(0, 0.02, 0)])],
  bush: [soft([...lobes([0, 0.25, 0], [0.45, 0.35, 0.45], 6, 0.24, OLIVE, 7, 0.08), sun(0.4, shade(OLIVE, 0.25), 0.5)], 0.05, 450)],
  shrub: [soft([...lobes([0, 1.05, 0], [0.62, 0.95, 0.62], 9, 0.36, "#55662A", 8), sun(1.5, "#7A8A3A", 0.9)], 0.07, 700)], // as high as a man: something to hide behind
  tuft: [sleek("#7A8A36", [0, 2.1, 4.2].map((a) => C(0, 0.035, 0.38, 3).translate(0, 0.19, 0).rotateZ(0.3).rotateY(a)))],
  tree: [soft([ // the goblet tree: a thin trunk flaring into a tall crown, lumpy, paler on top
    ...[[[0, 0, 0], [0, 0.5, 0], 0.2, 0.12], [[0, 0.5, 0], [0, 1.6, 0.03], 0.12, 0.1], [[0, 1.6, 0.03], [0, 2.6, 0], 0.1, 0.17]].map(([a, b, r0, r1]) => ({ d: lisse.cone(a, b, r0, r1), c: "#5A3E2A", k: 0.06, fine: 0.05 })),
    ...lobes([0, 3.95, 0], [0.75, 1.35, 0.75], 11, 0.42, "#6E7A2E", 9), sun(4.6, "#8A9640", 1.2),
  ], 0.1, 900)],
  pine: [ // after the user's reference (2026-11-30): four drooping tiers, each folded in nine pleats and shaded smooth
    sleek("#5A3E2A", [C(0.1, 0.15, 1.4, 9).translate(0, 0.7, 0)]),
    { colour: "#4A6E3E", extra: { flatShading: false }, geometry: smooth(mergeGeometries([0, 1, 2, 3].map((k) => pleats(1.3 - k * 0.26, 1.15, k * 0.7).translate(0, 1.1 + k * 0.78, 0)))) },
  ],
  agave: [sleek("#4E8A72", Array.from({ length: 9 }, (_, k) => C(0, 0.09, 1.4 + hash(k, 2) * 0.9, 4).scale(1, 1, 0.4).translate(0, 0.8, 0).rotateX(0.2 + hash(k, 3) * 0.5).rotateY(k * 2.4)))],
  sign: [ // dark posts with pointed tops, the painted board facing -z
    part("#4A2E1E", [-0.62, 0.62].flatMap((x) => [B(0.12, 1.7, 0.12).translate(x, 0.85, 0), C(0, 0.09, 0.22, 4).translate(x, 1.81, 0)]).concat(B(1.36, 0.82, 0.07, 0.03).translate(0, 1.25, 0))),
    part("#FFFFFF", [new THREE.PlaneGeometry(1.2, 0.68).rotateY(Math.PI).translate(0, 1.25, -0.04)], { map: signTexture, flatShading: false }),
  ],
  post: [part("#6A4A30", [rough(B(0.13, 1.1, 0.13, 0.03), 0.03, 12).translate(0, 0.55, 0), C(0.03, 0.08, 0.12, 5).translate(0, 1.14, 0)])],
  gatework: [ // a portcullis gate's trim, the same at every gate (its stone is the territory's): along x the road, across z; pillars at z ±3.45
    part(VIOLET, [-3.45, 3.45].flatMap((z) => [B(0.08, 2.4, 0.5, 0.02).translate(-0.77, 3.4, z), B(0.08, 2.4, 0.5, 0.02).translate(0.77, 3.4, z), C(0.22, 0.5, 0.3, 4).rotateY(Math.PI / 4).translate(0, 7.55, z), C(0, 0.24, 0.6, 4).rotateY(Math.PI / 4).translate(0, 8.0, z)])
      .concat([-0.64, 0.64].map((x) => new THREE.TorusGeometry(0.5, 0.08, 6, 16).rotateY(Math.PI / 2).translate(x, 7.75, 0)))), // panels on the pillars' faces, stepped finials, the emblem's ring
    part("#E0B050", [-3.45, 3.45].flatMap((z) => [-0.82, 0.82].flatMap((x) => [B(0.05, 0.36, 0.36, 0.02).rotateX(Math.PI / 4).translate(x, 3.4, z), C(0.08, 0.08, 0.05, 8).rotateZ(Math.PI / 2).translate(x, 2.55, z), C(0.08, 0.08, 0.05, 8).rotateZ(Math.PI / 2).translate(x, 4.25, z)])).concat([-3.45, 3.45].map((z) => ball(0.18, 1).translate(0, 8.4, z)))
      .concat([-0.62, 0.62].map((x) => C(0.4, 0.4, 0.06, 16).rotateZ(Math.PI / 2).translate(x, 7.75, 0)), [-0.72, 0.72].flatMap((x) => [-2.4, -1.6, -0.8, 0, 0.8, 1.6, 2.4].map((z, k) => { const q = 0.11 + hash(k, x > 0 ? 301 : 302) * 0.07; return B(0.04, q, q, 0.02).rotateX(Math.PI / 4 + (hash(k, 303) - 0.5) * 0.5).translate(x, 6.8 + (hash(k, 304) - 0.5) * 0.06, z + (hash(k, 305) - 0.5) * 0.25); })))), // lozenges and studs on the panels, gold balls on the finials, the disc's emblem, studs along the lintel
  ],
  step: [part("#D8D2C4", [rough(C(1, 1, 0.14, 14), 0.03, 11).scale(1.5, 1, 1.15).translate(0, 0.07, 0)])], // the pale doorstep a mat lies on
  log: [soft([ // a fallen trunk, its cut end pale, moss along its top
    { d: cut(lisse.cone([-1.2, 0.22, 0], [1.2, 0.22, 0], 0.24, 0.28), 1.2), c: "#6A4A30" }, { d: (x) => 1.18 - x, c: "#B08A5A", paint: true, fade: 0.03 },
    ...blobs([[-0.6, 0.42, 0, 0.42, 0.3, 0.6], [0.15, 0.45, 0.03, 0.4, 0.3, 0.6], [0.7, 0.42, -0.02, 0.3, 0.3, 0.6]], "#5E7A2E", 0.1),
  ], 0.04, 900)],
  dome: [part(CREAM, [new THREE.SphereGeometry(0.36, 8, 4, 0, Math.PI * 2, 0, Math.PI / 2), C(0.02, 0.05, 0.3, 5).translate(0, 0.45, 0)])],
  table: [part("#4A2E1E", [C(0.07, 0.1, 0.72, 6).translate(0, 0.36, 0), C(0.32, 0.36, 0.06, 8).translate(0, 0.03, 0)]), part("#E8DCC0", [C(0.6, 0.56, 0.08, 10).translate(0, 0.76, 0)])],
  stool: [part(WOOD, [C(0.2, 0.18, 0.08, 8).translate(0, 0.46, 0), ...[0, 2.1, 4.2].map((a) => C(0.03, 0.04, 0.44, 4).translate(Math.cos(a) * 0.12, 0.22, Math.sin(a) * 0.12))])],
  pot: [ // a terracotta urn, a flowering bush in it
    part("#C8643C", [lathe([[0, 0], [0.16, 0], [0.26, 0.22], [0.2, 0.44], [0.25, 0.5], [0.2, 0.5]], 9)]),
    soft([...blobs([[0, 0.62, 0, 0.26, 0.8], [0.12, 0.72, 0.08, 0.15], [-0.1, 0.74, -0.06, 0.14]], "#5E7A2E", 0.08), ...flowers([0, 2, 4].map((a) => [Math.cos(a) * 0.25, 0.7, Math.sin(a) * 0.25]), PINK, 0.055)], 0.035, 400),
  ],
  mast: [part(CREAM, [C(0.05, 0.08, 4.2, 6).translate(0, 2.1, 0)]), part(VIOLET, [B(0.7, 0.4, 0.03, 0.01).translate(0.37, 3.85, 0)])],
  fronds: [ // the roofs' tall blade plants, green and teal leaves in turn
    sleek("#7A9A3A", [0, 2, 4].map((k) => C(0, 0.11, 1.6 + hash(k, 31) * 0.8, 4).scale(1, 1, 0.3).translate(0, 0.9, 0).rotateX(0.15 + hash(k, 32) * 0.35).rotateY(k * 1.05))),
    sleek("#4E9A8A", [1, 3, 5].map((k) => C(0, 0.11, 1.3 + hash(k, 31) * 0.8, 4).scale(1, 1, 0.3).translate(0, 0.75, 0).rotateX(0.2 + hash(k, 32) * 0.35).rotateY(k * 1.05))),
    sleek(OLIVE, [ball(0.32, 1).scale(1, 0.6, 1)]),
  ],
  fungus: [soft([{ d: lisse.cone([0, 0, 0], [0, 1.1, 0], 0.09, 0.06), c: "#C8D8E0" }, ...[0, 1, 2].map((k) => ({ d: lisse.cup([k % 2 ? 0.12 : -0.08, 0.29 + k * 0.32, 0], 0.12, 0.38 - k * 0.07, 0.34 - k * 0.07, 0.04), c: "#7EC8E0", k: 0.02 }))], 0.025, 900)], // pale blue caps stacked up a stalk, as on LBA's roofs
  broom: [part("#B08A5A", [C(0.025, 0.025, 1.4, 5).translate(0, 0.95, 0).rotateX(-0.25)]), part("#D8B860", [C(0.04, 0.16, 0.4, 6).translate(0, 0.2, 0).rotateX(-0.25)])],
  cart: [ // a broken cart, its bed down on one side, a wheel lying apart
    part(WOOD, [B(1.6, 0.1, 1.0).rotateZ(0.25).translate(0, 0.45, 0), B(1.6, 0.3, 0.08).rotateZ(0.25).translate(0, 0.6, 0.5), B(0.08, 0.1, 1.6).rotateY(0.3).translate(1.3, 0.15, 0.2)]),
    part("#5A3E2A", [C(0.42, 0.42, 0.08, 9).rotateX(Math.PI / 2).translate(-0.3, 0.42, 0.56), C(0.42, 0.42, 0.08, 9).translate(0.9, 0.04, -0.9)]),
  ],
  sill: [part(WOOD, [B(1.0, 0.08, 0.2, 0.03)])],
  arch: [ // the arched sign over a door, with its coloured shapes
    part(CREAM, [new THREE.TorusGeometry(0.72, 0.13, 4, 10, Math.PI).scale(1, 1, 0.6)]),
    part(PINK, [B(0.22, 0.22, 0.1).rotateZ(0.6).translate(-0.5, 0.5, -0.09)]),
    part(TEAL, [B(0.26, 0.14, 0.1).translate(0, 0.72, -0.09)]),
    part(VIOLET, [B(0.2, 0.2, 0.1).rotateZ(0.3).translate(0.5, 0.5, -0.09)]),
  ],
  brow: [part(CREAM, [new THREE.TorusGeometry(0.5, 0.09, 4, 10, Math.PI).scale(1, 1, 0.6)])], // the stone arch over a window
  ring: [part(CREAM, [new THREE.TorusGeometry(0.5, 0.09, 4, 14).scale(1, 1, 0.6)])], // round an oculus
  planter: [ // a window box, greens and flowers over its edge
    part(WOOD, [B(1, 0.2, 0.26, 0.04).translate(0, 0.1, 0)]),
    soft([...blobs([-0.3, 0, 0.3].map((x) => [x, 0.25, 0, 0.2, 0.67, 0.75]), "#5E7A2E", 0.06), ...flowers([-0.36, -0.12, 0.14, 0.38].map((x, k) => [x, 0.3 + (k % 2) * 0.05, -0.15]), PINK, 0.05)], 0.035, 450),
  ],
  ivy: [sleek("#3E5A2A", [ball(0.17).scale(1, 0.85, 0.35)])], // ivy leaves, flat against the wall: two greens
  ivy2: [sleek("#5A7A30", [ball(0.15).scale(1, 0.85, 0.35)])],
  mat: [part("#FFFFFF", [new THREE.PlaneGeometry(1.5, 1.05).rotateX(-Math.PI / 2)], { map: matTexture, alphaTest: 0.5, flatShading: false })],
  // the desert's
  palm: [ // a ringed trunk curving up, a crown of drooping fronds in two greens, coconuts
    soft([...ringed(7, "#A07850", 0.17, 0.12, 0.07, 0.035), ...[0, 2.1, 4.2].map((a) => ({ d: lisse.ball([1.3 + Math.cos(a) * 0.2, 4.45, Math.sin(a) * 0.2], 0.13), c: "#5A3E2A", k: 0.03 }))], 0.05, 900),
    ...[0, 1].map((g) => sleek(g ? "#4E8A3A" : "#7AA03A", Array.from({ length: 4 }, (_, k) => k * 2 + g).map((k) => mergeGeometries([C(0.15, 0.24, 1.3, 4).rotateZ(-Math.PI / 2).scale(1, 0.2, 1).rotateZ(0.35).translate(0.6, 0.2, 0), C(0, 0.15, 1.3, 4).rotateZ(-Math.PI / 2).scale(1, 0.2, 1).rotateZ(-0.6).translate(1.75, 0.02, 0)].map(solid)).rotateY(k * 0.785 + hash(k, 50) * 0.4).translate(1.3, 4.6, 0)))),
  ],
  sandbag: [part("#B0A060", [[-0.75, 0], [0, 0], [0.75, 0], [-0.38, 1], [0.38, 1], [0, 2]].map(([x, r], k) => rough(B(0.72, 0.3, 0.46, 0.3), 0.05, 30 + k).translate(x, 0.15 + r * 0.27, 0)))], // a low wall of khaki bags, the outside its -z
  obelisk: [ // violet, on a plinth of two steps, golden collars, six rows of glyphs and two friezes inlaid on its four faces in gold and teal, a golden tip
    part("#584266", [B(1.3, 0.22, 1.3).translate(0, 0.11, 0), B(1.0, 0.2, 1.0).translate(0, 0.3, 0)]),
    part("#6A5078", [C(0.26, 0.4, 3, 4).rotateY(Math.PI / 4).translate(0, 1.9, 0)]),
    part("#E0B050", [C(0, 0.3, 0.55, 4).rotateY(Math.PI / 4).translate(0, 3.67, 0), ...[0.55, 2.3, 3.32].map((y) => { const r = 0.4 - (0.14 * (y - 0.4)) / 3 + 0.03; return C(r, r, 0.08, 4).rotateY(Math.PI / 4).translate(0, y, 0); }),
      ...glyphs(0)]),
    part("#3A8A88", glyphs(1)),
  ],
  boulder: [part("#9A9488", [rough(ball(0.6, 1), 0.12, 33).scale(1, 0.8, 0.92).translate(0, 0.4, 0)])], // a grey rock, rounded as on LBA's red cliffs
  // the dead and the ruined: dead trees and palms, fallen branches, dead shrubs, pink slabs, rubble, pebbles, violet stone trees, old mines, a cactus, a roof's clay dome
  deadtree: [ // a tall bare trunk tapering to a splintered tip, broken branches jutting out, brown going violet
    soft([{ d: lisse.cup([0, -0.05, 0], 0.75, 0.62, 0.34, 0.1), c: "#7A5A4E" }, ...lisse.chain([[0, 0, 0], [0.1, 1.6, 0.05], [0.05, 3.2, -0.1], [0.3, 4.8, 0], [0.4, 6.4, 0.1]], 0.4, 0.1).map((d) => ({ d, c: "#7A5A4E", k: 0.15 })),
      ...[0, 2.1, 4.2].map((a) => ({ d: lisse.cone([0.4, 6.3, 0.1], [0.4 + Math.cos(a) * 0.14, 6.9 + hash(a, 1) * 0.4, 0.1 + Math.sin(a) * 0.14], 0.07, 0.012), c: "#7A5A4E", k: 0.03, fine: 0.025 }))], 0.06, 900),
    sleek("#6E5468", Array.from({ length: 6 }, (_, k) => {
      const y = 2.3 + k * 0.7, a = k * 2.4, l = 2.3 - k * 0.25, rise = 0.25 + hash(k, 67) * 0.7, b = [y * 0.05, y, 0], e = [b[0] + Math.cos(a) * l, y + l * rise, Math.sin(a) * l], m = b.map((v, i) => v + (e[i] - v) * 0.55);
      return [limb(b, e, 0.12 - k * 0.012, 0.015), limb(m, [m[0] + Math.cos(a + 0.9) * 0.7, m[1] + 0.45, m[2] + Math.sin(a + 0.9) * 0.7], 0.045, 0.01)];
    }).flat()),
  ],
  deadpalm: [ // the palm dead: a grey trunk, its crown dried brown, the fronds hanging down along it
    soft(ringed(6, "#8C7660", 0.17, 0.12, 0.07, 0.035), 0.04, 800),
    ...[0, 1].map((g) => sleek(g ? "#7A5A36" : "#A88450", [0, 1, 2].map((k) => k * 2 + g).map((k) => mergeGeometries([C(0.13, 0.2, 1.3, 4).rotateZ(-Math.PI / 2).scale(1, 0.2, 1).rotateZ(-0.7).translate(0.5, -0.42, 0), C(0, 0.13, 1.3, 4).rotateZ(-Math.PI / 2).scale(1, 0.2, 1).rotateZ(-1.3).translate(1.17, -1.46, 0)].map(solid)).rotateY(k * 1.05 + hash(k, 51) * 0.5).translate(0.9, 4.05, 0)))),
  ],
  stump: [soft([...ringed(3, "#8C7660", 0.18, 0.15, 0.06, 0.03), ...[0, 2.1, 4.2].map((a) => ({ d: lisse.cone([0.12 + Math.cos(a) * 0.07, 2.0, Math.sin(a) * 0.07], [0.12 + Math.cos(a) * 0.05, 2.5 - hash(a, 2) * 0.2, Math.sin(a) * 0.05], 0.06, 0.012), c: "#8C7660", k: 0.04 }))], 0.03, 700)], // a palm broken off, its top splintered
  branch: [sleek("#5E4448", [limb([-1.2, 0.08, 0], [1.1, 0.12, 0.2], 0.09, 0.03), limb([0.1, 0.1, 0.08], [0.9, 0.15, 0.8], 0.04, 0.01), limb([-0.5, 0.09, 0], [-0.2, 0.5, -0.4], 0.04, 0.01)])], // a dead branch fallen on the ground
  twig: [sleek("#6A4A3A", Array.from({ length: 7 }, (_, k) => { const a = k * 0.9 + hash(k, 52), t = 0.25 + hash(k, 53) * 0.3, l = 0.5 + hash(k, 54) * 0.3, b = [Math.cos(a) * t * l, l, Math.sin(a) * t * l]; return chain([[0, 0, 0], b, [b[0] * 1.8 + Math.cos(a + 1) * 0.15, l * 1.9, b[2] * 1.8 + Math.sin(a + 1) * 0.15]], 0.035, 0.008); }).flat())], // a dead shrub: bare sticks zigzagging up
  slab: [part("#B88A80", [rough(B(1.9, 0.32, 1.3, 0.05), 0.08, 34).rotateZ(0.08).translate(0, 0.12, 0), rough(B(1.2, 0.28, 0.9, 0.05), 0.07, 35).rotateY(0.5).rotateX(-0.12).translate(0.6, 0.36, 0.3), rough(B(0.9, 0.24, 0.7, 0.05), 0.06, 36).rotateY(-0.4).translate(-0.9, 0.08, 0.6)])], // flat angular rocks, pink-mauve
  rubble: [part("#E6D4B4", Array.from({ length: 6 }, (_, k) => rough(B(0.35 + hash(k, 55) * 0.4, 0.2 + hash(k, 56) * 0.2, 0.3 + hash(k, 57) * 0.3, 0.04), 0.05, 37 + k).rotateY(k * 1.3).rotateZ((hash(k, 58) - 0.5) * 0.6).translate((hash(k, 59) - 0.5) * 1.1, 0.1 + (k > 3 ? 0.2 : 0), (hash(k, 60) - 0.5) * 1.1)))], // fallen pale blocks in a heap
  whites: [part("#ECE8DE", Array.from({ length: 6 }, (_, k) => rough(new THREE.DodecahedronGeometry(0.07 + hash(k, 61) * 0.08), 0.03, 40 + k).scale(1, 0.7, 1).translate((hash(k, 62) - 0.5) * 0.8, 0.04, (hash(k, 63) - 0.5) * 0.8)))], // a cluster of white pebbles
  hexes: [part("#5C5856", Array.from({ length: 4 }, (_, k) => C(0.11 + hash(k, 64) * 0.06, 0.13 + hash(k, 64) * 0.06, 0.1, 6).translate((hash(k, 65) - 0.5) * 0.9, 0.04, (hash(k, 66) - 0.5) * 0.9)))], // dark grey hexagonal stones on the dirt
  mushroom: [soft([ // a violet stone tree: a twisted brown stalk under a cap, pink beneath
    ...lisse.chain([[0, 0, 0], [0.3, 0.8, 0.1], [-0.05, 1.6, 0.25], [0.25, 2.4, -0.05], [0.05, 3.1, 0]], 0.26, 0.16).map((d) => ({ d, c: "#7A5440", k: 0.12 })),
    { d: lisse.ell([0.05, 3.15, 0], [1.32, 0.38, 1.32]), c: "#C88CC0", k: 0.12 }, { d: lisse.ell([0.05, 3.5, 0], [1.5, 0.6, 1.5]), c: "#8A5CA8", k: 0.1 },
  ], 0.08, 1100)],
  mine: [part("#4A4C50", [ball(0.38, 1).translate(0, 0.22, 0), ...[[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, -1], [0.7, 0.7, 0], [-0.7, 0.7, 0], [0, 0.7, 0.7], [0, 0.7, -0.7]].map(([x, y, z]) => limb([x * 0.3, 0.22 + y * 0.3, z * 0.3], [x * 0.55, 0.22 + y * 0.55, z * 0.55], 0.05, 0.02))])], // an old spiked naval mine, half sunk in the sand
  cactus: [soft([{ d: lisse.cone([0, -0.1, 0], [0, 2.55, 0], 0.26, 0.22), c: "#6E8E3E" }, ...[[1, 1.1, 0.9], [-1, 1.5, 0.7]].flatMap(([s, y, h]) => lisse.chain([[0, y - 0.1, 0], [s * 0.62, y, 0], [s * 0.62, y + h, 0]], 0.14, 0.13).map((d) => ({ d, c: "#6E8E3E", k: 0.1 })))], 0.045, 800)], // a saguaro
  dome: [ // a clay cistern on a roof: a round dome, a white rim, a knob
    part("#D8A878", [lathe([[0, 0], [1.2, 0], [1.25, 0.15], [1.2, 0.55], [0.95, 0.95], [0.55, 1.2], [0, 1.3]], 10)]),
    part("#F2ECE0", [new THREE.TorusGeometry(1.24, 0.12, 4, 12).rotateX(Math.PI / 2).translate(0, 0.12, 0), C(0.12, 0.16, 0.25, 6).translate(0, 1.38, 0)]),
  ],
  // the cold: snow-laden firs, the border's striped trees, bare shrubs, dead trees in bud, stone pillars and rocks under snow, striped boulders, a snowman; the camp's gantry, drums, crates, hut and bunker door; icicles, ice shards and slabs
  fir: [soft([ // a round fir under its snow: white tiers, a dark green fringe under each, a short trunk
    { d: lisse.cone([0, 0, 0], [0, 0.6, 0], 0.16, 0.12), c: "#5A4034" },
    ...[0, 1, 2].map((k) => ({ d: lisse.cup([0, 0.41 + k * 0.7, 0], 0.24, 1.15 - k * 0.3, 0.32, 0.06), c: "#3E5E52" })),
    ...[0, 1, 2].map((k) => ({ d: lisse.cup([0, 0.58 + k * 0.7, 0], 0.95, 1.05 - k * 0.3, 0.15, 0.12), c: "#EEF3F9", k: 0.06 })), { d: lisse.ball([0, 2.6, 0], 0.22), c: "#EEF3F9", k: 0.1 },
  ], 0.06, 1100)],
  stripetree: [soft([ // the border's: a trunk in pink and violet bands, white frosted leaves standing up out of its top
    { d: lisse.cone([0, 0, 0], [0.14, 3.36, 0], 0.21, 0.13), c: "#D08AAA" }, ...[1, 3, 5, 7].map((k) => ({ d: (x, y) => Math.abs(y - 0.21 - k * 0.42) - 0.21, c: "#5C4C8C", paint: true, fade: 0.04 })),
    ...[[0, 0], [0.5, 0.3], [-0.4, 0.5], [0.1, -0.5]].map(([x, z], k) => ({ d: lisse.cone([0.16 + x * 0.3, 3.3, z * 0.3], [0.16 + x * 0.9, 4.1 + hash(k, 72) * 0.3, z * 0.9], 0.2, 0.26), c: "#F0F3FA", k: 0.1 })),
  ], 0.05, 900)],
  bareshrub: [sleek("#D8D4E6", Array.from({ length: 4 }, (_, k) => { const a = k * 1.57 + hash(k, 73), b = [Math.cos(a) * 0.25, 0.55, Math.sin(a) * 0.25]; return [limb([0, 0, 0], b, 0.05, 0.03), limb(b, [b[0] * 2.2 + Math.cos(a + 0.8) * 0.2, 1.0, b[2] * 2.2 + Math.sin(a + 0.8) * 0.2], 0.03, 0.01), limb(b, [b[0] * 1.6 + Math.cos(a - 0.8) * 0.25, 1.1, b[2] * 1.6 + Math.sin(a - 0.8) * 0.25], 0.03, 0.01)]; }).flat())], // pale and bare, forking like a Y
  budtree: [ // a thin twisted dead tree, dark buds at the tips of its branches
    soft([...lisse.chain([[0, 0, 0], [0.12, 0.8, 0], [-0.05, 1.5, 0.08], [0.06, 2.1, 0]], 0.12, 0.06).map((d) => ({ d, c: "#9A7A4E", k: 0.05 })), ...Array.from({ length: 5 }, (_, k) => ({ d: lisse.ell([0.06 + Math.cos(k * 1.26) * 0.74, 2.6 + hash(k, 74) * 0.4, Math.sin(k * 1.26) * 0.74], [0.11, 0.165, 0.11]), c: "#4E4658" }))], 0.04, 700),
    sleek("#9A7A4E", Array.from({ length: 5 }, (_, k) => limb([0.06, 2.0, 0], [0.06 + Math.cos(k * 1.26) * 0.7, 2.5 + hash(k, 74) * 0.4, Math.sin(k * 1.26) * 0.7], 0.05, 0.015))),
  ],
  pillar: [part("#4C4A58", [rough(C(0.42, 0.5, 2.2, 5), 0.12, 75).translate(0, 1.1, 0)]), part("#F2F5FA", [rough(C(0.5, 0.46, 0.3, 5), 0.06, 76).translate(0, 2.32, 0)])], // a dark stone standing up, a cap of snow on its head
  brownrock: [part("#7A5A50", [rough(new THREE.DodecahedronGeometry(0.7), 0.25, 77).scale(1, 0.8, 0.9).translate(0, 0.4, 0)]), part("#EEF2F8", [rough(C(0.4, 0.5, 0.14, 6), 0.05, 78).translate(0, 0.95, 0)])], // brown, faceted, its top white
  stripeboulder: [part("#6A5486", [rough(ball(0.7, 1), 0.1, 79).scale(1, 0.85, 1).translate(0, 0.5, 0)]), part("#C8A07A", [-0.2, 0.15].map((y) => new THREE.TorusGeometry(0.68, 0.05, 3, 14).rotateX(Math.PI / 2).translate(0, 0.5 + y, 0)))], // a round violet boulder banded in tan
  snowman: [ // three balls of snow, a carrot nose, coal eyes and buttons, stick arms, a violet scarf; it looks to -z. Melted from signed distances and shaded round: as the 30 m landmark, the old 80-face balls showed their teeth (user 02/12: « pas lissé, très édenté »)
    soft([{ d: lisse.ball([0, 0.45, 0], 0.5), c: "#F2F5FA" }, { d: lisse.ball([0, 1.15, 0], 0.36), c: "#F2F5FA", k: 0.05 }, { d: lisse.ball([0, 1.68, 0], 0.26), c: "#F2F5FA", k: 0.04 }], 0.025, 3000),
    sleek("#E07A2A", [C(0, 0.06, 0.4, 16).rotateX(-Math.PI / 2).translate(0, 1.68, -0.42)]),
    sleek("#2A2630", [[-0.09, 1.76, -0.23], [0.09, 1.76, -0.23], [0, 1.25, -0.35], [0, 1.08, -0.36], [0, 0.6, -0.48]].map((v) => ball(0.04, 2).translate(...v))),
    sleek("#6A4A3A", [limb([0.3, 1.2, 0], [0.85, 1.55, -0.05], 0.035, 0.015), limb([-0.3, 1.2, 0], [-0.8, 1.45, 0.1], 0.035, 0.015), limb([-0.6, 1.4, 0.05], [-0.72, 1.62, 0.05], 0.02, 0.01)]),
    sleek(VIOLET, [new THREE.TorusGeometry(0.29, 0.075, 12, 40).rotateX(Math.PI / 2).translate(0, 1.45, 0), B(0.12, 0.4, 0.04, 0.02).rotateZ(0.1).rotateX(0.21).translate(0.18, 1.235, -0.34)]), // the ring sits on the neck and the tail lies on the belly: the old ring (0.27 at 1.43) and tail were half inside the middle ball (user 02/12: « mangé par le torse »)
  ],
  gantry: [part("#353A78", [ // the camp's steel gate: two lattice towers 8 m apart, a lattice beam over the road, navy blue
    ...[-4, 4].flatMap((x) => [[-0.3, -0.3], [0.3, -0.3], [0.3, 0.3], [-0.3, 0.3]].map(([a, b]) => B(0.1, 4.3, 0.1, 0.02).translate(x + a, 2.15, b))),
    ...[-4, 4].flatMap((x) => Array.from({ length: 6 }, (_, k) => [-0.3, 0.3].map((z) => limb([x - 0.3, k * 0.7, z], [x + 0.3, k * 0.7 + 0.7, z], 0.03, 0.03))).flat(2)),
    ...[3.6, 4.2].flatMap((y) => [-0.3, 0.3].map((z) => B(8.6, 0.1, 0.1, 0.02).translate(0, y, z))),
    ...Array.from({ length: 12 }, (_, k) => [-0.3, 0.3].map((z) => limb([-3.7 + k * 0.62, 3.6, z], [-3.7 + (k + 1) * 0.62, 4.2, z], 0.03, 0.03))).flat(),
  ])],
  drum: [part("#3A5AA8", [C(0.3, 0.3, 0.9, 10).translate(0, 0.45, 0)]), part("#E8ECF2", [C(0.31, 0.31, 0.12, 10).translate(0, 0.62, 0), C(0.28, 0.28, 0.03, 10).translate(0, 0.91, 0)])], // a blue oil drum, a white band, its lid frosted
  crate: [part("#4A4E6E", [B(0.9, 0.8, 0.9, 0.06).translate(0, 0.4, 0)]), part("#C8CCD8", [B(0.94, 0.1, 0.94, 0.03).translate(0, 0.72, 0), B(0.94, 0.1, 0.94, 0.03).translate(0, 0.1, 0)])], // a dark blue crate banded in grey
  domehut: [ // the camp's hut: a white drum under a dome, ribbed, a dark door to -z, an antenna
    part("#DCE0E8", [lathe([[0, 0], [1.3, 0], [1.3, 1.4], [1.15, 1.9], [0.75, 2.3], [0, 2.45]], 12)]),
    part("#9CA2B4", [...[0.5, 1.4].map((y) => new THREE.TorusGeometry(1.31, 0.05, 3, 16).rotateX(Math.PI / 2).translate(0, y, 0)), ...Array.from({ length: 6 }, (_, k) => B(0.1, 1.4, 0.06, 0.02).translate(0, 0.7, -1.32).rotateY(k * 1.047 + 0.5)), C(0.03, 0.04, 1.6, 4).translate(0.3, 3, 0), ball(0.08).translate(0.3, 3.8, 0)]),
    part("#2E3040", [B(0.8, 1.5, 0.1, 0.02).translate(0, 0.75, -1.3)]),
  ],
  hatch: [part("#5A6070", [new THREE.TorusGeometry(0.75, 0.12, 5, 14).translate(0, 0.95, 0)]), part("#3A3E4C", [C(0.72, 0.72, 0.1, 14).rotateX(Math.PI / 2).translate(0, 0.95, -0.02)]), part("#C8A040", [new THREE.TorusGeometry(0.22, 0.04, 4, 8).translate(0, 0.95, -0.12)])], // the bunker's round steel door, a wheel on it; its outside -z
  icicle: [part("#CFE6F2", [[0, 0.55], [0.2, 0.35], [-0.18, 0.28]].map(([x, h], k) => C(0.07, 0, h, 5).translate(x, -h / 2, (hash(k, 86) - 0.5) * 0.1)), { roughness: 0.3 })], // hanging from a ledge: its y the ledge's underside
  shard: [part("#E4EEF8", [[0, 0, 2.4, 0], [0.5, 0.3, 1.6, 0.3], [-0.4, 0.2, 1.3, -0.35], [0.15, -0.45, 1.1, 0.2]].map(([x, z, h, t], k) => rough(C(0.05, 0.35, h, 4), 0.08, 83 + k).rotateZ(t).rotateX(z * 0.4).translate(x, h / 2 - 0.1, z)))], // pale crystals of ice and hard snow, leaning out of the ground
  iceslab: [part("#D8EEF6", [rough(B(1.2, 0.2, 0.8, 0.04), 0.08, 87).rotateZ(0.12).translate(0, 0.08, 0), rough(B(0.7, 0.16, 0.5, 0.04), 0.06, 88).rotateY(0.7).rotateX(-0.2).translate(0.5, 0.18, 0.3)], { roughness: 0.35 })], // a broken plate of ice lying on the pack
  dry: [sleek("#C8A858", [0, 1.3, 2.5, 3.8, 5].map((a) => C(0, 0.03, 0.5, 3).translate(0, 0.25, 0).rotateZ(0.35).rotateY(a)))], // dry grass
  pad: [ // a jump pad, LBA-chunky: an octagon of pale stone on a darker footing, four studs round it, the pink disc glowing in it, a double cream chevron pointing where it throws
    part("#A89880", [rough(C(1.6, 1.75, 0.12, 8), 0.03, 141).translate(0, 0.06, 0)]),
    part("#D8CCB4", [rough(C(1.35, 1.45, 0.12, 8), 0.02, 142).translate(0, 0.16, 0), ...[0, 1, 2, 3].map((k) => rough(B(0.3, 0.3, 0.3, 0.04), 0.04, 143 + k).translate(1.45, 0.2, 0).rotateY(Math.PI / 8 + (k * Math.PI) / 2))]),
    part(PINK, [C(1.05, 1.05, 0.06, 8).translate(0, 0.23, 0)], { emissive: PINK, emissiveIntensity: 0.5 }),
    part(CREAM, [0.15, -0.35].flatMap((z) => [B(0.7, 0.05, 0.2, 0.02).rotateY(0.7).translate(-0.24, 0.27, z), B(0.7, 0.05, 0.2, 0.02).rotateY(-0.7).translate(0.24, 0.27, z)])),
  ],
  landing: [ // where a pad throws: a flat ring of the pad's stone round a pink glow, a cream chevron along the throw
    part("#D8CCB4", [rough(C(1, 1.05, 0.06, 8), 0.02, 147).translate(0, 0.03, 0)]),
    part(PINK, [C(0.6, 0.6, 0.02, 8).translate(0, 0.07, 0)], { emissive: PINK, emissiveIntensity: 0.4 }),
    part(CREAM, [B(0.5, 0.03, 0.14, 0.01).rotateY(0.7).translate(-0.17, 0.09, -0.1), B(0.5, 0.03, 0.14, 0.01).rotateY(-0.7).translate(0.17, 0.09, -0.1)]),
  ],
  well: [ // a stone well on a pale slab in a darker border, dark water, two posts, a crossbar, a rope down to a teal bucket
    part("#C8B496", [B(2.6, 0.16, 2.6, 0.04).translate(0, 0.08, 0)]),
    part("#E8DCC4", [B(2.2, 0.22, 2.2, 0.04).translate(0, 0.11, 0)]),
    part("#D8CCB4", [rough(lathe([[0.82, 0.2], [0.8, 0.6], [0.78, 0.95], [0.6, 0.95], [0.6, 0.3]], 10), 0.03, 51)]),
    part("#1E2A2E", [C(0.6, 0.6, 0.02, 10).translate(0, 0.55, 0)]),
    part(WOOD, [B(0.14, 2, 0.14, 0.03).translate(-0.95, 1.2, 0), B(0.14, 2, 0.14, 0.03).translate(0.95, 1.2, 0), C(0.06, 0.06, 2.1, 6).rotateZ(Math.PI / 2).translate(0, 2.05, 0)]),
    part("#C8B080", [C(0.015, 0.015, 0.8, 4).translate(0, 1.6, 0)]),
    part(TEAL, [C(0.16, 0.13, 0.28, 8).translate(0, 1.06, 0)]),
  ],
  // the mountain: bulb trees in blossom, glowing crystals set in the cliffs, green leaf crystals, moss, a cracked rune circle
  bulbtree: [ // a bulbous olive trunk, thin dark branches out of its neck, pink-white blossoms at their tips
    soft([{ d: lisse.ell([0, 0.72, 0], [0.8, 0.78, 0.8]), c: "#7E8E3A" }, { d: lisse.cone([0, 1.3, 0], [0, 2.95, 0], 0.42, 0.12), c: "#7E8E3A", k: 0.4 },
      ...BLOOM.flatMap(([, t], k) => blobs([[...t, 0.26], [t[0] + 0.15, t[1] - 0.08, t[2] + 0.1, 0.17]], "#F4CAD6", 0.08))], 0.06, 1600, { userData: { noAO: true } }), // noAO: its own crown and branches, seen from above, fell as dark stripes down the trunk (03/12)
    sleek("#3A3034", BLOOM.flatMap(([m, t]) => [limb([0, 2.75, 0], m, 0.07, 0.04), limb(m, t, 0.04, 0.015)]), { userData: { noAO: true } }),
  ],
  crystal: [ // a cluster of yellow crystals jutting out of a wall, its outside -z, dark specks in them
    part("#F2D24A", [[0, 0, 0.9, -0.5], [0.22, 0.12, 0.6, -0.9], [-0.2, 0.08, 0.55, -0.2], [0.05, -0.18, 0.5, -1.1]].map(([x, y, h, t]) => C(0, 0.13, h, 5).rotateX(-Math.PI / 2 + t * 0.4).translate(x, y, -h * 0.4)), { emissive: "#E8B020", emissiveIntensity: 0.7 }),
    part("#3A3020", [[0.02, 0.05, -0.35], [0.2, 0.15, -0.25], [-0.15, 0.1, -0.22]].map((v) => ball(0.03).translate(...v))),
  ],
  leafcrystal: [part("#8EA83E", [[0, 1.3, 0], [0.35, 0.9, 0.6], [-0.3, 0.8, -0.5]].map(([x, h, t], k) => new THREE.OctahedronGeometry(0.5).scale(0.5, h, 0.18).rotateZ(x * 0.6).rotateY(t + k).translate(x, h * 0.45, 0)), { emissive: "#4A6A10", emissiveIntensity: 0.3 })], // olive-green, leaf-shaped, standing up out of the grass
  foam: [part("#F4FAFA", [0, 1, 2, 3].map((k) => rough(ball(0.22 + hash(k, 130) * 0.14, 1), 0.06, 131 + k).translate((hash(k, 132) - 0.5) * 0.6, hash(k, 133) * 0.25, (hash(k, 134) - 0.5) * 0.4)))], // white foam where water breaks
  moss: [soft(blobs([0, 1, 2].map((k) => [(hash(k, 118) - 0.5) * 0.4, 0.05, (hash(k, 119) - 0.5) * 0.4, 0.18 + hash(k, 116) * 0.1, 0.5]), "#6E7A30", 0.06), 0.045, 130)], // a small olive tuft
  rune: [ // a circle of grey slabs, cracked, round a pale stone disc carved with a rune
    part("#C8C0A8", [C(1.6, 1.65, 0.12, 18).translate(0, 0.06, 0)]),
    part("#8E8A80", Array.from({ length: 9 }, (_, k) => rough(B(1.05, 0.22, 0.5, 0.04), 0.05, 120 + k).translate(0, 0.1, -2.05).rotateY(k * 0.698 + hash(k, 129) * 0.12))),
    part("#5A5650", [B(1.8, 0.02, 0.1, 0.005).translate(0, 0.13, 0), B(0.1, 0.02, 1.2, 0.005).translate(0, 0.13, 0.25), B(0.8, 0.02, 0.09, 0.005).rotateY(0.8).translate(-0.4, 0.13, -0.5), B(0.7, 0.02, 0.05, 0.005).rotateY(-0.5).translate(0.9, 0.13, 0.7)]),
  ],
  // the countryside: clods, flowers, birches, pink boulders, standing stones, thatched cottages, a vegetable patch, the sea's stacks
  clod: [0, 1].map((top) => part(top ? "#A08058" : "#6A4A32", [[0, 0, 0.34, 0.75, 0], [0.42, 0.12, 0.24, 0.5, 0.15], [-0.18, 0.38, 0.2, 0.36, -0.12]].map(([x, z, r, h, t], k) => // a cluster of chamfered stumps along a terrace's edge, their tops paler (user's reference, 2026-11-30)
    rough(lathe(top ? [[r * 0.94, h - 0.1], [r * 0.78, h], [0, h]] : [[0, -0.2], [r * 1.12, -0.2], [r * 1.04, 0.1], [r * 0.94, h - 0.1]], 7), 0.03, 140 + k).rotateZ(t).rotateY(k * 1.3).translate(x, 0, z)))),
  flowers: [
    sleek("#4E7A2A", [0, 1.6, 3.2, 4.6].map((a) => C(0.01, 0.015, 0.4, 3).translate(0, 0.2, 0).rotateZ(0.25).rotateY(a))),
    sleek("#F2E070", [0, 3.2].map((a) => ball(0.06, 1).translate(Math.sin(a) * 0.1, 0.4, Math.cos(a) * 0.1))),
    sleek("#E88AA8", [1.6, 4.6].map((a) => ball(0.06, 1).translate(Math.sin(a) * 0.1, 0.38, Math.cos(a) * 0.1))),
  ],
  birch: [soft([ // a white trunk marked black, a round light crown
    { d: lisse.cone([0, 0, 0], [0, 3.6, 0], 0.14, 0.08), c: "#EEEAE0", fine: 0.05 },
    ...[0.6, 1.3, 2.1, 2.7].map((y, k) => ({ d: lisse.ell([Math.cos(k * 1.9) * 0.12, y, -Math.sin(k * 1.9) * 0.12], [0.11, 0.03, 0.11]), c: "#2E2A28", paint: true, fade: 0.02, fine: 0.05 })),
    ...lobes([0, 3.85, 0], [0.8, 1.2, 0.8], 10, 0.45, "#9AB848", 142), sun(4.6, "#B4CC64", 1.2),
  ], 0.1, 900)],
  pinkrock: [part("#D89A9A", [rough(ball(0.7, 1), 0.2, 144).scale(1.2, 0.8, 1).translate(0, 0.4, 0)])],
  menhir: [part("#9A96A0", [rough(B(0.9, 3.2, 0.6, 0.15), 0.12, 145).translate(0, 1.5, 0)]), part("#B8C060", [rough(ball(0.18), 0.05, 146).scale(1, 1, 0.3).translate(0.2, 1.1, 0.3), rough(ball(0.13), 0.04, 147).scale(1, 1, 0.3).translate(-0.25, 2.2, 0.3)])], // grey, lichen on it
  menhirdown: [part("#9A96A0", [rough(B(0.9, 3.2, 0.6, 0.15), 0.12, 145).rotateX(Math.PI / 2).translate(0, 0.3, 0)])],
  cottage: [ // 6 m by 5, stone walls bulging, rounded at the corners, quoins up them, up to the eaves at 4.2; a thick thatch drooping past them, streaked, its ridge in humps; on +z an arched door on a round step, a half-moon window, ivy over the corner
    part("#C2C4BC", [bulge(rough(new THREE.ExtrudeGeometry(roundRect(5.8, 4.8, 0.7), { depth: 4.3, steps: 3, bevelEnabled: false, curveSegments: 3 }).rotateX(-Math.PI / 2), 0.1, 200), 4.3), gable(4.7, 5.4)]),
    part("#E6E2D6", [...[[1, 1], [1, -1], [-1, -1], [-1, 1]].flatMap(([sx, sz], q) => Array.from({ length: 5 }, (_, k) => { const s = swell((k + 0.5) / 5); return rough(B(k % 2 ? 0.62 : 0.86, 0.8, k % 2 ? 0.86 : 0.62, 0.12), 0.08, 201 + q * 5 + k).rotateY(sx * sz * 0.8).translate(sx * 2.68 * s, 0.43 + k * 0.86, sz * 2.18 * s); })),
      rough(new THREE.TorusGeometry(1, 0.22, 5, 12, Math.PI), 0.05, 221).scale(1, 1, 0.7).translate(1.3, 1.35, 2.5), rough(B(2.6, 0.25, 0.45), 0.05, 222).translate(1.3, 1.22, 2.5),
      rough(new THREE.TorusGeometry(0.78, 0.17, 4, 10, Math.PI), 0.04, 223).scale(1, 1, 0.8).translate(-1.4, 1.6, 2.5), ...[-0.78, 0.78].map((x) => B(0.32, 1.6, 0.32).translate(-1.4 + x, 0.8, 2.5)), B(0.36, 0.45, 0.34).translate(-1.4, 2.42, 2.52),
      rough(C(0.95, 1, 0.14, 12), 0.03, 224).scale(1.1, 1, 0.75).translate(-1.4, 0.07, 3.15)]),
    part("#9C7A3C", [rough(new THREE.ExtrudeGeometry(thatch(), { depth: 6.4, bevelEnabled: true, bevelThickness: 0.35, bevelSize: 0.12, bevelSegments: 2, curveSegments: 4 }).translate(0, 0, -3.2).rotateY(Math.PI / 2), 0.08, 225)]),
    part("#D8BE78", [-1, 1].flatMap((sz) => Array.from({ length: 9 }, (_, k) => { const x = -3 + k * 0.75 + (hash(k, sz + 230) - 0.5) * 0.3, dx = (hash(k, sz + 231) - 0.5) * 0.5; return chain([0.5, 1.5, 2.5, 3.35].map((u, j) => [x + (dx * j) / 3, THATCH(u) + 0.2, sz * u]), 0.05, 0.035); }).flat())),
    part("#7A5034", Array.from({ length: 9 }, (_, k) => rough(ball(0.58, 1), 0.12, 232 + k).scale(1, 0.75, 1.35).rotateX((hash(k, 233) - 0.5) * 0.3).translate(-3.4 + k * 0.85, THATCH(0) + 0.2, 0))),
    part("#9A9488", [rough(B(0.75, 2.4, 0.75), 0.06, 240).translate(1.6, 6.4, -1.3), rough(B(0.95, 0.2, 0.95), 0.04, 241).translate(1.6, 7.65, -1.3)]),
    part("#5A3A26", [B(1.1, 1.6, 0.14, 0.02).translate(-1.4, 0.8, 2.45), C(0.55, 0.55, 0.14, 10).rotateX(Math.PI / 2).translate(-1.4, 1.6, 2.45)]),
    part("#F4E6B4", [new THREE.CircleGeometry(1, 12, 0, Math.PI).translate(1.3, 1.35, 2.46)], { emissive: "#8A6A2A", emissiveIntensity: 0.35 }),
    part("#4A2E1E", [B(0.09, 1, 0.08, 0.02).translate(1.3, 1.85, 2.52), ...[-0.8, 0.8].map((t) => B(0.08, 1, 0.08, 0.02).translate(0, 0.5, 0).rotateZ(t).translate(1.3, 1.35, 2.52)), ...[0.5, 1.3].map((y) => B(1, 0.07, 0.04, 0.01).translate(-1.4, y, 2.53))]),
    soft([...blobs([[2.5, 4.9, 2.2, 0.9], [2.95, 4.2, 1.4, 0.8], [2.85, 3.3, 2.3, 0.6], [3, 2.5, 1.6, 0.55], [2, 5.5, 1.6, 0.75], [2.9, 1.6, 2.2, 0.45]].map(([x, y, z, r]) => [x, y, z, r, 0.8]), "#3E5E2A", 0.25), ...blobs([[2.7, 4.6, 2.7, 0.55], [3.1, 3.6, 0.9, 0.5], [1.6, 5, 2.6, 0.5]].map(([x, y, z, r]) => [x, y, z, r, 0.8]), "#6A8A34", 0.2)], 0.1, 1500),
  ],
  patch: [ // the vegetable patch, 5.5 m by 6: dark soil, rows of cabbages, pumpkins at one end
    part("#5A3E2A", [B(5.5, 0.12, 6, 0.04).translate(0, 0.04, 0)]),
    soft([...blobs(Array.from({ length: 16 }, (_, k) => [-1.95 + (k % 4) * 1.3, 0.22, -2.2 + Math.floor(k / 4) * 1.1, 0.32, 0.7]), "#6E9A3A", 0), ...blobs([-1.6, -0.2, 1.4].map((x) => [x, 0.24, 2.3, 0.3, 0.75]), "#E0862E", 0)], 0.1, 3500),
  ],
  seastack: [ // a pillar of violet rock out of the sea, banded brown, a cap of turf: 9 m high at scale 1
    part("#5E5274", [rough(C(1.3, 2, 6, 6), 0.3, 150).translate(0, 3, 0)]),
    part("#76604C", [rough(C(1.2, 1.35, 3, 6), 0.25, 151).translate(0, 7.5, 0)]),
    part("#7A9A3A", [rough(C(1.1, 1.3, 0.5, 6), 0.1, 152).translate(0, 9.2, 0)]),
  ],
  // the countryside's coast, pink granite as at Ploumanac'h: rounded blocks piled up, grey with lichen on top, dark where the sea wets them
  granite: [ // a tor of four blocks jutting out of the cliff, 5.5 m high at scale 1
    part("#D29A7E", [[3.4, 1.8, 2.8, 0, 0.9, 0, 0], [2.6, 1.6, 2.2, 0.3, 2.6, 0.1, 0.35], [1.8, 1.3, 1.6, -0.2, 4.05, 0.2, -0.4]].map(([w, h, d, x, y, z, r], k) => rough(B(w, h, d, 0.28), 0.14, 300 + k).rotateY(r).translate(x, y, z))),
    part("#BE8670", [rough(B(1.9, 1.2, 1.7, 0.28), 0.12, 304).rotateY(0.8).translate(1.7, 0.6, 1), rough(B(1.4, 1, 1.3, 0.28), 0.1, 305).rotateY(0.2).translate(-1.8, 0.5, -0.7)]),
    part("#B4AC9E", [rough(B(1.6, 0.5, 1.4, 0.25), 0.08, 306).rotateY(-0.4).translate(-0.2, 4.9, 0.2), rough(B(1.2, 0.4, 1, 0.25), 0.06, 307).rotateY(0.6).translate(0.5, 3.45, -0.6)]),
  ],
  boulders: [ // a heap of rounded blocks at the cliff's foot, half in the sea, their feet dark and wet: 3 m across
    part("#C88E76", [[1.3, 1, 1.1, 0, 0.7, 0], [0.9, 0.8, 0.9, 0.9, 0.5, 0.6], [0.8, 0.6, 0.7, -0.8, 0.4, 0.5]].map(([w, h, d, x, y, z], k) => rough(B(w, h, d, 0.3), 0.12, 310 + k).rotateY(k * 1.1).translate(x, y, z))),
    part("#5A4640", [[1.6, 0.6, 1.4, 0.1, 0.1, 0], [1, 0.5, 0.9, -0.6, 0.05, -0.7], [0.8, 0.5, 0.8, 1, 0.05, -0.4]].map(([w, h, d, x, y, z], k) => rough(B(w, h, d, 0.3), 0.1, 314 + k).rotateY(k * 0.7).translate(x, y, z))),
  ],
  granitestack: [ // an islet off the coast: blocks stacked into a tower, a loose one on top, 8 m out of the water at scale 1
    part("#5A4640", [rough(B(4, 1.6, 3.4, 0.25), 0.2, 320).translate(0, 0.3, 0)]),
    part("#D29A7E", [[3.2, 2.2, 2.8, 0, 2.2, 0, 0.2], [2.6, 2, 2.4, 0.2, 4.3, -0.1, -0.15], [1.6, 1.4, 1.5, 0.9, 7.2, 0.3, 0.6]].map(([w, h, d, x, y, z, r], k) => rough(B(w, h, d, 0.25), 0.16, 321 + k).rotateY(r).translate(x, y, z))),
    part("#BE8670", [rough(B(2.2, 1.6, 2, 0.25), 0.14, 325).rotateY(0.4).translate(-0.3, 5.9, 0.1)]),
    part("#B4AC9E", [rough(B(1.5, 0.4, 1.3, 0.2), 0.06, 326).rotateY(0.6).translate(0.9, 8.05, 0.3)]),
  ],
  ivyrock: [ // a pale block on the coastal heath, ivy pouring down over it: 2.6 m high
    part("#C8C2B4", [rough(B(2.4, 2.2, 1.8, 0.25), 0.14, 330).translate(0, 1.1, 0), rough(B(1.6, 1.2, 1.4, 0.25), 0.1, 331).rotateY(0.5).translate(-1.4, 0.6, 0.3)]),
    soft([...blobs([[0.3, 2.2, 0, 0.75], [0.8, 1.5, 0.6, 0.6], [-0.3, 1.2, 0.8, 0.55], [0.9, 0.5, 0.2, 0.5]].map(([x, y, z, r]) => [x, y, z, r * 1.2, 0.67, 0.83]), "#3E6A2A", 0.25), ...blobs([[-0.4, 2.1, -0.3, 0.5], [0.4, 0.9, 0.9, 0.45]].map(([x, y, z, r]) => [x, y, z, r * 1.2, 0.67, 0.83]), "#6E9A34", 0.2)], 0.08, 1200),
  ],
  rush: [ // a tuft of rushes, tall thin stems fanning out, brown seed heads at the tips
    sleek("#8A9A5A", Array.from({ length: 11 }, (_, k) => C(0.004, 0.018, 1.1 + hash(k, 340) * 0.5, 3).translate(0, 0.6, 0).rotateZ(0.1 + hash(k, 341) * 0.4).rotateY(k * 2.4))),
    sleek("#6A3E26", Array.from({ length: 5 }, (_, k) => { const h = 1.1 + hash(k, 340) * 0.5, t = 0.1 + hash(k, 341) * 0.4; return ball(0.05, 0).scale(1, 2, 1).translate(0, h, 0).rotateZ(t).rotateY(k * 2.4); })),
  ],
  bracken: [ // dry bracken, rust, its fronds arching out of the heath
    sleek("#B0602E", Array.from({ length: 6 }, (_, k) => C(0, 0.13, 0.9, 3).scale(1, 1, 0.25).translate(0, 0.45, 0).rotateZ(0.7 + hash(k, 345) * 0.3).rotateY(k * 1.05))),
    sleek("#8A4A26", Array.from({ length: 4 }, (_, k) => C(0, 0.1, 0.6, 3).scale(1, 1, 0.25).translate(0, 0.3, 0).rotateZ(0.4).rotateY(k * 1.6 + 0.5))),
  ],
};
export const thinFog = (s) => (s.vertexShader = s.vertexShader.replace("#include <fog_vertex>", "#include <fog_vertex>\n#ifdef USE_FOG\n\tvFogDepth *= 0.6;\n#endif"));
PROPS.landmark = PROPS.snowman.map((p) => ({ ...p, extra: { ...p.extra, onBeforeCompile: thinFog, userData: { noAO: true } } })); // the cold's giant snowman, seen from the town: the fog takes it as if it stood nearer
const leafy = { onBeforeCompile: thinFog }; // seen from the town, as the snowman
const LIMBS = [[-7, 30, 2], [6, 32, -3], [1, 36, 6], [-2, 34, -6], [4, 28, 5], [-5, 33, -2]].map((b, k) => { const e = [b[0] * 0.55, 20 + (b[1] - 20) * 0.35 - 1, b[2] * 0.55], a = Math.atan2(b[2], b[0]) + (k % 2 ? 0.9 : -0.9); return { s: [0, 18 + k * 0.7, 0], e, b, twig: [e[0] + Math.cos(a) * 4, e[1] + 4.5, e[2] + Math.sin(a) * 4] }; }); // the giant's limbs: from the fork, an elbow, a tip under the crown; a branch off the elbow
PROPS.giant = [soft([ // the countryside's landmark: a trunk of strands twisting round each other, 5 m thick at the foot, buttress roots flaring out, knots; forking into crooked limbs under a crown 30 m across, 44 m high at scale 1
  { d: lisse.cup([0, -0.5, 0], 23.5, 2.4, 0.5, 0.3), c: "#6A4A34" },
  ...[0, 1.6, 3.2, 4.7].flatMap((a0, q) => lisse.chain(Array.from({ length: 7 }, (_, k) => { const t = k / 6, a = a0 + t * 2.2; return [Math.cos(a) * (2.2 - t), t * 21 - 0.5, Math.sin(a) * (2.2 - t)]; }), 1.3 - q * 0.08, 0.7)).map((d) => ({ d, c: "#6A4A34", k: 0.5 })),
  ...Array.from({ length: 7 }, (_, k) => { const a = k * 0.9 + hash(k, 200) * 0.5, r = 6.5 + hash(k, 201) * 2.5, y = 4.5 + hash(k, 202) * 2.5, e = [Math.cos(a) * 3.8, 1.4, Math.sin(a) * 3.8]; return [...lisse.chain([[Math.cos(a) * 1.7, y, Math.sin(a) * 1.7], e, [Math.cos(a + 0.15) * r, -0.3, Math.sin(a + 0.15) * r]], 1.5, 0.35), lisse.cone(e, [Math.cos(a - 0.5) * r * 0.8, -0.2, Math.sin(a - 0.5) * r * 0.8], 0.6, 0.2)]; }).flat().map((d) => ({ d, c: "#6A4A34", k: 0.6 })),
  ...[[0.4, 7, 0.9], [2.5, 11, 0.8], [4.4, 15, 0.7], [1.5, 18, 0.65]].map(([a, y, r]) => ({ d: lisse.ell([Math.cos(a) * 1.9, y, Math.sin(a) * 1.9], [r, r * 1.3, r]), c: "#6A4A34", k: 0.4 })),
  ...LIMBS.flatMap(({ s, e, b, twig }) => [...lisse.chain([s, e, b], 1.4, 0.35), lisse.cone(e, twig, 0.55, 0.15)]).map((d) => ({ d, c: "#6A4A34", k: 0.5 })),
  { d: lisse.ell([0, 2.6, -2.3], [0.75, 1.45, 0.6]), c: "#2E2018", paint: true, fade: 0.25 }, // a hollow at the foot
  ...blobs([[-8, 31, 1, 8], [7, 32, -3, 8], [0, 37, 5, 8], [-2, 35, -7, 7], [5, 29, 6, 6.5], [0, 38, 0, 7]].map(([x, y, z, r]) => [x, y, z, r, 0.75]), "#4E7A2E", 2.5).map((L, k) => ({ ...L, c: shade(L.c, k % 2 ? -0.12 : 0.05), fine: 0.45 })),
  ...blobs([[-5, 37, -2, 5], [5, 38, 2, 5], [1, 41, -1, 4.5]].map(([x, y, z, r]) => [x, y, z, r, 0.8]), "#7AA040", 2).map((L) => ({ ...L, fine: 0.45 })), { ...sun(39, "#8AB048", 6), fine: 0.45 },
], 0.38, 12000, leafy)];
// the wind in the crowns: each tree leans eastward, with the clouds, and sways on its own beat, the more the higher (the trunk's foot still); worked out in the world and taken back into the instance's frame
// shortcut: the shadows stay still, the sway too small to see in them; give the crowns a customDepthMaterial if it ever shows
const sway = (s) => {
  s.uniforms.windTime = wind;
  s.vertexShader = "uniform float windTime;\n" + s.vertexShader.replace("#include <project_vertex>", `{
  mat3 im = mat3(instanceMatrix); vec3 b = instanceMatrix[3].xyz; float h = max(0., (im * transformed).y - 0.8), p = b.x * 0.13 + b.z * 0.09;
  vec3 d = vec3(0.6 + sin(windTime * 1.3 + p) + 0.4 * sin(windTime * 3.1 + p * 1.7), 0., 0.5 * sin(windTime * 1.1 + p * 1.3)) * h * h * 0.005;
  transformed += transpose(im) * d / dot(im[0], im[0]);
}
#include <project_vertex>`);
};
for (const k of ["tree", "pine", "shrub", "birch", "bulbtree", "palm"]) PROPS[k] = PROPS[k].map((p) => ({ ...p, extra: { ...p.extra, onBeforeCompile: sway } }));
// leaves fallen on the ground, stirred by the gusts that sweep eastward: now and then a leaf is caught, flies up round a little eddy, spinning and tumbling, and settles back where it lay; between, an edge lifts
// list: [x, y, z, colour, seed in 0..1]
export const litter = (scene, list) => {
  const m = paint(0xffffff, { side: THREE.DoubleSide });
  m.onBeforeCompile = (s) => {
    s.uniforms.windTime = wind;
    s.vertexShader = "uniform float windTime; attribute float seed; vec3 eddy;\n" + s.vertexShader.replace("#include <begin_vertex>", `#include <begin_vertex>
  float gust = windTime * 0.2 - instanceMatrix[3].x * 0.03 + seed * 0.3, n = floor(gust); // a gust every 5 s, its front travelling east at 6.7 m/s
  float go = step(fract(sin(n * 12.9898 + seed * 78.233) * 43758.5453), 0.4) * smoothstep(0., 0.5, fract(gust)), arc = sin(go * 3.1416); // caught by 4 gusts in 10; its way round the eddy
  float r = 0.3 + seed * 0.5, a0 = seed * 40., turn = seed > 0.5 ? 1. : -1., a = a0 + go * 6.2832 * turn, tip = arc * 1.4 + 0.15 * sin(windTime * 3. + seed * 20.), spin = go * 9. * turn;
  eddy = vec3(cos(a) - cos(a0), 0., sin(a) - sin(a0)) * r + vec3(0., arc * (0.2 + seed * 0.3), 0.);
  transformed = vec3(transformed.x, transformed.y * cos(tip) - transformed.z * sin(tip), transformed.y * sin(tip) + transformed.z * cos(tip));
  transformed.xz = mat2(cos(spin), -sin(spin), sin(spin), cos(spin)) * transformed.xz;`).replace("#include <project_vertex>", `transformed += transpose(mat3(instanceMatrix)) * eddy;
#include <project_vertex>`);
  };
  m.customProgramCacheKey = () => "litter";
  const leaf = new THREE.CircleGeometry(0.07, 7).scale(1.3, 0.7, 1).rotateX(-Math.PI / 2).translate(0, 0.02, 0);
  leaf.setAttribute("seed", new THREE.InstancedBufferAttribute(new Float32Array(list.map((l) => l[4])), 1));
  const n0 = chunks.length;
  instances(scene, leaf, m, list.map(([x, y, z, col, sd]) => [place(x, y, z, 1, 1, 1, sd * 31), col]), false);
  for (const c of chunks.slice(n0)) c.userData.cat = "veg"; // the debug's perf panel
};

// ---- the houses: walls leaning inward, plaster chipped over stone, stone quoins at the corners, a tiled gable roof with an overhang
const BAY = 128, SH = 192; // one bay of one storey on the atlas, 2 m × 3 m, drawn at 2×
const KINDS = ["door", "low", "lowBlank", "high", "highBlank", "square", "lowSquare", "twin", "round", "doorSquare"];
// a house's window family: the atlas kind for a door, a low window, a blank low bay, a high window, a blank high bay
const FAMILIES = { arch: ["door", "low", "lowBlank", "high", "highBlank"], square: ["doorSquare", "lowSquare", "lowBlank", "square", "highBlank"], twin: ["door", "low", "lowBlank", "twin", "highBlank"] };
const WINDOWS = { low: [0.875, 0.66, 2.66], high: [0.81, 0.94, 2.47], square: [0.875, 1.06, 2.375], lowSquare: [0.875, 0.81, 2.53], twin: [1.06, 1.06, 2.375], round: [0.69, 1.41, 2.09] }; // as painted: width on a 2 m bay, bottom and top above the storey floor
const arch = (g, x, y, w, h) => { g.beginPath(); g.moveTo(x, y + h); g.lineTo(x, y + w / 2); g.arc(x + w / 2, y + w / 2, w / 2, Math.PI, 0); g.lineTo(x + w, y + h); g.closePath(); };
const box = (g, x, y, w, h) => { g.beginPath(); g.rect(x, y, w, h); };
const glazed = (g, x, y, w, h, k, frame, shape = arch) => { // a window in a wooden frame, a coloured shape painted on the glass
  g.fillStyle = frame; shape(g, x, y, w, h); g.fill();
  g.fillStyle = "#3E5E74"; shape(g, x + 5, y + 5, w - 10, h - 10); g.fill();
  g.fillStyle = "#6E90A6"; g.beginPath(); g.moveTo(x + 9, y + h - 10); g.lineTo(x + 9, y + 30); g.lineTo(x + Math.min(22, w - 8), y + 22); g.lineTo(x + Math.min(22, w - 8), y + h - 30); g.fill();
  g.fillStyle = frame; g.fillRect(x + w / 2 - 2, y + 8, 4, h - 10); g.fillRect(x + 5, y + h * 0.55, w - 10, 4);
  g.fillStyle = [PINK, VIOLET, "#E0B050"][k % 3]; g.beginPath(); g.moveTo(x + w * 0.62, y + h * 0.3); g.lineTo(x + w * 0.8, y + h * 0.42); g.lineTo(x + w * 0.6, y + h * 0.46); g.fill();
};
const chips = (g, stucco, seed, n) => { // plaster fallen off: the stone under it shows
  for (let k = 0; k < n; k++) {
    const cx = hash(seed, k) * BAY, cy = 10 + hash(k, seed) * (SH - 60), r = 10 + hash(seed + k, 3) * 16;
    g.save();
    g.beginPath();
    for (let a = 0; a < 7; a++) g.lineTo(cx + Math.cos(a * 0.9) * r * (0.6 + hash(k, a + seed) * 0.7), cy + Math.sin(a * 0.9) * r * (0.5 + hash(a + seed, k) * 0.6));
    g.closePath();
    g.strokeStyle = shade(stucco, 0.4); g.lineWidth = 3; g.stroke();
    g.clip();
    g.fillStyle = "#9AA4B4"; g.fillRect(cx - 2 * r, cy - 2 * r, 4 * r, 4 * r);
    g.fillStyle = "#6E7888"; g.fillRect(cx - 2 * r, cy - 2 * r, 4 * r, 4 * r);
    for (let y = cy - 2 * r, row = 0; y < cy + 2 * r; y += 9, row++) for (let x = cx - 2 * r - hash(row, seed) * 10, q = 0; x < cx + 2 * r; q++) { const sw = 11 + hash(q + seed, row) * 9; g.fillStyle = shade("#9AA4B4", (hash(row, q + seed) - 0.5) * 0.2); pebble(g, x + 1, y + 1, sw - 2, 7.5, seed * 31 + row * 7 + q); g.fill(); x += sw; }
    g.restore();
  }
};
const atlases = new Map();
const atlas = (stucco, frame) => {
  const key = stucco + frame;
  if (!atlases.has(key)) atlases.set(key, canvasTexture(KINDS.length * BAY * 2, SH * 2, (g) => {
    g.scale(2, 2);
    KINDS.forEach((kind, v) => {
      g.save();
      g.translate(v * BAY, 0);
      g.beginPath(); g.rect(0, 0, BAY, SH); g.clip();
      g.fillStyle = stucco; g.fillRect(0, 0, BAY, SH);
      for (let k = 0; k < 400; k++) { g.fillStyle = hash(k, v) < 0.5 ? "rgba(70,45,25,0.07)" : "rgba(255,250,240,0.1)"; g.fillRect(hash(k, v + 1) * BAY, hash(k, v + 2) * SH, 2 + hash(k, v + 3) * 4, 2); }
      const dirt = g.createLinearGradient(0, SH - 70, 0, SH); dirt.addColorStop(0, "rgba(70,45,25,0)"); dirt.addColorStop(1, "rgba(70,45,25,0.18)");
      g.fillStyle = dirt; g.fillRect(0, SH - 70, BAY, 70);
      chips(g, stucco, v * 17 + 3, kind.endsWith("Blank") ? 3 : 1);
      if (/^(door|low)/.test(kind)) { // the ground floor's teal plank skirt
        g.fillStyle = TEAL; g.fillRect(0, SH - 40, BAY, 40);
        g.strokeStyle = shade(TEAL, -0.35); g.lineWidth = 1.5; for (let x = 4, q = 0; x < BAY; x += 9 + hash(q, v + 40) * 5, q++) { const l = (hash(v, q + 41) - 0.5) * 2.5; g.beginPath(); g.moveTo(x, SH - 40); g.quadraticCurveTo(x + l, SH - 20, x - l * 0.5, SH); g.stroke(); }
        g.fillStyle = shade(TEAL, 0.3); g.fillRect(0, SH - 43, BAY, 4);
      }
      if (kind.startsWith("door")) {
        const shape = kind === "door" ? arch : box, top = kind === "door" ? 34 : 40;
        g.fillStyle = frame; shape(g, 30, top, 68, SH - top); g.fill();
        g.fillStyle = "#3E6E8A"; shape(g, 37, top + 7, 54, SH - top - 7); g.fill();
        g.fillStyle = "#2E5268"; for (let x = 44 + hash(v, 60) * 4, q = 0; x < 88; x += 7 + hash(q, v + 61) * 7, q++) g.fillRect(x, 56 + hash(q, v + 62) * 10, 1.5 + hash(v + q, 63), SH - 66); // boards of their own widths
        if (kind === "doorSquare") { g.fillStyle = "#6E90A6"; g.fillRect(41, 51, 46, 12); g.fillStyle = frame; g.fillRect(37, 63, 54, 4); } // a fanlight over the door
        g.fillStyle = "#E0B050"; g.fillRect(80, 120, 5, 5);
      } else if (kind === "low") glazed(g, 36, 22, 56, 128, v, frame);
      else if (kind === "high") glazed(g, 38, 34, 52, 98, v + 1, frame);
      else if (kind === "square") glazed(g, 36, 40, 56, 84, v, frame, box);
      else if (kind === "lowSquare") glazed(g, 36, 30, 56, 110, v, frame, box);
      else if (kind === "twin") { glazed(g, 30, 40, 30, 84, 1, frame); glazed(g, 68, 40, 30, 84, 2, frame); }
      else if (kind === "round") { // an oculus, its glass in four
        g.fillStyle = frame; g.beginPath(); g.arc(64, 80, 22, 0, 7); g.fill();
        g.fillStyle = "#3E5E74"; g.beginPath(); g.arc(64, 80, 17, 0, 7); g.fill();
        g.fillStyle = frame; g.fillRect(62, 63, 4, 34); g.fillRect(47, 78, 34, 4);
      } else if (kind === "highBlank") { g.fillStyle = shade(stucco, -0.3); g.beginPath(); g.arc(64, 80, 9, 0, 7); g.fill(); } // a round vent
      g.restore();
    });
  }));
  return atlases.get(key);
};
const roofs = new Map();
const roofPaint = (colour) => roofs.get(colour) ?? roofs.set(colour, paint(colour, { map: tileTexture })).get(colour);
const lerp = (a, b, t) => a + (b - a) * t;
const corners = (x0, z0, x1, z1) => [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]; // side k runs from corner k to k + 1: north, east, south, west

// stone bodies from outlines, merged into one mesh: [pts, origin, x, depth], pts [[u, v]] in metres, u along x = [dx, dz] from origin [ox, oz], v up, pushed depth metres to the right of x
const stoneBody = paint(0xffffff, { map: stoneTexture });
const carve = (scene, bodies) => {
  if (!bodies.length) return;
  const mesh = new THREE.Mesh(mergeGeometries(bodies.map(([pts, [ox, oz], [dx, dz], depth]) => {
    const g = new THREE.ExtrudeGeometry(new THREE.Shape(pts.map(([u, v]) => new THREE.Vector2(u, v))), { depth, bevelEnabled: false }), uv = g.attributes.uv.array;
    for (let k = 0; k < uv.length; k++) uv[k] /= 2; // the stone texture spans 2 m
    return g.applyMatrix4(new THREE.Matrix4().makeBasis(new THREE.Vector3(dx, 0, dz), UP, new THREE.Vector3(-dz, 0, dx)).setPosition(ox, 0, oz));
  })), stoneBody);
  mesh.castShadow = mesh.receiveShadow = true;
  scene.add(mesh);
};

// a house's frame: its height, its roof's, its lean, its walls' corners at the foot and at the top; r = { x0, z0, x1, z1 } in metres
export const frame = (r, o) => {
  const H = o.storeys * STOREY, lean = 0.14 * o.storeys * (0.8 + 0.4 * hash(o.seed, 1));
  const foot = (k) => (o.shared[k] ? 0 : 0.1), head = (k) => (o.shared[k] ? 0 : 0.1 + lean); // a shared side is a wall inside the house: it neither leans nor shows
  return { H, R: H + 0.1, lean, bot: corners(r.x0 + foot(3), r.z0 + foot(0), r.x1 - foot(1), r.z1 - foot(2)), top: corners(r.x0 + head(3), r.z0 + head(0), r.x1 - head(1), r.z1 - head(2)) };
};

// the stairs to a house's roof: from a corner or partway along a side, round the free sides, a landing at each corner; off the doors, from under the bridges, off cramped ground
// plan = { path, s0, tread, score }, its score 10 or more when no place suits them, 100 or more when they would block the way
// user 04/12: « la montée doit être cohérente » (a tread of 0.28 at least: 45° at most) and « une destination avec de l'espace » (the roof as deep as the stairs are wide, plus a step);
// a narrow stair (1.4) where the wide one (2.2) would land on a roof too short for it
export const climb = (r, o) => {
  const { R, bot } = frame(r, o), bay = 2 + hash(o.seed, 20) * 0.6, steps = Math.ceil(R / 0.27), lift = R / steps, wrap = hash(o.seed, 30) < 0.5, MIN = 0.28; // some turn a corner
  let plan = null;
  const sides = bot.map((a, k) => { const b = bot[(k + 1) % 4], len = Math.hypot(b[0] - a[0], b[1] - a[1]), dir = [(b[0] - a[0]) / len, (b[1] - a[1]) / len], n = Math.max(1, Math.round(len / bay)); return { a, len, dir, out: [dir[1], -dir[0]], n, door: o.streets[k] ? n >> 1 : -1 }; });
  const links = (o.links ?? []).map(({ k, m }) => ({ k, m, s: (m - sides[k].a[k % 2]) * sides[k].dir[k % 2] })); // s: in metres along the side
  const flight = (path, s0, tread) => { // each step: its side, where it starts along it, whether a landing comes before it
    const list = [];
    for (let i = 0, m = 0, s = s0; i < steps; i++, s += tread) {
      const turn = s + tread > sides[path[m]].len + 1e-6;
      if (turn) { m++; s = 0; }
      list.push({ i, m, k: path[m], s, turn });
    }
    return list;
  };
  for (const SW of [2.2, 1.4]) for (let k0 = 0; k0 < 4; k0++) {
    if (o.shared[k0] || (SW < 2 && plan?.score < 10)) continue; // the narrow stair only when the wide one finds no good place
    const path = [];
    for (let k = k0; path.length < 4 && !o.shared[k]; k = (k + 1) % 4) path.push(k);
    for (const s0 of new Set([0, path.length > 1 ? Math.max(0, sides[k0].len - steps * 0.15) : 0])) { // a start partway along makes the stairs turn a corner
      let tread = Math.min(0.32, (path.reduce((t, k) => t + sides[k].len, 0) - s0) / steps), bad = 0;
      while (tread >= MIN && path.reduce((t, k, m) => t + Math.floor((sides[k].len - (m ? 0 : s0)) / tread + 1e-6), 0) < steps) tread *= 0.97;
      if (tread < MIN) continue; // too steep: a ladder, not stairs
      const f = flight(path, s0, tread), end = f.at(-1).k;
      if (sides[(end + 1) % 4].len < SW + 0.3 && !o.shared[(end + 2) % 4]) continue; // the roof they lead to is shorter than they are wide
      for (const { i, k, s } of f) {
        const { len, n, door } = sides[k];
        if (Math.floor(((s + tread / 2) / len) * n) === door && (i + 1) * lift < 2.6) bad++; // a step low in front of a door blocks it
        if (links.some((l) => l.k === k && Math.abs(l.s - s) < 2)) bad++;
        const { a, dir, out } = sides[k], c = s + tread / 2; // nor stand where there is no room to pass beside it
        if (o.room && !o.room(a[0] + dir[0] * c + out[0] * (SW + 1.2), a[1] + dir[1] * c + out[1] * (SW + 1.2))) bad += 10; // weighs 100: such stairs block the way
      }
      const score = bad * 10 - tread + ((s0 > 0) !== wrap ? 3 : 0) + (SW < 2 ? 1 : 0);
      if (!plan || score < plan.score) plan = { path, s0, tread, score, SW };
    }
  }
  return { SW: plan?.SW ?? 2.2, steps, lift, sides, flight, plan };
};

// o = { storeys, stucco, roof, seed, shared: [n, e, s, w], streets: [n, e, s, w], stairs, links: [{ k, m }], room(x, z) }: a link a bridge leaving side k centred at m on that side's axis,
// room whether a point beside the stairs is still free ground to pass
// blocks get chamfered boxes [matrix, colour]; solids get what can be stood on, { x0, z0, x1, z1, y, y0 }, y0 its underside when it is not the ground; keep gets the ground the stairs need clear, their foot and their steps
export const house = (scene, r, o, { props, stones, blocks, solids, keep = [] }) => {
  const { H, R, lean, bot, top } = frame(r, o);
  const point = (k, t, y) => { const a = bot[k], b = bot[(k + 1) % 4], c = top[k], d = top[(k + 1) % 4], f = y / H; return [lerp(lerp(a[0], b[0], t), lerp(c[0], d[0], t), f), y, lerp(lerp(a[1], b[1], t), lerp(c[1], d[1], t), f)]; };
  // the façade's look, drawn once a house so no two match (the bay's width is climb's): windows, their frames' colour, surrounds, shutters, bands, pilasters, balconies, window boxes, plinth, ivy
  const look = {
    family: FAMILIES[["arch", "arch", "square", "twin"][Math.floor(hash(o.seed, 29) * 4)]],
    frame: ["#5A3A22", "#5A3A22", "#2E4E4A", "#4E3E66", "#E8DCC4"][Math.floor(hash(o.seed, 36) * 5)],
    surround: ["arch", "frame", "frame", "none"][Math.floor(hash(o.seed, 21) * 4)],
    trim: [CREAM, shade(STONE, 0.15), shade(o.stucco, -0.22)][Math.floor(hash(o.seed, 22) * 3)],
    shutters: hash(o.seed, 23) < 0.45 && [TEAL, VIOLET, OLIVE, WOOD][Math.floor(hash(o.seed, 24) * 4)],
    bands: hash(o.seed, 25) < 0.55,
    balconies: hash(o.seed, 27) < 0.45,
    boxes: hash(o.seed, 37) < 0.4,
    plinth: hash(o.seed, 28) < 0.4 ? 0.8 : 0.32,
  };
  look.pilasters = !look.shutters && hash(o.seed, 26) < 0.5; // both would crowd the bays
  look.ivy = !look.pilasters && hash(o.seed, 32) < 0.4;
  if (look.family[3] === "square") look.surround = "frame";
  if (look.family[3] === "twin") look.surround = "twin";
  const { SW, steps, lift, sides, flight, plan: best } = climb(r, o), plan = o.stairs ? best : null, gaps = [[], [], [], []], arches = hash(o.seed, 31) < 0.5; // some stairs stand on arches
  let arrival = null;
  const pos = [], uv = [];
  for (let k = 0; k < 4; k++) {
    if (o.shared[k]) continue;
    const { a, len, dir, out, n, door } = sides[k], b = bot[(k + 1) % 4], ry = Math.atan2(-dir[1], dir[0]), climbed = plan?.path.includes(k), holes = [];
    const on = (t, y, d) => { const [x, , z] = point(k, t, y); return [x + out[0] * d, z + out[1] * d]; }; // t along the side, y up, d off the leaning wall
    const strip = (y, h, d, colour, seed) => { // a band the whole side long, laid by hand in lengths of 1.2 to 2.5 m, each a little higher or lower, thicker or thinner
      for (let t0 = 0, e = 0; t0 < 1 - 1e-6; e++) {
        let t1 = Math.min(1, t0 + (1.2 + 1.3 * hash(o.seed + k + seed, e)) / len);
        if ((1 - t1) * len < 0.7) t1 = 1;
        const j = (m) => hash(o.seed * 3 + seed + e, k * 7 + m) - 0.5, yy = y + j(1) * 0.1, hh = h * (1 + j(2) * 0.35), dd = d * (1 + j(3) * 0.3);
        const [x0, , z0] = point(k, t0, yy), [x1, , z1] = point(k, t1, yy), [x, z] = on((t0 + t1) / 2, yy, dd / 2);
        blocks.push([place(x, yy, z, Math.hypot(x1 - x0, z1 - z0) + (t0 ? 0.03 : 0.08) + (t1 < 1 ? 0 : 0.05), hh, dd, ry + j(4) * 0.025), shade(colour, j(5) * 0.1)]);
        t0 = t1;
      }
    };
    for (let s = 0; s < o.storeys; s++) for (let q = 0; q < n; q++) {
      const h = hash(o.seed + k * 7 + q, s * 13 + 1), fam = look.family, kind = s ? (h < 0.1 ? "round" : h < 0.3 ? fam[4] : fam[3]) : q === door ? fam[0] : h < 0.25 ? fam[2] : fam[1], v = KINDS.indexOf(kind);
      // no two windows in line (user 02/12: « les fenêtres trop alignées … chaotiques comme tes herses »): each one shifted along, raised or lowered, widened or narrowed, a little skewed;
      // the bay's quad is cut into 3 × 3 round it so the painted window moves with it, the stucco round it stretching; the door, the ground floor's sill line and the skirt stay put
      const base = WINDOWS[kind], bay = len / n, jit = (m) => hash(o.seed + k * 7 + q * 13, s * 17 + m) - 0.5, sw = base ? 1 + jit(1) * 0.36 : 1, ww0 = base ? (base[0] * bay) / 2 : 0;
      const room = Math.max(0, bay / 2 - (ww0 * sw) / 2 - (look.shutters ? 0.5 : 0.14) - (look.pilasters ? 0.14 : 0)), dx = base ? jit(4) * 2 * Math.min(room, 0.3) : 0;
      const dlo = !base ? 0 : kind === "round" ? jit(2) * 0.4 : s ? jit(2) * 0.4 : 0, dhi = !base ? 0 : kind === "round" ? dlo : jit(3) * 0.32 - 0.1, skew = base ? jit(5) * 0.12 : 0;
      const win = base && [base[0] * sw, base[1] + dlo, base[2] + dhi], u0 = v / KINDS.length, u1 = (v + 1) / KINDS.length;
      const mu = 0.03, mv = 0.04, U = base ? [0, 0.5 - base[0] / 4 - mu, 0.5 + base[0] / 4 + mu, 1] : [0, 1], V = base ? [0, base[1] - mv, base[2] + mv, STOREY] : [0, STOREY];
      const Ut = (i, jv) => (i === 0 || i === U.length - 1 ? U[i] : 0.5 + (U[i] - 0.5) * sw + (dx + (jv === 2 ? skew : jv === 1 ? -skew / 2 : 0)) / bay), Vt = (jv) => (jv === 1 ? V[1] + dlo : jv === 2 ? V[2] + dhi : V[jv]);
      for (let i = 0; i + 1 < U.length; i++) for (let jv = 0; jv + 1 < V.length; jv++) {
        const c = [[i, jv], [i + 1, jv], [i + 1, jv + 1], [i, jv + 1]], P = c.map(([a, b]) => point(k, (q + Ut(a, b)) / n, s * STOREY + Vt(b))), T = c.map(([a, b]) => [u0 + U[a] * (u1 - u0), V[b] / STOREY]);
        pos.push(...P[0], ...P[2], ...P[1], ...P[0], ...P[3], ...P[2]); // wound to face outward
        uv.push(...T[0], ...T[2], ...T[1], ...T[0], ...T[3], ...T[2]);
      }
      const t = (q + 0.5) / n + dx / len, at = (along, y, d) => on(t + along / len, y, d);
      if (win && kind === "round") { const y = s * STOREY + 1.75 + dlo, r = (win[0] * len) / n / 4, [x, z] = at(0, y, 0.05); props.push(["ring", x, y, z, (r + 0.06) / 0.5, ry]); holes.push({ c: t * len, w: r + 0.2, lo: y - r, hi: y + r }); }
      else if (win) { // the window's relief: a surround, shutters, sometimes a balcony or a window box
        const ww = (win[0] * len) / n / 2, lo = s * STOREY + win[1], hi = s * STOREY + win[2], balcony = look.balconies && kind === fam[3] && !climbed && hash(o.seed + q, s + k * 5) < 0.5;
        const sill = () => { const [x, z] = at(0, lo - 0.06, 0.09); blocks.push([place(x, lo - 0.06, z, ww + 0.24, 0.12, 0.18, ry), look.trim]); };
        holes.push({ c: t * len, w: ww / 2 + (balcony ? 0.6 : 0.25), lo, hi });
        if (balcony) {
          const w = ww + 0.7, rail = "#4A2E1E", put = (along, y, d, sx, sy, sz, colour) => { const [x, z] = at(along, y, d); blocks.push([place(x, y, z, sx, sy, sz, ry), colour]); };
          put(0, lo - 0.1, 0.38, w, 0.12, 0.76, look.trim);
          for (const e of [-1, 1]) put(e * (w / 2 - 0.2), lo - 0.32, 0.22, 0.1, 0.32, 0.44, look.trim);
          const bj = (m) => hash(o.seed + q * 3 + k, s * 31 + m) - 0.5, top = (e) => lo + 0.46 + bj(1) * 0.06 * e; // the rail not quite level, the posts uneven
          for (const e of [-1, bj(2) * 0.6, 1]) put(e * (w / 2 - 0.04), (lo + top(e)) / 2 - 0.02, 0.72, 0.05 + Math.abs(bj(3 + e)) * 0.04, top(e) - lo, 0.06, rail);
          for (const e of [-1, 1]) put(e * (w / 2 - 0.04), top(e), 0.38, 0.06, 0.06, 0.7, rail);
          put(0, lo + 0.46, 0.72, w, 0.07, 0.07, rail);
        }
        if (look.surround === "frame") { if (!balcony) sill(); const [x, z] = at(0, hi + 0.12, 0.08); blocks.push([place(x, hi + 0.12, z, ww + 0.36, 0.24, 0.16, ry), look.trim]); }
        else if (look.surround === "arch" || (look.surround === "twin" && kind !== "twin")) { if (!balcony) sill(); const [x, z] = at(0, hi - ww / 2, 0.05); props.push(["brow", x, hi - ww / 2, z, (ww / 2 + 0.04) / 0.5, ry]); }
        else if (look.surround === "twin") { // a brow over each of the two lights, as painted: 30 px wide, 19 px off the middle of 68
          if (!balcony) sill();
          for (const e of [-1, 1]) { const bw = (ww * 30) / 68, [x, z] = at((e * ww * 19) / 68, hi - bw / 2, 0.05); props.push(["brow", x, hi - bw / 2, z, (bw / 2 + 0.03) / 0.5, ry]); }
        } else if (kind === fam[3] && !balcony) { const [x, z] = at(0, lo, 0.08); props.push(["sill", x, lo, z, 1, ry]); }
        if (look.boxes && s && !balcony && hash(o.seed + q * 3, s + k * 11) < 0.6) { const [x, z] = at(0, lo, 0.2); props.push(["planter", x, lo, z, ww + 0.1, ry]); }
        if (look.shutters) for (const e of [-1, 1]) { // each its own width and hang; some swung open on their hinges
          const sj = (m) => hash(o.seed + q * 5 + e, s * 23 + k * 3 + m), a = sj(1) < 0.4 ? 0.3 + sj(2) * 1.1 : 0, sw2 = 0.4 * (0.85 + 0.3 * sj(3)), sy = (lo + hi) / 2 + (sj(4) - 0.5) * 0.06;
          const [x, z] = at(e * (ww / 2 + 0.06 + (sw2 / 2) * Math.cos(a)), sy, 0.04 + (sw2 / 2) * Math.sin(a));
          blocks.push([place(x, sy, z, sw2, (hi - lo - 0.1) * (0.95 + 0.07 * sj(5)), 0.06, ry + e * a), shade(look.shutters, (sj(6) - 0.5) * 0.12)]);
        }
      }
      if (kind.startsWith("door")) {
        const [x, z] = at(0, 2.05, 0.12), [bx, , bz] = point(k, t, 0), mat = [bx + out[0] * 0.62, bz + out[1] * 0.62];
        holes.push({ c: t * len, w: 0.9, lo: 0, hi: 2.8 });
        props.push(["arch", x, 2.05, z, 1, ry], ["step", bx, 0, bz, 1, ry], ["mat", mat[0], 0.155, mat[1], 0.8, ry]);
        if (h < 0.7) for (const side of [-1, 1]) props.push(["barrel", bx + dir[0] * side * 1.05 + out[0] * 0.5, 0.14, bz + dir[1] * side * 1.05 + out[1] * 0.5, 0.9, h * 9]);
        if (hash(o.seed, 5) < 0.5) props.push(["broom", bx + dir[0] * 0.75 + out[0] * 0.25, 0.14, bz + dir[1] * 0.75 + out[1] * 0.25, 1, ry]);
      }
      if (look.pilasters && q > 0) { // half sunk in the wall, so the lean never lifts them off it
        const pj = (m) => hash(o.seed + q * 3 + k, s * 29 + m) - 0.5, y0 = s ? s * STOREY : look.plinth, y1 = (s === o.storeys - 1 ? H - 0.3 : (s + 1) * STOREY) + pj(1) * 0.08, [x, z] = on(q / n + (pj(2) * 0.08) / len, (y0 + y1) / 2, 0);
        blocks.push([place(x, (y0 + y1) / 2, z, 0.26 * (1 + pj(3) * 0.35), y1 - y0, 0.32 * (1 + pj(4) * 0.25), ry + pj(5) * 0.04), shade(look.trim, pj(6) * 0.1)]);
      }
    }
    if (look.bands) for (let s = 1; s < o.storeys; s++) strip(s * STOREY, 0.16, 0.14, look.trim, s * 50);
    strip(H - 0.3, 0.22, 0.2, look.trim, 200); // the cornice under the roof
    const doors = holes.filter((w) => w.lo === 0).map((w) => w.c).sort((p, q) => p - q), along = (t) => [a[0] + dir[0] * t, a[1] + dir[1] * t];
    [-0.12, ...doors.flatMap((c) => [c - 0.75, c + 0.75]), len + 0.12].forEach((t, e, ts) => e % 2 === 0 && ts[e + 1] - t > 0.1 && edging(stones, along(t), along(ts[e + 1]), { h: look.plinth, w: 0.28, out: [out[0] * 0.05, out[1] * 0.05], colour: shade(STONE, -0.12), seed: o.seed + k + e })); // the plinth stops either side of each door
    if (look.ivy && !climbed && hash(o.seed + k, 33) < 0.6) { // ivy from the foot of a bay's edge, widening as it climbs, round at the top, around the openings
      const root = (Math.floor(hash(o.seed + k, 34) * (n + 1)) / n) * len, tall = Math.min(H - 0.4, H * (0.45 + 0.6 * hash(o.seed + k, 35)));
      for (let y = 0.15, row = 0; y < tall; y += 0.2, row++) {
        const f = y / tall, spread = 0.25 + 1.6 * Math.sqrt(f * (1 - f * f));
        for (let e = 0; e < spread * 7; e++) {
          const c = root + (hash(row + o.seed, e + k * 31) - 0.5) * 2 * spread, yy = y + (hash(e + o.seed, row) - 0.5) * 0.15;
          if (c < 0.15 || c > len - 0.15 || holes.some((w) => Math.abs(c - w.c) < w.w && yy > w.lo - 0.1 && yy < w.hi + 0.1)) continue;
          const [x, z] = on(c / len, yy, yy < look.plinth + 0.05 ? 0.26 : 0.07);
          props.push([hash(e, row + k) < 0.5 ? "ivy" : "ivy2", x, yy, z, 0.8 + 0.5 * hash(row, e + 7), ry + (hash(e + 3, row) - 0.5) * 0.6]);
        }
      }
    }
  }
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute("uv", new THREE.Float32BufferAttribute(uv, 2));
  g.computeVertexNormals();
  const walls = new THREE.Mesh(g, paint(0xffffff, { map: atlas(o.stucco, look.frame), flatShading: false }));
  walls.castShadow = walls.receiveShadow = true;
  scene.add(walls);
  // quoins: long and short stones in turn up each outer corner
  for (let k = 0; k < 4; k++) {
    if (o.shared[k] || o.shared[(k + 3) % 4]) continue;
    const c = bot[k], unit = (p) => { const l = Math.hypot(p[0] - c[0], p[1] - c[1]); return [(p[0] - c[0]) / l, (p[1] - c[1]) / l]; };
    const along = [unit(bot[(k + 1) % 4]), unit(bot[(k + 3) % 4])], outward = [-along[0][0] - along[1][0], -along[0][1] - along[1][1]];
    for (let y = 0.33, q = 0; y < H - 0.2; q++) { // stacked by hand: no two alike, not quite plumb
      const hq = 0.42 + hash(o.seed + k * 3, q + 40) * 0.24, yc = y + hq / 2, [px, , pz] = point(k, 0, yc), d = along[(q + (hash(o.seed + k, q + 50) < 0.2 ? 1 : 0)) % 2], l = 0.3 + hash(o.seed + k, q) * 0.45, sk = 0.03 + hash(q + 60, o.seed + k) * 0.05;
      if (yc + hq / 2 < H - 0.1) stones.push([place(px + d[0] * (l / 2 - 0.1) + outward[0] * sk, yc, pz + d[1] * (l / 2 - 0.1) + outward[1] * sk, l, hq - 0.04, 0.2 + hash(q + 70, o.seed) * 0.1, Math.atan2(-d[1], d[0]) + (hash(q + 80, o.seed + k) - 0.5) * 0.08), shade(STONE, (hash(q, o.seed) - 0.5) * 0.24)]);
      y += hq;
    }
  }
  if (plan) { // each flight one stone body, cut by arches on some houses; pale caps on the steps; a stone block at each landing
    const cap = "#E2DACA", rect = (cx, cz, hx, hz, y) => { const b = { x0: cx - hx, z0: cz - hz, x1: cx + hx, z1: cz + hz, y }; solids.push(b); keep.push(b); }, bodies = [];
    const lay = (run) => {
      if (!run) return;
      const { a, dir, out } = sides[run.k], st = run.steps, tr = plan.tread, u0 = st[0][0], u1 = st.at(-1)[0] + tr, pts = [[u0, 0]];
      for (let x = u0 + 0.6; arches && x + 2.4 <= u1; ) { // an arch wherever the flight is high enough over it
        const over = st.find(([s]) => s + tr > x)[1] - 0.12, crown = Math.min(over - 0.7, 3.4), sp = crown - 0.9;
        if (crown < 1.9) { x += tr; continue; }
        pts.push([x, 0], [x, sp]);
        for (let j = 1; j < 8; j++) pts.push([x + 0.9 - 0.9 * Math.cos((j * Math.PI) / 8), sp + 0.9 * Math.sin((j * Math.PI) / 8)]);
        pts.push([x + 1.8, sp], [x + 1.8, 0]);
        x += 2.4;
      }
      pts.push([u1, 0]);
      for (let j = st.length - 1; j >= 0; j--) pts.push([st[j][0] + tr, st[j][1] - 0.12], [st[j][0], st[j][1] - 0.12]);
      bodies.push([pts, [a[0] + out[0] * SW, a[1] + out[1] * SW], dir, SW + lean]);
    };
    let run = null;
    for (const { i, m, k, s, turn } of flight(plan.path, plan.s0, plan.tread)) {
      if (turn) { // round the corner: a landing, then the next side
        const p = plan.path[m - 1], c = bot[(p + 1) % 4], { out: o1, dir: d1 } = sides[p], y = i * lift, [x, z] = [c[0] + (o1[0] + d1[0]) * SW / 2, c[1] + (o1[1] + d1[1]) * SW / 2];
        bodies.push([[[0, 0], [SW, 0], [SW, y - 0.12], [0, y - 0.12]], [c[0] + o1[0] * SW, c[1] + o1[1] * SW], d1, SW]);
        blocks.push([place(x, y - 0.06, z, SW + 0.04, 0.12, SW + 0.04), cap]);
        rect(x, z, SW / 2, SW / 2, y);
        lay(run);
        run = null;
      }
      const { a, dir, out, len } = sides[k], y = (i + 1) * lift, inn = (lean * y) / H, w = SW + inn, c = s + plan.tread / 2; // the step reaches back to the leaning wall
      if (!i) { const fx = a[0] + dir[0] * (s - 1.2) + out[0] * SW / 2, fz = a[1] + dir[1] * (s - 1.2) + out[1] * SW / 2, hx = Math.abs(dir[0]) * 1.2 + Math.abs(out[0]) * (SW / 2 + 0.4), hz = Math.abs(dir[1]) * 1.2 + Math.abs(out[1]) * (SW / 2 + 0.4); keep.push({ x0: fx - hx, z0: fz - hz, x1: fx + hx, z1: fz + hz }); } // the foot: room to walk up to the first step
      const x = a[0] + dir[0] * c + out[0] * (SW - inn) / 2, z = a[1] + dir[1] * c + out[1] * (SW - inn) / 2, ry = Math.atan2(-dir[1], dir[0]);
      const cut = (0.3 + 0.4 * hash(o.seed + i, 51)) * (w + 0.04); // two stones a step, laid by hand
      for (const [p0, p1, m] of [[-(w + 0.04) / 2, -(w + 0.04) / 2 + cut, 0], [-(w + 0.04) / 2 + cut, (w + 0.04) / 2, 1]]) {
        const sj = (e) => hash(o.seed + i * 2 + m, 52 + e) - 0.5, mid = (p0 + p1) / 2;
        blocks.push([place(x + out[0] * mid + dir[0] * sj(1) * 0.04, y - 0.06 + (sj(2) + 0.3) * 0.04, z + out[1] * mid + dir[1] * sj(1) * 0.04, (plan.tread + 0.04) * (1 + sj(3) * 0.08), 0.12, p1 - p0 - 0.03, ry + sj(4) * 0.08), shade(cap, sj(5) * 0.14)]);
      }
      rect(x, z, Math.abs(dir[0]) * plan.tread / 2 + Math.abs(out[0]) * w / 2, Math.abs(dir[1]) * plan.tread / 2 + Math.abs(out[1]) * w / 2, y); // shortcut: the arches are solid to the walk, nobody goes under them; give the steps a y0 if they must be walked through
      (run ??= { k, steps: [] }).steps.push([s, y]);
      if (i === steps - 1) { gaps[k].push([Math.max(0, (s - 1.2) / len), (s + plan.tread) / len]); arrival = point(k, (s + plan.tread / 2) / len, 0); } // no parapet where the stairs arrive
    }
    lay(run);
    carve(scene, bodies);
  }
  // the flat roof: a slab past the walls, a tiled, flagged or planked floor, a parapet or a rope on the free sides, things left on it
  const spots = [], free = (x, z, r) => spots.every(([a, b, c]) => Math.hypot(x - a, z - b) > r + c);
  const pick = (k, list) => list[Math.floor(hash(o.seed, k) * list.length)], ov = (k) => (o.shared[k] ? 0 : 0.12);
  const [sx0, sz0, sx1, sz1] = [top[0][0] - ov(3), top[0][1] - ov(0), top[2][0] + ov(1), top[2][1] + ov(2)];
  solids.push({ x0: bot[0][0], z0: bot[0][1], x1: bot[2][0], z1: bot[2][1], y: R });
  const slab = new RoundedBoxGeometry(sx1 - sx0, 0.3, sz1 - sz0, 2, 0.1), suv = slab.attributes.uv;
  for (let k = 0; k < suv.count; k++) suv.setXY(k, (suv.getX(k) * (sx1 - sx0)) / 3, (suv.getY(k) * (sz1 - sz0)) / 3);
  { // two groups, not six: the top floor, then the five edge faces in one run (each group is a draw call, in the shadow pass too)
    const ix = slab.index?.array ?? Array.from({ length: slab.attributes.position.count }, (_, k) => k), g2 = slab.groups[2], top = ix.slice(g2.start, g2.start + g2.count);
    slab.setIndex([...top, ...ix.slice(0, g2.start), ...ix.slice(g2.start + g2.count)]);
    slab.clearGroups(); slab.addGroup(0, top.length, 1); slab.addGroup(top.length, ix.length - top.length, 0);
  }
  const floor = new THREE.Mesh(slab, [paint(shade(o.stucco, -0.15)), paint(0xffffff, { map: terrace(pick(40, ["tiles", "tiles", "flags", "planks"])), flatShading: false })]);
  floor.position.set((sx0 + sx1) / 2, R - 0.15, (sz0 + sz1) / 2);
  floor.castShadow = floor.receiveShadow = true;
  scene.add(floor);
  for (const { k, m } of o.links ?? []) { // a bridge leaves here: a gap in the parapet, its foot kept clear
    const ax = k % 2, t0 = top[k][ax], t1 = top[(k + 1) % 4][ax], t = (m - t0) / (t1 - t0), half = 1.05 / Math.abs(t1 - t0);
    gaps[k].push([t - half, t + half]);
    spots.push(ax ? [top[k][0], m, 1.4] : [m, top[k][1], 1.4]);
  }
  const rope = hash(o.seed, 41) < 0.3, colour = pick(42, [CREAM, CREAM, "#D8D0C0", shade(o.stucco, 0.12)]), ropes = [];
  for (let k = 0; k < 4; k++) {
    if (o.shared[k]) continue;
    const a = top[k], b = top[(k + 1) % 4], { dir, out } = sides[k], inset = rope ? 0.2 : 0.21, at = (t) => [lerp(a[0], b[0], t) - out[0] * inset, lerp(a[1], b[1], t) - out[1] * inset];
    let open = [[0, 1]];
    for (const [g0, g1] of gaps[k]) open = open.flatMap(([t0, t1]) => [[t0, Math.min(t1, g0)], [Math.max(t0, g1), t1]]).filter(([t0, t1]) => t1 - t0 > 0.05);
    for (const [t0, t1] of open) {
      const p = at(t0), q = at(t1);
      if (rope) { edging(stones, p, q, { y: R, h: 0.18, w: 0.3, colour: shade(STONE, -0.1), seed: o.seed + k + 60 }); ropes.push([p, q]); continue; }
      edging(stones, p, q, { y: R, h: 0.75, w: 0.42, colour, seed: o.seed + k + 60 });
      solids.push({ x0: Math.min(p[0], q[0]) - Math.abs(out[0]) * 0.21, z0: Math.min(p[1], q[1]) - Math.abs(out[1]) * 0.21, x1: Math.max(p[0], q[0]) + Math.abs(out[0]) * 0.21, z1: Math.max(p[1], q[1]) + Math.abs(out[1]) * 0.21, y: R + 0.75 });
    }
    if (!rope && !o.shared[(k + 3) % 4] && hash(o.seed, 43 + k) < 0.5 && !gaps[k].length) { // a pier at the corner under a little dome
      const [x, z] = [a[0] + (dir[0] - out[0]) * 0.21, a[1] + (dir[1] - out[1]) * 0.21];
      blocks.push([place(x, R + 0.6, z, 0.62, 1.2, 0.62), colour]);
      props.push(["dome", x, R + 1.2, z, 1, 0]);
    }
  }
  if (ropes.length) fence(scene, props, ropes, R + 0.12);
  if (arrival) spots.push([arrival[0], arrival[2], 1.4]); // keep the stairs' arrival clear
  const spot = (n, r) => { // a free place on the terrace, away from its edges; none on a roof too narrow to walk round it
    const m = r + 0.4;
    if (top[2][0] - top[0][0] < 2 * m + 1 || top[2][1] - top[0][1] < 2 * m + 1) return;
    for (let t = 0; t < 8; t++) {
      const x = lerp(top[0][0] + m, top[2][0] - m, hash(o.seed + n, t + 70)), z = lerp(top[0][1] + m, top[2][1] - m, hash(t + 71, o.seed + n));
      if (free(x, z, r)) { spots.push([x, z, r]); return [x, z]; }
    }
  };
  if (hash(o.seed, 9) < 0.5) { const p = spot(1, 0.6); if (p) { blocks.push([place(p[0], R + 0.8, p[1], 0.7, 1.6, 0.7), STONE], [place(p[0], R + 1.65, p[1], 0.9, 0.14, 0.9), shade(STONE, -0.3)]); solids.push({ x0: p[0] - 0.35, z0: p[1] - 0.35, x1: p[0] + 0.35, z1: p[1] + 0.35, y: R + 1.6 }); } }
  if (hash(o.seed, 10) < 0.4) { const p = spot(2, 1.3); if (p) { const ry = hash(o.seed, 11) * 6.283; props.push(["table", p[0], R, p[1], 1, ry]); for (let k = 0; k < 3; k++) props.push(["stool", p[0] + Math.cos(ry + k * 2.1) * 0.85, R, p[1] + Math.sin(ry + k * 2.1) * 0.85, 1, k]); } }
  if (hash(o.seed, 12) < 0.25) { const p = spot(3, 1.4); if (p) canopy(scene, p[0], R, p[1], hash(o.seed, 13) < 0.5 ? 0 : Math.PI / 2, o.roof, blocks); }
  if (hash(o.seed, 14) < 0.65) { const p = spot(4, 1.1); if (p) { // a tree in a raised stone bed
    blocks.push([place(p[0], R + 0.22, p[1], 1.7, 0.45, 1.7), shade(STONE, 0.05)], [place(p[0], R + 0.46, p[1], 1.45, 0.06, 1.45), "#6E4A2E"]);
    solids.push({ x0: p[0] - 0.85, z0: p[1] - 0.85, x1: p[0] + 0.85, z1: p[1] + 0.85, y: R + 0.45 });
    props.push([hash(o.seed, 15) < 0.7 ? "tree" : "pine", p[0], R + 0.45, p[1], 0.65 + hash(o.seed, 16) * 0.2, hash(o.seed, 17) * 6.283], ["tuft", p[0] + 0.4, R + 0.48, p[1] - 0.3, 1, 0]);
  } }
  const things = ["pot", "pot", "pot", "fronds", "fungus", "barrel", "mast"], area = (top[2][0] - top[0][0]) * (top[2][1] - top[0][1]);
  for (let n = 0; n < Math.round(area / 9); n++) { const p = spot(n + 10, 0.5); if (p) props.push([pick(80 + n, things), p[0], R, p[1], 0.9 + hash(o.seed, 90 + n) * 0.4, hash(n, o.seed) * 6.283]); }
};
// a stone bridge between two roofs, from p to q ([x, z] on each roof's edge, along an axis) at heights ra and rb: steps between them, an arch under, a cream parapet each side
export const span = (scene, [px, pz], [qx, qz], ra, rb, { stones, solids }, seed = 0) => {
  const L = Math.hypot(qx - px, qz - pz), d = [(qx - px) / L, (qz - pz) / L], W = 2, n = Math.round(Math.abs(rb - ra) / 0.27);
  const tr = n && Math.min(0.35, (L - 1) / n), f = (L - n * tr) / 2, lift = n && (rb - ra) / n, spring = Math.min(ra, rb) - 1.6, rise = Math.min(1.2, L / 4);
  const deck = [[-0.4, ra + 0.02], [f, ra + 0.02]]; // a hair over the roofs, so the floors never flicker
  for (let j = 1; j <= n; j++) deck.push([f + (j - 1) * tr, ra + j * lift + 0.02], [f + j * tr, ra + j * lift + 0.02]);
  deck.push([L + 0.4, rb + 0.02]);
  const soffit = Array.from({ length: 13 }, (_, j) => [(j / 12) * L, spring + rise * 4 * (j / 12) * (1 - j / 12)]);
  carve(scene, [[[[-0.4, spring], ...soffit, [L + 0.4, spring], ...[...deck].reverse()], [px + d[1] * W / 2, pz - d[0] * W / 2], d, W]]);
  for (let j = 0; j + 1 < deck.length; j++) {
    const [[u0, y], [u1, y1]] = [deck[j], deck[j + 1]];
    if (y !== y1) continue; // a riser
    const c = (u0 + u1) / 2, hx = Math.abs(d[0]) * (u1 - u0) / 2 + Math.abs(d[1]) * W / 2, hz = Math.abs(d[1]) * (u1 - u0) / 2 + Math.abs(d[0]) * W / 2;
    solids.push({ x0: px + d[0] * c - hx, z0: pz + d[1] * c - hz, x1: px + d[0] * c + hx, z1: pz + d[1] * c + hz, y, y0: spring });
    for (const e of [-1, 1]) {
      const at = (u) => [px + d[0] * u - d[1] * e * (W / 2 - 0.16), pz + d[1] * u + d[0] * e * (W / 2 - 0.16)];
      edging(stones, at(Math.max(u0, 0.1)), at(Math.min(u1, L - 0.1)), { y, h: 0.55, w: 0.3, colour: CREAM, seed: seed + j * 2 + e });
    }
  }
};

// a lean-to over part of a terrace: four posts, a tiled slope
const canopy = (scene, x, y, z, ry, roof, blocks) => {
  const c = Math.cos(ry), s = Math.sin(ry), at = (a, b) => [x + a * c + b * s, z - a * s + b * c];
  for (const [a, b] of [[-1.1, -0.8], [1.1, -0.8], [-1.1, 0.8], [1.1, 0.8]]) { const [px, pz] = at(a, b), h = b < 0 ? 2.5 : 2.1; blocks.push([place(px, y + h / 2, pz, 0.14, h, 0.14, ry), WOOD]); }
  const g = new RoundedBoxGeometry(2.7, 0.1, 2.1, 2, 0.04), uv = g.attributes.uv;
  for (let k = 0; k < uv.count; k++) uv.setXY(k, uv.getX(k) * 2.7 / 1.1, uv.getY(k) * 2.1 / 0.9);
  const m = new THREE.Mesh(g, roofPaint(roof));
  m.position.set(x, y + 2.35, z);
  m.rotation.set(0.19, ry, 0, "YXZ");
  m.castShadow = m.receiveShadow = true;
  scene.add(m);
};

// ---- the town's houses: one per rectangle of a block's piece, the rectangles of one piece sharing their inner walls; some pieces joined roof to roof by stone bridges;
// one stairway per piece or per pieces so joined, on the rectangle with the most free wall
// inside(c): the cells to lay out; salt shifts the draw. Returns the rectangles, o.stairs set on one per set of joined pieces, and the bridges { A, B, p, q, ra, rb } to span
// the plateaus' rims rounded (user, 2026-11-30, after a reference: « bords en coussin »; then « les coins des falaises encore carrés »), shared by the territories: at a corner of the grid, the rim within R of a corner
// of the plateau standing at h runs on a quarter circle tangent to both sides, a convex corner pulled in, a concave one pushed out; seen only, floor() keeps its cells: a convex corner looks bare but holds,
// a concave one's rock overhangs the ground below. roll() lays a lip rolled over an edge (turf, sand, snow), smooth-shaded by lips()
export const rims = (inside, top, floor, R = 1) => {
  const bends = new Map(), lip = [], colours = [];
  const bend = (x, z, h) => { // [dx, dz, nx, nz]: the corner's shift and its rim's outward bisector; null inside, on a straight edge, by stairs or a bridge
    const key = `${x},${z},${h}`;
    if (!bends.has(key)) {
      const around = [[-1, -1], [1, -1], [-1, 1], [1, 1]].map(([u, w]) => [u, w, cellAt(x + u * 0.5, z + w * 0.5)]), up = around.filter(([, , c]) => !inside(c) || top(c) >= h - 0.05);
      let b = null;
      if ((up.length === 1 || up.length === 3) && !around.some(([, , c]) => ["stairs", "bridge", "passage"].includes(c?.type))) {
        const [u, w] = up.length === 1 ? up[0] : around.find((e) => !up.includes(e)), k = Math.SQRT1_2, out = up.length === 1 ? -1 : 1, d = R * (Math.SQRT2 - 1);
        b = [u * k * d, w * k * d, u * k * out, w * k * out];
      }
      bends.set(key, b);
    }
    return bends.get(key);
  };
  const arc = (x, z, h) => { // [dx, dz, nx, nz]: a point of a rim within R of a bent corner moved onto the circle, and the rim's outward normal there; null elsewhere
    const X = Math.round((x + HALF) / 2) * 2 - HALF, Z = Math.round((z + HALF) / 2) * 2 - HALF, ex = x - X, ez = z - Z, onX = Math.abs(ex) > 1e-6, onZ = Math.abs(ez) > 1e-6;
    if ((onX && onZ) || Math.abs(ex) + Math.abs(ez) > R + 1e-6) return null; // off the corner's two edges
    const b = bend(X, Z, h);
    if (!b) return null;
    const q0 = Math.sign(b[0]), q1 = Math.sign(b[1]); // toward the circle's centre: the plateau's quadrant for a convex corner, the open one for a concave
    if ((onX && Math.sign(ex) !== q0) || (onZ && Math.sign(ez) !== q1)) return null; // past the corner: not this rim
    const f = (Math.PI / 4) * (1 - (Math.abs(ex) + Math.abs(ez)) / R), [ax, az] = onZ ? [Math.cos(f), Math.sin(f)] : [Math.sin(f), Math.cos(f)], o = b[0] * b[2] < 0 ? 1 : -1;
    return [q0 * R * (1 - ax) - ex, q1 * R * (1 - az) - ez, -q0 * ax * o, -q1 * az * o];
  };
  const shift = (x, y, z, h) => { const k = arc(x, z, h); return k ? [x + k[0], y, z + k[1]] : [x, y, z]; };
  const cut = (x, z) => { const X = Math.round((x + HALF) / 2) * 2 - HALF, Z = Math.round((z + HALF) / 2) * 2 - HALF, b = bend(X, Z, floor(x, z)); return !!b && b[0] * b[2] < 0 && b[2] * (X - x) + b[3] * (Z - z) > -0.4 && Math.abs(X - x) + Math.abs(Z - z) < 1.7; }; // within a rounded-off corner: nothing stands there
  const PROFILE = [[0, 0], [0.17, -0.1], [0.27, -0.3], [0.24, -0.52], [0.1, -0.68]];
  // rim(u): the side's top at u (0, 0.5, 1); [a, b] its outward direction; [px, pz] along it; L the lip's depth (0.55 at most); tones: 5 colours from the top down
  const roll = (rim, ex, ez, a, b, px, pz, y1, L, tones) => {
    const f = L / 0.55, normal = (u) => { if (u === 0.5) return [a, b]; const k = arc(ex + px * (u * 2 - 1), ez + pz * (u * 2 - 1), y1); return k ? [k[2], k[3]] : [a, b]; };
    const row = (u, r) => { const [x, y, z] = rim(u), [nx, nz] = normal(u), [o, dy] = PROFILE[r]; return [x + nx * o * f, y + dy * f, z + nz * o * f]; };
    for (let r = 0; r + 1 < PROFILE.length; r++) for (const [u0, u1] of CSPANS) {
      const q = [row(u0, r + 1), row(u1, r + 1), row(u1, r), row(u0, r)], cs = [tones[r + 1], tones[r + 1], tones[r], tones[r]];
      for (const m of [0, 2, 1, 0, 3, 2]) { lip.push(...q[m]); colours.push(cs[m].r, cs[m].g, cs[m].b); }
    }
  };
  const lips = (scene, extra) => { // all the lips laid, as one mesh merged so its normals run smooth round the roll
    if (!lip.length) return;
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(lip, 3));
    g.setAttribute("color", new THREE.Float32BufferAttribute(colours, 3));
    const m = new THREE.Mesh(mergeVertices(g, 1e-3), paint(0xffffff, { vertexColors: true, flatShading: false, side: THREE.DoubleSide, ...extra }));
    m.geometry.computeVertexNormals();
    m.castShadow = m.receiveShadow = true;
    scene.add(m);
  };
  return { bend, shift, cut, roll, lips };
};
export const SPANS = [[0, 0.25], [0.25, 0.5], [0.5, 0.75], [0.75, 1]]; // a rim's side in four: the quarter points run on a corner's circle
// ---- the cliffs' rock, shared by the four territories (user 02/12: « tous les murs du jeu sont affreux … des reliefs différents, du chaos, de la diversité »; before, one bulge a 2 m side hung like a curtain):
// a side in six columns, rows a metre apart at fixed heights, each point pushed out along the side's normal by crag(), a function of the place alone, so a point two sides share moves the same and a
// straight run carries on from cell to cell: beds about 2 m thick, each jutting by its own depth over a few metres, their lines wavering; buttresses and bays; narrow cracks. Nothing where the wall
// turns a corner (the rounded rims keep theirs), and fading out under the rim so the ground and the lips meet it as before
export const COLS = [0, 1 / 6, 2 / 6, 3 / 6, 4 / 6, 5 / 6, 1], CSPANS = COLS.slice(1).map((u, k) => [COLS[k], u]);
export const cliffRows = (y0, y1, L = 0) => { const ys = [y0]; for (let y = Math.floor(y0) + 1; y < y1 - L * 0.8 - 0.35; y++) if (y > y0 + 0.35) ys.push(y); ys.push(y1); return ys; };
// each territory its own rock: bed the strata's height, ledge their jut, run their stretch along the wall, spur the buttresses, crack the clefts, grain the fine relief
export const ROCK = {
  desert: { bed: 1.4, ledge: 1.1, run: 6, spur: 0.6, crack: 0.35, grain: 0.25 }, // thin strata jutting in long shelves, the mesas' layer cake
  froid: { bed: 3.2, ledge: 0.5, run: 3, spur: 1.25, crack: 0.5, grain: 0.45 }, // tall blocks, deep buttresses, rough, as if frost-split
  montagne: { bed: 2.4, ledge: 0.45, run: 2.2, spur: 1.1, crack: 1.1, grain: 0.3 }, // narrow spires between deep clefts
  campagne: { bed: 2.2, ledge: 0.7, run: 3.5, spur: 0.7, crack: 0.25, grain: 0.15 }, // rounded granite blocks, few clefts
};
export const crag = (x, y, z, a, b, K = ROCK.desert) => {
  const s = a ? z : x, f = (a ? 3 : 0) + (a + b > 0 ? 7 : 0); // along the wall; each facing its own pattern
  const zone = noise(s, f + 90, 31), yb = y / (K.bed * (0.75 + zone * 0.5)) + (noise(s, f, 9) - 0.5) * 0.9, bed = Math.floor(yb), t = yb - bed; // the beds thicker or thinner from one stretch of wall to the next
  const run = (k) => hash(k * 31 + f, Math.floor(s / (K.run * (0.6 + hash(k, f + 5) * 0.8)) + noise(s, k + f, 6) * 1.5)); // a bed's jut over its stretch, each bed its own length
  const jut = run(bed) + (run(bed + 1) - run(bed)) * Math.max(0, (t - 0.8) / 0.2) ** 2; // the bed's top rounds over into the next
  const buttress = (noise(s, f + 40, 7 * (0.7 + zone * 0.6)) - 0.45) * K.spur + (noise(s, y * 0.7 + f, 2.2) - 0.5) * K.grain;
  const crack = Math.max(0, 1 - Math.abs(noise(s, y * (0.12 + zone * 0.3) + f + 80, 1.8 + zone * 2.5) - 0.5) * 9); // clefts that lean, wide apart here and close there
  const slab = Math.max(0, noise(s, y * 0.25 + f + 120, 13) - 0.62) * 2.2; // now and then a big fallen-in bay
  return Math.max(-0.6, Math.min(1.2, (jut - 0.27) * 0.75 * K.ledge + buttress - crack * 0.55 * K.crack - slab));
};
export const cragged = (x, y, z, a, b, y1, K) => crag(x, y, z, a, b, K) * Math.min(1, Math.max(0, (y1 - 0.45 - y) / 1.2)); // none from just under the rim up
// the world's edge (desert, froid): u metres in from the last walkable cell, s along it; a skirt from the floor to the face's foot, then the face in tiers
// of 3–8 m with ledges of 1–6 m between them, steep here and leaning there, gullies deep or shallow, now and then a cirque; never the same pleat twice
export const massif = (u, s, base, crest) => {
  const gully = (1 - Math.abs(2 * noise(s + u * 0.3, 7, 16) - 1)) ** 8 * (5 + noise(s, 62, 37) * 18), bay = noise(s, 40, 45) * 6 + Math.max(0, noise(s, 63, 29) - 0.55) * 28;
  const back = 2 + gully + bay, foot = base + (crest - base) * (0.12 + noise(s, 64, 19) * 0.3), slope = 4 + noise(s, 61, 23) * 7;
  if (u < back) return base + (u / back) ** 2 * (foot - base);
  let d = u - back, h = foot;
  for (let n = 0; n < 12 && h < crest; n++) {
    const T = 3 + noise(s, 70 + n * 3, 11) * 5, W = Math.max(0, noise(s, 71 + n * 3, 9) * 7 - 1), up = T / slope;
    if (d < up) return Math.min(crest, h + d * slope);
    d -= up; h += T;
    if (d < W) return Math.min(crest, h + d * 0.3); // the ledge, sloping a little back
    d -= W; h += W * 0.3;
  }
  return Math.min(crest, h + d * slope);
};
export const cragTone = (col, q, a, b, K) => { const x = (q[0][0] + q[2][0]) / 2, y = (q[0][1] + q[2][1]) / 2, z = (q[0][2] + q[2][2]) / 2; return col.multiplyScalar(0.86 + 0.28 * Math.max(-0.5, Math.min(1, crag(x, y, z, a, b, K)))); }; // bays and cracks darker, ledges lighter
export const upward = (out, p, q, r) => ((q[2] - p[2]) * (r[0] - p[0]) - (q[0] - p[0]) * (r[2] - p[2]) >= 0 ? out.push(...p, ...q, ...r) : out.push(...p, ...r, ...q)); // a flat triangle facing up
export const tones = (top, ...down) => [top, top, ...down].map((c) => new THREE.Color(c)); // a lip's five tones: the ground's own twice, then darker down the roll
export const DIRS = [[0, -1], [1, 0], [0, 1], [-1, 0]]; // north, east, south, west: a house's sides, in cells
const STUCCO = ["#EFE2C4", "#E6B868", "#E8A060", "#E8AAA0", "#D9C49A"];
export const layout = (inside, salt = 0) => {
  const seen = new Set(), rects = [], bridges = [];
  for (const c of cells) if (c.type === "house" && !seen.has(c) && inside(c)) {
    const group = new Set([c]);
    seen.add(c);
    for (const g of group) for (const [a, b] of DIRS) {
      const n = at(g.i + a, g.j + b);
      if (n?.type === "house" && n.block === c.block && !group.has(n)) { group.add(n); seen.add(n); }
    }
    const is = [...group].map((g) => g.i), js = [...group].map((g) => g.j), narrow = Math.min(...is) === Math.max(...is) || Math.min(...js) === Math.max(...js); // one cell wide: a low annex, not a tower
    const storeys = narrow ? 1 : hash(c.i, c.j) < 0.4 ? 3 : 2, stucco = STUCCO[Math.floor(hash(c.j, c.i) * STUCCO.length)], roof = roofOf(...c.block.split(",").map(Number));
    const left = new Set(group), has = (i, j) => left.has(at(i, j)), piece = rects.length ? rects.at(-1).piece + 1 : 0;
    for (const s of [...group].sort((a, b) => a.j - b.j || a.i - b.i)) {
      if (!left.has(s)) continue;
      let i1 = s.i, j1 = s.j;
      while (has(i1 + 1, s.j)) i1++;
      const row = (j) => Array.from({ length: i1 - s.i + 1 }, (_, k) => s.i + k).every((i) => has(i, j));
      while (row(j1 + 1)) j1++;
      for (let j = s.j; j <= j1; j++) for (let i = s.i; i <= i1; i++) left.delete(at(i, j));
      const side = (k) => { const out = []; for (let j = s.j; j <= j1; j++) for (let i = s.i; i <= i1; i++) if ((k === 0 && j === s.j) || (k === 2 && j === j1) || (k === 1 && i === i1) || (k === 3 && i === s.i)) out.push(at(i + DIRS[k][0], j + DIRS[k][1])); return out; };
      const shared = [0, 1, 2, 3].map((k) => side(k).every((n) => group.has(n)));
      const streets = [0, 1, 2, 3].map((k) => { const out = side(k); const n = out[out.length >> 1]; return !shared[k] && walkable(n) && n.type !== "house"; });
      const r = { x0: s.x - M / 2, z0: s.z - M / 2, x1: at(i1, j1).x + M / 2, z1: at(i1, j1).z + M / 2 }, free = shared.reduce((t, sh, k) => t + (sh ? 0 : k % 2 ? r.z1 - r.z0 : r.x1 - r.x0), 0);
      rects.push({ r, free, piece, o: { storeys, stucco, roof, seed: s.i * 101 + s.j + salt, shared, streets, links: [] } });
    }
  }
  {
    // facing sides of two pieces at most a storey apart, one of 2 storeys or more, with only street between: a bridge on some of them, at most two a piece
    // a piece whose stairs would fill a street anywhere gets a bridge when it can: the stairs of the house across serve it
    const room = (x, z) => { const c = cellAt(x, z); return walkable(c) && c.type !== "house" && c.type !== "bridge"; };
    for (const x of rects) { x.o.room = room; x.score = climb(x.r, x.o).plan?.score ?? 999; }
    const cramped = (piece) => rects.every((x) => x.piece !== piece || x.score >= 10);
    const near = [], joined = new Set(), count = new Map(), root = rects.map((_, k) => k);
    for (const A of rects) for (const B of rects) for (const k of [1, 2]) { // A's east side facing B's west, or A's south facing B's north
      const ax = k === 1 ? 0 : 1, [a1, b0] = ax ? [A.r.z1, B.r.z0] : [A.r.x1, B.r.x0], lo = Math.max(ax ? A.r.x0 : A.r.z0, ax ? B.r.x0 : B.r.z0), hi = Math.min(ax ? A.r.x1 : A.r.z1, ax ? B.r.x1 : B.r.z1);
      if (A.piece === B.piece || Math.max(A.o.storeys, B.o.storeys) < 2 || Math.abs(A.o.storeys - B.o.storeys) > 1 || A.o.shared[k] || B.o.shared[(k + 2) % 4] || hi - lo < 3 || b0 - a1 < 2 || b0 - a1 > 9) continue;
      const m = lo + 1.5 + hash(A.o.seed, B.o.seed) * (hi - lo - 3), between = (u) => (ax ? cellAt(m, u) : cellAt(u, m)).type === "house";
      if (Array.from({ length: Math.round(b0 - a1) }, (_, j) => a1 + 0.5 + j).some(between)) continue;
      const deep = (x, s) => x.o.shared[(s + 2) % 4] || (ax ? x.r.z1 - x.r.z0 : x.r.x1 - x.r.x0) >= 2.5; // user 04/12: a bridge lands on a roof deeper than it is wide
      if (!deep(A, k) || !deep(B, (k + 2) % 4)) continue;
      const fa = frame(A.r, A.o), fb = frame(B.r, B.o), p = ax ? [m, fa.top[2][1]] : [fa.top[1][0], m], q = ax ? [m, fb.top[0][1]] : [fb.top[0][0], m];
      if (Math.hypot(q[0] - p[0], q[1] - p[1]) < Math.round(Math.abs(fa.R - fb.R) / 0.27) * 0.3 + 1) continue; // room for the steps between two heights
      near.push({ A, B, k, m, p, q, ra: fa.R, rb: fb.R });
    }
    const find = (k) => (root[k] === k ? k : (root[k] = find(root[k])));
    let skip = false; // past the cramped pieces, every other candidate only: bridges, not a bridge everywhere
    for (const b of near.sort((x, y) => hash(x.A.o.seed, 7) - hash(y.A.o.seed, 7))) {
      const key = [b.A.piece, b.B.piece].sort().join();
      if (joined.has(key) || (count.get(b.A.piece) ?? 0) > 1 || (count.get(b.B.piece) ?? 0) > 1) continue;
      if (!cramped(b.A.piece) && !cramped(b.B.piece) && (skip = !skip) === false) continue;
      joined.add(key);
      for (const p of [b.A.piece, b.B.piece]) count.set(p, (count.get(p) ?? 0) + 1);
      b.A.o.links.push({ k: b.k, m: b.m });
      b.B.o.links.push({ k: (b.k + 2) % 4, m: b.m });
      bridges.push(b);
      root[find(rects.indexOf(b.A))] = find(rects.indexOf(b.B));
    }
    const best = new Map(), rank = (x) => (climb(x.r, x.o).plan?.score ?? 999) - x.free * 0.01; // a stairway per set of pieces joined by bridges, where it fits best, the bridges known
    rects.forEach((x) => { const c = find(rects.findIndex((y) => y.piece === x.piece)), b = best.get(c); if (!b || rank(x) < rank(b)) best.set(c, x); });
    for (const x of rects) x.o.stairs = [...best.values()].includes(x) && rank(x) < 100; // none rather than one blocking an alley: those roofs stay out of reach
  }
  return { rects, bridges };
};

// the town's animals, facing +z, each a group of pivots (head, tail, legs, wings) the walk animates
const merge = (gs) => { const g = mergeGeometries(gs.map((g) => { const n = g.index ? g.toNonIndexed() : g.clone(); for (const k of Object.keys(n.attributes)) if (k !== "position") n.deleteAttribute(k); return n; })); g.computeVertexNormals(); return g; }; // positions only: rough() drops the uvs
// a part's plain painted pieces fused into one mesh, their colours carried by the vertices: one draw instead of one per colour; the glowing, glassy or textured ones stay apart
const TINT = paint(0xffffff, { vertexColors: true }), fused = new WeakMap();
const plain = (m) => m.isMeshStandardMaterial && !m.map && !m.transparent && m.emissive.getHex() === 0 && m.roughness === 0.9 && m.metalness === 0 && m.flatShading && m.side === THREE.FrontSide && !Object.hasOwn(m, "onBeforeCompile");
const fuse = (pieces) => {
  if (!fused.has(pieces)) {
    const flat = pieces.filter(([, m]) => plain(m));
    fused.set(pieces, flat.length < 2 ? pieces : [[mergeGeometries(flat.map(([geometry, m]) => {
      const n = geometry.index ? geometry.toNonIndexed() : geometry.clone();
      for (const k of Object.keys(n.attributes)) if (k !== "position" && k !== "normal") n.deleteAttribute(k);
      if (!n.attributes.normal) n.computeVertexNormals();
      n.setAttribute("color", new THREE.Float32BufferAttribute(Array.from({ length: n.attributes.position.count }, () => m.color.toArray()).flat(), 3)); // the material's colour is linear, as the vertex colours are read
      return n;
    })), TINT], ...pieces.filter(([, m]) => !plain(m))]);
  }
  return fused.get(pieces);
};
// creatures smooth-shaded like LBA's (user 2026-11-30: « on ne voit pas de polygones … c'est fluide »): the same faces, normals rounded below a 70° fold so caps and cuffs stay crisp
const softG = new WeakMap(), softM = new WeakMap();
export const soften = (m) => {
  const src = m.material;
  if (!src.flatShading) return m;
  if (!softG.has(m.geometry)) softG.set(m.geometry, toCreasedNormals(m.geometry.clone(), 1.22));
  if (!softM.has(src)) softM.set(src, Object.assign(src.clone(), { flatShading: false, onBeforeCompile: src.onBeforeCompile, customProgramCacheKey: src.customProgramCacheKey }));
  m.geometry = softG.get(m.geometry);
  m.material = softM.get(src);
  return m;
};
const rig = () => {
  const g = new THREE.Group();
  return { g, add: (pieces, x, y, z, parent = g) => { const p = new THREE.Group(); p.position.set(x, y, z); for (const [geometry, material] of fuse(pieces)) { const m = soften(new THREE.Mesh(geometry, material)); m.castShadow = true; p.add(m); } parent.add(p); return p; } };
};
// a rat, about 0.5 m long and its tail: a chunky body, a head on a neck pivot (sniffing), a tail on a rump pivot (swaying), four feet (stepping); smooth (lisse.js, user 02/12)
const RAT = (() => {
  const fur = "#7A6A60", { ell, ball, cone, chain, x2, slab, bake, SMOOTH } = lisse, part = (layers, h, most) => [[bake(layers, h, most), SMOOTH]];
  return {
    body: part([{ d: ell([0, 0.15, -0.04], [0.13, 0.115, 0.2]), c: fur }, { d: ell([0, 0.15, -0.12], [0.14, 0.12, 0.13]), c: fur, k: 0.06 }, { d: ell([0, 0.17, 0.12], [0.09, 0.09, 0.11]), c: fur, k: 0.06 },
      { d: ell([0, 0.09, 0], [0.09, 0.06, 0.17]), c: "#A39488", paint: true }], 0.01), // the paler belly
    head: part([{ d: ell([0, 0, 0], [0.08, 0.075, 0.085]), c: fur }, { d: cone([0, -0.005, 0.02], [0, -0.03, 0.17], 0.065, 0.02), c: fur, k: 0.04 }, { d: ball([0, -0.03, 0.19], 0.02), c: PINK, fine: 1 },
      { d: x2(slab(ell([0.055, 0.075, -0.01], [0.05, 0.052, 0.05]), [0.3, 0, 0.954], 0.007, 0.01)), c: PINK, fine: 1 }, // round ears turned a little out
      { d: x2(ell([0.042, 0.022, 0.06], [0.018, 0.02, 0.016])), c: "#1A1424", fine: 1 }, { d: x2(ell([0.01, -0.062, 0.14], [0.009, 0.016, 0.006])), c: "#F4F0E4", fine: 1 }], 0.006), // eyes, teeth
    tail: part(chain([[0, 0, 0], [0, -0.05, -0.15], [0.04, -0.09, -0.3], [0.1, -0.1, -0.43], [0.17, -0.09, -0.52]], 0.028, 0.01).map((d) => ({ d, c: PINK, k: 0.01 })), 0.005, 350),
    foot: part([{ d: cone([0, 0, 0], [0, 0.07, -0.015], 0.022, 0.035), c: fur }, { d: ell([0, -0.008, 0.02], [0.028, 0.017, 0.045]), c: PINK, k: 0.015 }], 0.006, 200),
  };
})();
export const rat = () => {
  const { g, add } = rig();
  add(RAT.body, 0, 0, 0);
  const feet = [[-1, 1], [1, 1], [-1, -1], [1, -1]].map(([sx, sz]) => add(RAT.foot, sx * 0.09, 0.025, sz * 0.12));
  return { g, head: add(RAT.head, 0, 0.2, 0.22), tail: add(RAT.tail, 0, 0.14, -0.22), feet };
};
// a cat, about 0.7 m long, ginger, grey or black with a cream chest, muzzle and paws: a torso pivoting on the hind hips (sitting, lying) carrying the head that looks round, the tail held up and the forelegs; the hind legs on the hips
const CATS = ["#D98A3A", "#8C8C9C", "#3A3040"].map((fur) => { // smooth (lisse.js, user 02/12)
  const { ell, cone, chain, x2, slab, bake, SMOOTH } = lisse, part = (layers, h, most) => [[bake(layers, h, most), SMOOTH]];
  return {
    body: part([{ d: ell([0, 0.37, -0.02], [0.14, 0.13, 0.29]), c: fur }, { d: ell([0, 0.38, 0.17], [0.13, 0.14, 0.13]), c: fur, k: 0.08 }, { d: x2(ell([0.06, 0.36, -0.2], [0.08, 0.13, 0.12])), c: fur, k: 0.06 },
      { d: cone([0, 0.42, 0.22], [0, 0.5, 0.32], 0.085, 0.07), c: fur, k: 0.05 }, { d: ell([0, 0.34, 0.27], [0.07, 0.1, 0.06]), c: CREAM, paint: true }], 0.012), // chest, haunches, neck, the cream bib
    head: part([{ d: ell([0, 0, 0], [0.12, 0.105, 0.11]), c: fur }, { d: x2(ell([0.055, -0.035, 0.04], [0.065, 0.05, 0.06])), c: fur, k: 0.04 },
      { d: x2(ell([0.025, -0.045, 0.095], [0.033, 0.028, 0.03])), c: CREAM, k: 0.02 }, { d: ell([0, -0.068, 0.075], [0.03, 0.022, 0.03]), c: CREAM, k: 0.02 }, // cheeks, muzzle, chin
      { d: x2(slab(cone([0.06, 0.06, -0.005], [0.095, 0.17, -0.015], 0.045, 0.008), [0, 0, 1], -0.01, 0.014)), c: fur, fine: 1 },
      { d: x2(slab(cone([0.065, 0.075, 0], [0.092, 0.15, -0.005], 0.03, 0.005), [0, 0, 1], 0.005, 0.006)), c: PINK, paint: true, fine: 1 }, // ears, pink inside
      { d: ell([0, -0.02, 0.118], [0.017, 0.011, 0.011]), c: PINK, fine: 1 }, { d: x2(ell([0.048, 0.015, 0.09], [0.026, 0.028, 0.018])), c: "#C8E04A", fine: 1 },
      { d: x2(ell([0.048, 0.015, 0.105], [0.007, 0.022, 0.012])), c: "#1A1424", paint: true, fine: 1 }], 0.007), // nose, eyes, slit pupils
    tail: part(chain([[0, 0, 0], [0, 0.08, -0.14], [0, 0.24, -0.22], [0, 0.4, -0.18], [0, 0.48, -0.08]], 0.04, 0.028).map((d) => ({ d, c: fur, k: 0.02 })), 0.007, 350),
    leg: part([{ d: cone([0, 0.02, 0], [0, -0.2, 0.01], 0.05, 0.034), c: fur }, { d: ell([0, -0.235, 0.025], [0.04, 0.026, 0.055]), c: CREAM, k: 0.035 }], 0.007, 200),
  };
});
// four feet on a torso pivoting on the hind hips (sitting, rearing, lying): the forelegs, head and tail on it, the hind legs on the hips; each leg hangs hip high
const quad = (p, { hip, half, wide, head, tail }) => {
  const { g, add } = rig(), torso = new THREE.Group();
  torso.position.set(0, hip, -half);
  g.add(torso);
  add(p.body, 0, -hip, half, torso);
  const legs = [...[-1, 1].map((s) => add(p.leg, s * wide, 0, 2 * half, torso)), ...[-1, 1].map((s) => add(p.leg, s * wide, hip, -half))]; // fore, fore, hind, hind
  return { g, torso, head: add(p.head, 0, head[0], head[1], torso), tail: add(p.tail, 0, tail[0], tail[1], torso), legs };
};
export const cat = (k) => quad(CATS[k % CATS.length], { hip: 0.26, half: 0.2, wide: 0.1, head: [0.26, 0.54], tail: [0.16, -0.1] });
// the territories' runners: a stoat in its white winter coat, the tail's tip black (the cold); a marmot, chunky, brown with a dark face (the mountain); a red squirrel, its bushy tail curled over its back (the countryside)
const RUNNERS = (() => { // smooth (lisse.js, user 02/12)
  const { ell, ball, cone, chain, x2, slab, bake, SMOOTH } = lisse, part = (layers, h, most) => [[bake(layers, h, most), SMOOTH]], black = "#2A1E3A";
  const eyes = (x, y, z, r) => ({ d: x2(ell([x, y, z], [r, r * 1.1, r * 0.9])), c: black, fine: 1 }), nose = (z, y, r) => ({ d: ball([0, y, z], r), c: black, fine: 1 });
  const ears = (c, r, c0) => ({ d: x2(slab(ell(c, [r, r, r]), [0, 0, 1], c[2], r * 0.35)), c: c0, fine: 1 });
  const leg = (r0, r1, c0, c1) => part([{ d: cone([0, 0.01, 0], [0, -0.1, 0.005], r0, r1), c: c0 }, { d: ell([0, -0.108, 0.018], [r1 * 1.15, 0.014, r1 * 1.8]), c: c1, k: 0.015 }], 0.006, 200);
  const white = "#F4F2EE", brown = "#8A6A48", dark = "#5A4030", sand = "#C8A878", red = "#C0582A";
  return {
    stoat: { pose: { hip: 0.12, half: 0.14, wide: 0.05, head: [0.07, 0.36], tail: [0.05, -0.04] }, part: {
      body: part([{ d: ell([0, 0.16, 0], [0.06, 0.055, 0.18]), c: white }, { d: ell([0, 0.17, 0.15], [0.045, 0.05, 0.07]), c: white, k: 0.04 }, { d: ell([0, 0.16, -0.12], [0.065, 0.06, 0.08]), c: white, k: 0.04 }], 0.008),
      head: part([{ d: ell([0, 0, 0], [0.05, 0.045, 0.06]), c: white }, { d: cone([0, -0.005, 0.02], [0, -0.012, 0.1], 0.04, 0.015), c: white, k: 0.025 }, nose(0.11, -0.012, 0.012), ears([0.04, 0.04, -0.01], 0.022, white), eyes(0.028, 0.015, 0.042, 0.011)], 0.005),
      tail: part([...chain([[0, 0, 0], [0, 0.04, -0.1], [0, 0.07, -0.17]], 0.022, 0.02).map((d) => ({ d, c: white, k: 0.01 })), { d: ell([0, 0.08, -0.21], [0.026, 0.026, 0.045]), c: black, k: 0.015 }], 0.006, 350), // the black tip
      leg: leg(0.024, 0.017, white, white),
    } },
    marmot: { pose: { hip: 0.12, half: 0.18, wide: 0.1, head: [0.16, 0.5], tail: [0.1, -0.1] }, part: {
      body: part([{ d: ell([0, 0.22, -0.02], [0.16, 0.14, 0.25]), c: brown }, { d: ell([0, 0.24, 0.18], [0.12, 0.12, 0.12]), c: brown, k: 0.07 }, { d: ell([0, 0.17, 0.12], [0.1, 0.09, 0.16]), c: sand, paint: true }], 0.012),
      head: part([{ d: ell([0, 0, 0], [0.1, 0.085, 0.1]), c: brown }, { d: ell([0, -0.025, 0.07], [0.06, 0.045, 0.05]), c: dark, k: 0.03 }, nose(0.12, -0.01, 0.018), ears([0.075, 0.065, -0.02], 0.028, dark), eyes(0.045, 0.03, 0.07, 0.014)], 0.007),
      tail: part(chain([[0, 0, 0], [0, 0.02, -0.08], [0, 0, -0.16]], 0.04, 0.032).map((d) => ({ d, c: dark, k: 0.015 })), 0.008, 350),
      leg: leg(0.04, 0.03, brown, dark),
    } },
    squirrel: { pose: { hip: 0.12, half: 0.1, wide: 0.06, head: [0.1, 0.3], tail: [0.06, -0.06] }, part: {
      body: part([{ d: ell([0, 0.16, 0], [0.075, 0.075, 0.13]), c: red }, { d: ell([0, 0.17, 0.1], [0.055, 0.06, 0.06]), c: red, k: 0.04 }, { d: ell([0, 0.13, 0.08], [0.045, 0.06, 0.06]), c: CREAM, paint: true }], 0.007),
      head: part([{ d: ell([0, 0, 0], [0.06, 0.055, 0.065]), c: red }, { d: cone([0, -0.008, 0.02], [0, -0.015, 0.08], 0.04, 0.02), c: red, k: 0.02 }, nose(0.095, -0.015, 0.011),
        { d: x2(cone([0.035, 0.04, -0.01], [0.045, 0.1, -0.015], 0.018, 0.004)), c: red, fine: 1 }, eyes(0.035, 0.015, 0.047, 0.013)], 0.005), // tufted ears
      tail: part([...chain([[0, 0, 0], [0, 0.1, -0.1], [0, 0.22, -0.13], [0, 0.32, -0.07]], 0.06, 0.085).map((d) => ({ d, c: red, k: 0.03 })), { d: ell([0, 0.34, 0], [0.085, 0.08, 0.09]), c: red, k: 0.04 }], 0.009, 350), // curled over its back
      leg: leg(0.022, 0.016, red, red),
    } },
    // Croacroa's rabid squirrel (user 05/12: « plus joli », seen up close biting): the same red squirrel, plumper, bristling; frowning brows, bulging bloodshot eyes with pin pupils, two big buck teeth, foam at the corners, a wild bushy tail
    enrage: { pose: { hip: 0.12, half: 0.1, wide: 0.065, head: [0.11, 0.3], tail: [0.07, -0.07] }, part: {
      body: part([{ d: ell([0, 0.16, 0], [0.08, 0.08, 0.13]), c: red }, { d: ell([0, 0.18, 0.1], [0.06, 0.064, 0.064]), c: red, k: 0.04 }, { d: ell([0, 0.13, 0.085], [0.05, 0.065, 0.06]), c: CREAM, paint: true },
        ...[[0.012, 0.25, -0.02, 0.24], [-0.02, 0.245, 0.04, -0.3], [0.03, 0.235, 0.09, 0.5], [-0.035, 0.22, -0.08, -0.6], [0.04, 0.215, -0.1, 0.7]].map(([x, y, z, a]) => ({ d: cone([x, y - 0.03, z], [x + Math.sin(a) * 0.03, y + 0.022, z - 0.012], 0.016, 0.003), c: "#A84820", k: 0.012 }))], 0.004, 3000), // the hackles up, uneven; finer than the woods' runners: it is seen a hand from the eye
      head: part([{ d: ell([0, 0, 0], [0.068, 0.062, 0.07]), c: red }, { d: x2(ell([0.036, -0.022, 0.035], [0.04, 0.034, 0.04])), c: red, k: 0.03 }, { d: cone([0, -0.01, 0.02], [0, -0.018, 0.085], 0.042, 0.022), c: red, k: 0.02 },
        { d: ell([0, -0.03, 0.06], [0.03, 0.022, 0.03]), c: CREAM, paint: true }, nose(0.1, -0.012, 0.012),
        { d: x2(cone([0.036, 0.045, -0.012], [0.05, 0.11, -0.02], 0.019, 0.004)), c: red, fine: 1 }, { d: x2(cone([0.048, 0.095, -0.018], [0.056, 0.125, -0.024], 0.008, 0.002)), c: "#5A2A18", fine: 1 }, // tufted ears, dark tips
        { d: ell([0.033, 0.02, 0.05], [0.022, 0.024, 0.017]), c: "#FFF2EC", fine: 1 }, { d: ell([-0.031, 0.017, 0.051], [0.02, 0.021, 0.016]), c: "#FFF2EC", fine: 1 }, // the eyes bulging, not a pair
        { d: x2(ell([0.032, 0.019, 0.066], [0.019, 0.02, 0.004])), c: "#E07070", paint: true, fine: 1 }, { d: ell([0.03, 0.017, 0.067], [0.0055, 0.0055, 0.004]), c: black, paint: true, fine: 1 }, { d: ell([-0.028, 0.02, 0.067], [0.005, 0.005, 0.004]), c: black, paint: true, fine: 1 }, // bloodshot, pin pupils
        { d: cone([0.012, 0.038, 0.066], [0.052, 0.054, 0.05], 0.007, 0.005), c: "#5A2A18", fine: 1 }, { d: cone([-0.01, 0.036, 0.067], [-0.05, 0.05, 0.05], 0.0075, 0.005), c: "#5A2A18", fine: 1 }, // the brows, frowning
        { d: ell([0, -0.036, 0.085], [0.022, 0.011, 0.012]), c: "#3A1018", paint: true }, { d: ell([0.0065, -0.042, 0.095], [0.0058, 0.012, 0.004]), c: "#FFFBEE", fine: 1 }, { d: ell([-0.006, -0.043, 0.095], [0.0056, 0.0125, 0.004]), c: "#FFFBEE", fine: 1 }, // the snarl, two buck teeth
        { d: ball([0.024, -0.034, 0.078], 0.0075), c: "#FFFFFF", fine: 1 }, { d: ball([-0.022, -0.038, 0.08], 0.006), c: "#FFFFFF", fine: 1 }, { d: ball([0.029, -0.042, 0.072], 0.005), c: "#FFFFFF", fine: 1 }], 0.003, 5000), // foam
      tail: part([...chain([[0, 0, 0], [0, 0.1, -0.1], [0, 0.22, -0.13], [0, 0.32, -0.07]], 0.065, 0.09).map((d) => ({ d, c: red, k: 0.03 })), { d: ell([0, 0.35, 0], [0.09, 0.085, 0.095]), c: red, k: 0.04 },
        ...[[0.06, 0.2, -0.16, 0.035], [-0.07, 0.28, -0.1, 0.03], [0.05, 0.38, 0.04, 0.032], [-0.04, 0.12, -0.15, 0.028], [0.0, 0.42, -0.04, 0.03]].map(([x, y, z, r]) => ({ d: ball([x, y, z], r), c: "#B24E24", k: 0.03 }))], 0.005, 2500), // bristling, tufts all over
      leg: part([{ d: cone([0, 0.01, 0], [0, -0.1, 0.005], 0.024, 0.017), c: red }, { d: ell([0, -0.108, 0.018], [0.02, 0.014, 0.03]), c: red, k: 0.015 }, { d: x2(cone([0.008, -0.112, 0.04], [0.01, -0.118, 0.06], 0.004, 0.0015)), c: CREAM, fine: 1 }, { d: cone([0, -0.112, 0.042], [0, -0.118, 0.062], 0.004, 0.0015), c: CREAM, fine: 1 }], 0.0035, 900), // claws
    } },
  };
})();
export const runner = (kind) => quad(RUNNERS[kind].part, RUNNERS[kind].pose);
// the six second weapons' things (user 05/12, the ⭐ powers): baked on their first call (a few tenths of a second at most), then cloned; each faces +z, as the runners
const POUVOIRS = {}, PV = () => {
  const { ell, ball, cone, chain, x2, slab, bake, SMOOTH } = lisse, part = (layers, h, most) => [[bake(layers, h, most), SMOOTH]], black = "#1E1A24", ivory = "#F2E8D0", gum = "#D8687A";
  const tooth = (x, y, z, r) => ({ d: ell([x, y, z], [r, r * 1.2, r * 0.8]), c: "#F8F4EA", k: 0.004, fine: 1 });
  return {
    // Moumoute's wind-up dentures: the joke shop's chattering teeth, the walrus' two tusks hanging from the top, orange shoes, a brass key; the top on its hinge (z -0.05)
    machoire: part([{ d: ell([0, 0, 0.065], [0.075, 0.024, 0.062]), c: gum }, { d: ell([0, -0.012, 0.09], [0.06, 0.012, 0.04]), c: "#B04A5C", paint: true },
      ...[-0.05, -0.028, -0.009, 0.011, 0.03, 0.052].map((x, k) => tooth(x, -0.027, 0.065 + 0.05 * Math.cos(x * 22), 0.011 + (k % 3 === 1 ? 0.002 : 0))),
      { d: x2(cone([0.034, -0.02, 0.105], [0.042, -0.15, 0.118], 0.015, 0.004)), c: ivory, k: 0.006 }], 0.0035, 3000), // the tusks
    mandibule: part([{ d: ell([0, 0, 0.065], [0.072, 0.022, 0.06]), c: gum }, ...[-0.045, -0.024, -0.004, 0.017, 0.04].map((x, k) => tooth(x, 0.024, 0.065 + 0.048 * Math.cos(x * 22), 0.01 + (k % 2) * 0.002)),
      { d: ell([-0.042, -0.035, 0.06], [0.03, 0.018, 0.045]), c: "#E0902A", k: 0.01 }, { d: ell([0.045, -0.036, 0.058], [0.03, 0.017, 0.047]), c: "#E0902A", k: 0.01 }], 0.0035, 3000), // the shoes, not a pair
    cle: part([{ d: cone([0, 0, 0], [0.035, 0, 0], 0.006, 0.006), c: "#B08A30" }, { d: slab(ell([0.05, 0.02, 0], [0.016, 0.028, 0.016]), [0, 0, 1], 0, 0.006), c: "#C8A040", k: 0.004 }, { d: slab(ell([0.05, -0.022, 0], [0.015, 0.026, 0.015]), [0, 0, 1], 0, 0.006), c: "#C8A040", k: 0.004 }], 0.003, 800),
    // Glagla's baby penguins: grey down, a black head with a white mask, frost on the cheeks, a quarter metre
    poussin: part([{ d: ell([0, 0.1, 0], [0.072, 0.092, 0.066]), c: "#A0A6AE" }, { d: ell([0, 0.075, 0.035], [0.05, 0.06, 0.04]), c: "#C4C8CE", paint: true }, { d: ball([0, 0.205, 0.008], 0.056), c: "#2A2A34", k: 0.03 },
      { d: x2(ell([0.024, 0.2, 0.046], [0.026, 0.032, 0.02])), c: "#F4F4F0", paint: true }, { d: x2(ell([0.034, 0.188, 0.044], [0.012, 0.009, 0.01])), c: "#BFE6FF", paint: true },
      { d: x2(ball([0.021, 0.21, 0.058], 0.0085)), c: black, fine: 1 }, { d: x2(ball([0.019, 0.214, 0.065], 0.0028)), c: "#FFFFFF", fine: 1 }, { d: cone([0, 0.195, 0.058], [0, 0.188, 0.082], 0.009, 0.002), c: "#3A3436", k: 0.004, fine: 1 },
      ...[[0, 0.262, -0.004, 0.016], [0.014, 0.258, 0.008, 0.012], [-0.012, 0.256, -0.014, 0.013]].map(([x, y, z, r]) => ({ d: ball([x, y, z], r), c: "#3A3A44", k: 0.008 })), // a tuft on top
      { d: x2(ell([0.03, 0.006, 0.03], [0.022, 0.01, 0.03])), c: "#6A6268", k: 0.01 }], 0.004, 2500),
    aileron: part([{ d: ell([0, -0.045, 0], [0.014, 0.052, 0.03]), c: "#8E949C" }], 0.004, 400),
    // Fenfen's cuddly cactus: a fat saguaro a metre tall, blissful, a pink flower on top, its spines pale; the arms on their shoulders open wide, to close
    cactus: part([{ d: cone([0, 0.05, 0], [0, 0.82, 0], 0.19, 0.16), c: "#6E9E44" }, { d: ball([0, 0.86, 0], 0.15), c: "#6E9E44", k: 0.06 },
      { d: (x, y, z) => (Math.hypot(x, z) * Math.abs(Math.sin(Math.atan2(x, z) * 4.5))) / 4.5 - 0.008, c: "#5A8838", paint: true, fade: 0.012 }, // nine ribs
      { d: x2(ell([0.06, 0.66, 0.155], [0.022, 0.012, 0.012])), c: black, paint: true }, { d: ell([0, 0.58, 0.168], [0.05, 0.022, 0.012]), c: "#5A1E28", paint: true }, // eyes shut in bliss, a smile
      { d: x2(ell([0.105, 0.6, 0.13], [0.03, 0.018, 0.02])), c: "#E89AA0", paint: true }, ...[0, 1.25, 2.5, 3.75, 5].map((a) => ({ d: ell([Math.cos(a) * 0.035, 1.0, Math.sin(a) * 0.035], [0.035, 0.018, 0.035]), c: "#E86AA0", k: 0.01 })), { d: ball([0, 1.01, 0], 0.018), c: "#F8D040", k: 0.005 }], 0.006, 4000), // its spines apart (epine): each planted in the victim leaves the cactus (user 05/12)
    epine: part([{ d: cone([0, -0.01, 0], [0, 0.075, 0], 0.012, 0.002), c: "#F4EEC8", k: 0.002 }], 0.003, 300),
    bras: [-1, 1].map((s) => part([...chain([[0, 0, 0], [s * 0.16, 0.0, 0.02], [s * 0.22, 0.12, 0.1], [s * 0.2, 0.18, 0.2]], 0.075, 0.06).map((d) => ({ d, c: "#6E9E44", k: 0.04 })),
      ...Array.from({ length: 8 }, (_, k) => { const t = k / 7, x = s * (0.08 + t * 0.14), y = 0.02 + t * 0.15, z = t * 0.18; return { d: cone([x, y + 0.06, z], [x, y + 0.11, z + 0.01], 0.008, 0.002), c: "#F4EEC8", k: 0.002 }; })], 0.005, 1500)),
    // Feufeu's spit: a turnspit's rod through the victim, a crank on top; a bed of embers under it (MeshBasic: they glow)
    broche: part([{ d: cone([0, 0, 0], [0, 2.3, 0], 0.02, 0.018), c: "#9A9EA6" }, ...chain([[0, 2.3, 0], [0.16, 2.32, 0], [0.17, 2.32, 0.12]], 0.016, 0.014).map((d) => ({ d, c: "#8A8E96", k: 0.01 })), { d: cone([0.17, 2.32, 0.12], [0.17, 2.42, 0.12], 0.024, 0.022), c: "#6A3A20", k: 0.004 }], 0.008, 1500),
    braises: part([...Array.from({ length: 26 }, (_, k) => { const a = k * 2.4, r = 0.12 + ((k * 0.61) % 0.5); return { d: ell([Math.cos(a) * r, 0.03, Math.sin(a) * r], [0.07 + (k % 3) * 0.015, 0.045, 0.06]), c: "#2A1810", k: 0.02 }; }),
      ...Array.from({ length: 16 }, (_, k) => { const a = k * 3.1 + 0.5, r = 0.1 + ((k * 0.43) % 0.48); return { d: ell([Math.cos(a) * r, 0.06, Math.sin(a) * r], [0.05, 0.04, 0.045]), c: k % 3 ? "#FF6A1A" : "#FFC040", paint: true, fade: 0.03 }; })], 0.02, 2500),
    // Boumboum's cheese avalanche: an alphorn, then wheels of a hard mountain cheese, a wedge missing from some
    meule: part([{ d: cut(cone([-0.06, 0, 0], [0.06, 0, 0], 0.15, 0.15), 0.055), c: "#F0C24A" }, { d: (x, y, z) => Math.abs(Math.hypot(y, z) - 0.15) - 0.012, c: "#C88A2A", paint: true, fade: 0.01 },
      ...[[0.04, 0.05, 0.012], [-0.07, -0.02, 0.016], [0.06, -0.08, 0.01], [-0.02, 0.1, 0.009]].flatMap(([y, z, r]) => [-1, 1].map((sx) => ({ d: ell([sx * 0.056, y * (sx > 0 ? 1 : -1), z], [0.012, r, r]), c: "#C89A30", paint: true, fade: 0.004 })))], 0.005, 2500),
    // the war horn (user 05/12: « style seigneur des anneaux », the call to battle): an ibex's own horn, curled, knotted, three brass bands; the mouthpiece at the origin, the bell ahead and up
    cor: (() => {
      const pts = [[0, 0, 0], [0, -0.01, 0.08], [0, -0.05, 0.25], [0, -0.06, 0.45], [0, -0.02, 0.62], [0, 0.08, 0.76], [0, 0.22, 0.84]], B = [0, 0.3, 0.885], seg = [...pts.slice(1).map((q, k) => [pts[k], q]), [pts[6], B]];
      const anneau = ([P, Q], f, w, R) => { const T = Q.map((v, i) => v - P[i]), n = Math.hypot(...T), M = P.map((v, i) => v + T[i] * f); return (x, y, z) => { const dx = x - M[0], dy = y - M[1], dz = z - M[2]; return Math.max(Math.abs((dx * T[0] + dy * T[1] + dz * T[2]) / n) - w, Math.hypot(dx, dy, dz) - R); }; }; // a ring across the horn at f along a stretch
      return part([...chain(pts, 0.02, 0.075).map((d) => ({ d, c: "#A08A66", k: 0.02 })), { d: cone(pts[6], B, 0.075, 0.13), c: "#8E7856", k: 0.03 },
        ...seg.slice(1, 6).flatMap((sg, k) => [0.2, 0.7].map((f) => ({ d: anneau(sg, f + (k % 2) * 0.1, 0.007, 0.2), c: "#5E4C34", paint: true, fade: 0.006 }))), // the ibex's knots, not evenly spaced
        ...[[seg[0], 0.7, 0.012], [seg[3], 0.5, 0.018], [seg[6], 0.8, 0.022]].map(([sg, f, w]) => ({ d: anneau(sg, f, w, 0.25), c: "#D2A640", paint: true, fade: 0.005 })),
        { d: anneau(seg[6], 1, 0.02, 0.105), c: "#24180E", paint: true, fade: 0.01 }, // the bell's dark mouth
        { d: cone([0, 0.004, -0.035], [0, 0, 0.02], 0.026, 0.018), c: "#D2A640", k: 0.005 }], 0.008, 3000);
    })(),
    // Houhou's tattoo quill: an owl's barred feather, a steel nib for a tip, red with it; the nib at the origin
    plume: part([{ d: cone([0, 0, 0], [0, 0.04, -0.07], 0.002, 0.008), c: "#D0D6DE" }, { d: cone([0, 0.04, -0.07], [0, 0.2, -0.3], 0.006, 0.003), c: "#F4F0E4", k: 0.004 },
      { d: slab(ell([0, 0.13, -0.19], [0.05, 0.11, 0.14]), [0, 0.82, 0.57], 0.13 * 0.82 - 0.19 * 0.57, 0.004), c: "#C8A070", k: 0.004 }, ...[0.08, 0.13, 0.18, 0.23].map((y) => ({ d: (x, yy) => Math.abs(yy - y) - 0.012, c: "#6A4A30", paint: true, fade: 0.008 })),
      { d: ball([0, 0.004, -0.004], 0.006), c: "#B0182A", paint: true, fade: 0.008 }], 0.0025, 3000),
  };
};
const rigged = (build) => () => { POUVOIRS.p ??= PV(); return build(POUVOIRS.p, rig()); };
export const pouvoir = {
  dentier: rigged((P, { g, add }) => { const bas = add(P.mandibule, 0, 0, -0.05), haut = add(P.machoire, 0, 0.03, -0.05), cle = add(P.cle, 0.07, 0.012, 0.02); return { g, haut, bas, cle }; }),
  poussin: rigged((P, { g, add }) => ({ g, ailes: [-1, 1].map((s) => add(P.aileron, s * 0.07, 0.15, 0)), corps: add(P.poussin, 0, 0, 0) })),
  cactus: rigged((P, { g, add }) => {
    const corps = add(P.cactus, 0, 0, 0), up = new THREE.Vector3(0, 1, 0);
    const epines = Array.from({ length: 24 }, (_, k) => { const a = k * 2.39, y = 0.14 + ((k * 0.37) % 0.66), r = 0.185 - y * 0.035, e = add(P.epine, Math.sin(a) * r, y, Math.cos(a) * r, corps); e.quaternion.setFromUnitVectors(up, new THREE.Vector3(Math.sin(a), 0.2, Math.cos(a)).normalize()); return e; });
    return { g, corps, epines: epines.sort((p, q) => q.position.z - p.position.z), bras: [-1, 1].map((s, k) => add(P.bras[k], s * 0.15, 0.48, 0)) }; // the front ones first: those pressed into the victim
  }),
  broche: rigged((P, { g, add }) => { const braises = add(P.braises, 0, 0, 0); braises.traverse((m) => m.isMesh && ((m.material = new THREE.MeshBasicMaterial({ vertexColors: true })), (m.userData.braise = true))); return { g, tige: add(P.broche, 0, 0, 0), braises }; }),
  meule: rigged((P, { g, add }) => ({ g, roue: add(P.meule, 0, 0, 0) })),
  cor: rigged((P, { g, add }) => ({ g, cor: add(P.cor, 0, 0, 0) })),
  plume: rigged((P, { g, add }) => ({ g, plume: add(P.plume, 0, 0, 0) })),
};
// a desert scorpion, half a metre with its tail: a flat amber body, eight legs on pivots (scuttling), two claws (opening), the tail curled over the back, its sting on the tip (raised to strike)
const SCORPION = (() => { // smooth (lisse.js, 02/12)
  const { ell, ball, cone, chain, x2, bake, SMOOTH } = lisse, part = (layers, h, most) => [[bake(layers, h, most), SMOOTH]], amber = "#B07A3A", dark = "#5A3420", black = "#2A1E3A";
  const tube = (pts, r0, r1, c, k = 0.008) => chain(pts, r0, r1).map((d) => ({ d, c, k }));
  return {
    body: part([{ d: ell([0, 0, -0.02], [0.1, 0.04, 0.17]), c: amber }, { d: ell([0, 0.005, 0.15], [0.084, 0.032, 0.07]), c: amber, k: 0.03 },
      ...[-0.1, -0.04, 0.02, 0.08].map((z) => ({ d: ell([0, 0.03, z], [0.09, 0.02, 0.012]), c: "#8A5A2A", paint: true })), { d: x2(ball([0.03, 0.035, 0.19], 0.012)), c: black, fine: 1 }], 0.007), // the plates' seams, the eyes
    leg: [-1, 1].map((s) => part(tube([[0, 0, 0], [s * 0.1, 0.05, 0], [s * 0.17, -0.06, 0]], 0.016, 0.009, dark), 0.005, 250)),
    claw: [-1, 1].map((s) => part([...tube([[0, 0, 0], [s * 0.07, 0.01, 0.07], [s * 0.08, 0.01, 0.13]], 0.02, 0.018, amber), { d: ell([s * 0.08, 0.01, 0.18], [0.034, 0.02, 0.045]), c: dark, k: 0.015 },
      { d: cone([s * 0.065, 0.01, 0.2], [s * 0.05, 0.01, 0.26], 0.013, 0.004), c: dark, k: 0.006 }, { d: cone([s * 0.095, 0.01, 0.2], [s * 0.085, 0.01, 0.25], 0.011, 0.004), c: dark, k: 0.006 }], 0.005, 400)), // the fist, two fingers
    tail: part([...tube([[0, 0, 0], [0, 0.06, -0.1], [0, 0.17, -0.14], [0, 0.26, -0.1], [0, 0.3, -0.02]], 0.035, 0.024, amber), { d: ball([0, 0.3, 0.02], 0.03), c: dark, k: 0.015 },
      { d: cone([0, 0.305, 0.035], [0, 0.25, 0.09], 0.014, 0.002), c: dark, k: 0.006 }], 0.006, 600), // the bulb, the sting
  };
})();
export const scorpion = () => {
  const { g, add } = rig();
  add(SCORPION.body, 0, 0.07, 0);
  const legs = [0.06, 0.02, -0.02, -0.06].flatMap((z) => [0, 1].map((k) => add(SCORPION.leg[k], (k ? 1 : -1) * 0.07, 0.07, z))); // left, right, front to back
  return { g, legs, claws: [0, 1].map((k) => add(SCORPION.claw[k], (k ? 1 : -1) * 0.06, 0.07, 0.14)), tail: add(SCORPION.tail, 0, 0.08, -0.15) };
};
// a mole in its molehill: the heap of earth, the mole rising out of it (velvet black, pink snout and broad pink hands)
const MOLE = (() => {
  const { ell, ball, cone, x2, slab, bake, SMOOTH } = lisse, earth = paint("#6A4A30");
  return {
    hill: [[rough(new THREE.ConeGeometry(0.38, 0.24, 7), 0.04, 26).translate(0, 0.12, 0), earth]], // earth stays the world's
    mole: [[bake([{ d: ell([0, 0, 0], [0.09, 0.1, 0.11]), c: "#3A3040" }, { d: cone([0, -0.005, 0.08], [0, -0.005, 0.165], 0.03, 0.01), c: PINK, k: 0.02 },
      { d: x2(slab(ell([0.085, -0.05, 0.075], [0.045, 0.04, 0.04]), [-0.479, 0.878, 0], -0.085, 0.009)), c: PINK, k: 0.012 }, { d: x2(ball([0.035, 0.03, 0.085], 0.007)), c: "#14101C", fine: 1 }], 0.006), lisse.SMOOTH]], // velvet, the snout, the broad hands, two pin eyes
  };
})();
export const mole = () => {
  const { g, add } = rig();
  add(MOLE.hill, 0, 0, 0);
  return { g, mole: add(MOLE.mole, 0, 0, 0) };
};
// a bird, its wings on shoulder pivots (flapping, gliding, folded): a magpie, black and white with a long blue tail; a pigeon, grey with a sheen on its neck, two dark bars on the wings; a robin, a vulture, an eagle
const BIRDS = (() => { // smooth (lisse.js, 02/12): one body each, the wings thin sheets on a grid fine across (h [x, y, z])
  const { ell, ball, cone, x2, slab, bake, SMOOTH } = lisse, part = (layers, h, most) => [[bake(layers, h, most), SMOOTH]], WING = [0.009, 0.0025, 0.009];
  const legs = (r, c) => ({ d: x2(cone([0.03, -0.05, 0.01], [0.03, -0.15, 0.015], r, r * 0.8)), c, fine: 1 }), eyes = (x, y, z, r) => ({ d: x2(ball([x, y, z], r)), c: "#14101C", fine: 1 });
  const beak = (a, b, r, c) => ({ d: cone(a, b, r, 0.003), c, fine: 1 });
  // a tail: a flat oval tipped by a (radians, + up behind) round its centre
  const tail = (c0, r, a, col) => ({ d: slab(ell(c0, [r[0], r[1], r[1]]), [0, Math.cos(a), Math.sin(a)], Math.cos(a) * c0[1] + Math.sin(a) * c0[2], 0.006), c: col, k: 0.02 });
  // a wing from the shoulder to x = s·len: a thin lens, then paints; fingers: the primaries spread at the tip (vulture, eagle)
  const wing = (s, len, wide, col, paints = [], fingers) => part([{ d: ell([s * len / 2, 0, 0], [len / 2, 0.009, wide]), c: col }, ...paints,
    ...(fingers ? [0, 1, 2].map((f) => { const a = s * (f - 1) * 0.25, x = s * fingers.x, z = fingers.z - f * fingers.z, dx = (fingers.len / 2) * Math.cos(a), dz = -(fingers.len / 2) * Math.sin(a);
      return { d: slab(cone([x - dx, 0, z - dz], [x + dx, 0, z + dz], fingers.w, fingers.w * 0.7), [0, 1, 0], 0, 0.006), c: col, k: 0.02 }; }) : [])], WING, 700);
  const daub = (c0, r, col) => ({ d: ell(c0, r), c: col, paint: true });
  const black = "#1E1A2A", blue = "#2A4A7A", grey = "#9096A8", dove = "#B4B8C6", slate = "#4A4E5A", sheen = "#4E7A6A", brown = "#8A6A48", dark = "#2A1E3A", umber = "#4A3A30", bronze = "#5A3E2A", yellow = "#E8C040";
  return {
    magpie: {
      body: part([{ d: ell([0, 0, 0], [0.081, 0.077, 0.135]), c: black }, { d: ball([0, 0.06, 0.13], 0.06), c: black, k: 0.05 }, tail([0, 0.03, -0.25], [0.04, 0.15], -0.15, blue),
        daub([0, -0.03, -0.01], [0.1, 0.06, 0.075], "#F4F0F0"), beak([0, 0.055, 0.17], [0, 0.05, 0.24], 0.017, black), eyes(0.04, 0.075, 0.16, 0.011), legs(0.008, black)], 0.006),
      wings: [-1, 1].map((s) => wing(s, 0.3, 0.068, black, [daub([s * 0.1, 0, 0.005], [0.06, 0.03, 0.05], "#F4F0F0"), daub([s * 0.27, 0, -0.005], [0.06, 0.03, 0.06], blue)])),
    },
    pigeon: {
      body: part([{ d: ell([0, 0, 0], [0.1, 0.09, 0.135]), c: grey }, { d: ball([0, 0.1, 0.13], 0.055), c: grey, k: 0.06 }, tail([0, 0.02, -0.17], [0.05, 0.08], -0.1, grey),
        daub([0, 0.05, 0.09], [0.07, 0.065, 0.06], sheen), beak([0, 0.1, 0.17], [0, 0.095, 0.21], 0.014, PINK), eyes(0.035, 0.115, 0.16, 0.01), legs(0.01, PINK)], 0.006),
      wings: [-1, 1].map((s) => wing(s, 0.26, 0.072, dove, [daub([s * 0.08, 0, 0], [0.028, 0.03, 0.065], slate), daub([s * 0.16, 0, 0], [0.028, 0.03, 0.065], slate)])),
    },
    robin: { // the countryside's: small, brown, its orange-red breast
      body: part([{ d: ell([0, 0, 0], [0.07, 0.07, 0.084]), c: brown }, { d: ball([0, 0.07, 0.07], 0.05), c: brown, k: 0.04 }, tail([0, 0.04, -0.12], [0.032, 0.06], 0.35, brown),
        daub([0, 0.03, 0.065], [0.062, 0.065, 0.045], "#E0602A"), beak([0, 0.07, 0.11], [0, 0.068, 0.145], 0.01, dark), eyes(0.03, 0.085, 0.1, 0.01), legs(0.006, dark)], 0.005),
      wings: [-1, 1].map((s) => wing(s, 0.16, 0.045, brown)),
    },
    vulture: { size: 2.2, // the desert's: dark brown and broad winged, a white ruff round its bald pink head, wings fingered at the tips
      body: part([{ d: ell([0, 0, 0], [0.1, 0.085, 0.15]), c: umber }, tail([0, 0, -0.18], [0.065, 0.08], 0, umber), { d: ell([0, 0.05, 0.12], [0.066, 0.05, 0.055]), c: "#F4F0F0", k: 0.03 },
        { d: ell([0, 0.075, 0.18], [0.036, 0.036, 0.046]), c: PINK, k: 0.02 }, beak([0, 0.075, 0.215], [0, 0.05, 0.245], 0.013, "#D8C8A0"), eyes(0.025, 0.088, 0.2, 0.007)], 0.006),
      wings: [-1, 1].map((s) => wing(s, 0.42, 0.09, umber, [], { x: 0.47, z: 0.05, len: 0.13, w: 0.018 })),
    },
    eagle: { size: 2, // the mountain's: a golden eagle, dark brown, its nape gold, a hooked yellow beak and yellow feet
      body: part([{ d: ell([0, 0, 0], [0.09, 0.077, 0.135]), c: bronze }, tail([0, 0, -0.19], [0.06, 0.08], 0, bronze), { d: ball([0, 0.06, 0.13], 0.05), c: "#C8963A", k: 0.04 },
        beak([0, 0.065, 0.17], [0, 0.035, 0.215], 0.014, yellow), eyes(0.03, 0.075, 0.155, 0.008), legs(0.012, yellow)], 0.006),
      wings: [-1, 1].map((s) => wing(s, 0.4, 0.075, bronze, [], { x: 0.44, z: 0.04, len: 0.12, w: 0.016 })),
    },
  };
})();
export const bird = (kind) => {
  const { g, add } = rig(), b = BIRDS[kind];
  g.rotation.order = "YXZ";
  g.scale.setScalar(b.size ?? 1);
  add(b.body, 0, 0.15, 0);
  return { g, wings: b.wings.map((w, k) => add(w, (k ? 1 : -1) * 0.06, 0.18, 0)) };
};
// a penguin of the cold, which flies: upright on the ice, its body (a pivot) tipped flat in the air; the flippers on shoulder pivots of their own, hung along its sides on the ground, beating in the air
const PENGUIN = (() => { // smooth (lisse.js, 02/12)
  const { ell, ball, cone, x2, bake, SMOOTH } = lisse, black = "#1E1A2A", white = "#F4F2EE", orange = "#E8863A";
  return {
    body: [[bake([{ d: ell([0, 0, 0], [0.15, 0.24, 0.143]), c: black }, { d: ball([0, 0.3, 0.01], 0.1), c: black, k: 0.08 }, { d: ell([0, -0.02, 0.05], [0.125, 0.2, 0.105]), c: white, paint: true },
      { d: x2(ell([0.06, -0.255, 0.04], [0.03, 0.012, 0.05])), c: orange, k: 0.015 }, { d: cone([0, 0.3, 0.1], [0, 0.29, 0.17], 0.024, 0.004), c: orange, fine: 1 },
      { d: x2(ball([0.05, 0.33, 0.085], 0.02)), c: white, fine: 1 }, { d: x2(ball([0.055, 0.333, 0.1], 0.009)), c: "#14101C", paint: true, fine: 1 }], 0.009), SMOOTH]], // white belly, feet, beak, eyes
    wing: [-1, 1].map((s) => [[bake([{ d: ell([s * 0.12, 0, 0], [0.12, 0.013, 0.045]), c: black }], [0.009, 0.003, 0.009], 400), SMOOTH]]),
  };
})();
export const penguin = () => {
  const { g, add } = rig();
  g.rotation.order = "YXZ";
  return { g, body: add(PENGUIN.body, 0, 0.26, 0), wings: PENGUIN.wing.map((w, k) => add(w, (k ? 1 : -1) * 0.12, 0.44, 0)) };
};
// a butterfly, two-tone wings on a dark body, flat and seen from both sides
const WING = new THREE.ShapeGeometry(new THREE.Shape([[0, 0.02], [0.07, 0.08], [0.11, 0.03], [0.09, -0.04], [0.05, -0.08], [0, -0.03]].map(([x, z]) => new THREE.Vector2(x, z)))).rotateX(Math.PI / 2), SPOT = ball(0.018).scale(1, 0.2, 1).translate(0.07, 0.003, 0.03);
const BUTTERFLIES = [["#F2A8C8", "#6E5A8A"], ["#F6D860", "#2A1E3A"], ["#9AD0F0", "#F2E8D8"], ["#F2E8D8", "#E8A0A0"]].map(([wing, spot]) => ({ wing: paint(wing, { side: THREE.DoubleSide }), spot: paint(spot) }));
const THORAX = lisse.bake([{ d: lisse.cone([0, 0, 0.04], [0, 0, -0.04], 0.008, 0.011), c: "#2A1E3A" }], 0.002, 250);
export const butterfly = (k) => {
  const { g, add } = rig(), c = BUTTERFLIES[k % BUTTERFLIES.length];
  add([[THORAX, lisse.SMOOTH]], 0, 0, 0);
  return { g, wings: [-1, 1].map((s) => { const w = add([[WING, c.wing], [SPOT, c.spot]], 0, 0, 0); w.scale.x = s; return w; }) };
};
// a dragonfly, 8 cm: a long thin teal body, big dark eyes, four glassy wings on one pivot each (a blur of beats); a bee, a fat striped yellow ball, two white wings
const GLASS = paint("#DDEFF4", { side: THREE.DoubleSide, transparent: true, opacity: 0.55 });
const DRAGON = { body: [[lisse.bake([...lisse.chain([[0, 0, 0.03], [0, 0, -0.02], [0, 0.005, -0.09]], 0.009, 0.004).map((d) => ({ d, c: "#2FA8B0", k: 0.004 })), { d: lisse.x2(lisse.ball([0.007, 0.003, 0.04], 0.008)), c: "#2A1E3A", k: 0.003 }], 0.0018, 400), lisse.SMOOTH]], wing: [[new THREE.PlaneGeometry(0.075, 0.016).rotateX(-Math.PI / 2).translate(0.04, 0, 0), GLASS]] }; // smooth body, glass wings
export const dragonfly = () => { const { g, add } = rig(); add(DRAGON.body, 0, 0, 0); return { g, wings: [[-1, 0.012], [1, 0.012], [-1, -0.004], [1, -0.004]].map(([s, z]) => { const w = add(DRAGON.wing, 0, 0.004, z); w.scale.x = s; return w; }) }; };
const BEE = { body: [[lisse.bake([{ d: lisse.ell([0, 0, 0], [0.016, 0.0145, 0.021]), c: "#F2C230" }, ...[-0.006, 0.006].map((o) => ({ d: lisse.slab(lisse.ell([0, 0, 0], [0.0168, 0.0152, 0.0215]), [0, 0, 1], o, 0.0022), c: "#2A1E3A" }))], 0.0015, 700), lisse.SMOOTH]], // smooth, two dark rings (a paint's fade is wider than a bee's band)
  wing: [[new THREE.CircleGeometry(0.012, 6).scale(1.4, 0.8, 1).rotateX(-Math.PI / 2).translate(0.014, 0, 0), paint("#F4F8FA", { side: THREE.DoubleSide, transparent: true, opacity: 0.7 })]] };
export const bee = () => { const { g, add } = rig(); add(BEE.body, 0, 0, 0); return { g, wings: [-1, 1].map((s) => { const w = add(BEE.wing, 0, 0.014, 0); w.scale.x = s; return w; }) }; };
// a fish, half a metre, facing +z: a plump body, a dorsal fin on its back, a forked tail on a pivot (beating); a koi, orange and white, the town canal's; a carp, bronze, the pond's; a trout, olive spotted, a pink stripe, the rivers'
const FISH = Object.fromEntries(Object.entries({ koi: ["#E8682A", "#F4F0E8"], carp: ["#8A6A3A", "#C8A060"], trout: ["#6E7A4E", "#E09AA0"] }).map(([kind, [skin, mark]]) => { // smooth (lisse.js, 02/12)
  const { ell, ball, cone, x2, slab, bake, SMOOTH } = lisse;
  return [kind, {
    body: [[bake([{ d: ell([0, 0, 0], [0.08, 0.09, 0.24]), c: skin }, { d: slab(ell([0, 0.1, 0.02], [0.04, 0.055, 0.08]), [1, 0, 0], 0, 0.006), c: skin, k: 0.02 }, // the dorsal fin
      { d: x2(slab(ell([0.08, -0.05, 0.1], [0.045, 0.02, 0.03]), [-0.389, 0.921, 0], -0.0772, 0.005)), c: skin, k: 0.015 }, // the side fins
      { d: ell([0, kind === "trout" ? 0 : 0.05, kind === "koi" ? 0.08 : 0], [0.065, 0.04, 0.11]), c: mark, paint: true }, ...(kind === "trout" ? [{ d: x2(ell([0.08, 0, 0], [0.03, 0.012, 0.2])), c: mark, paint: true }] : []), // the koi's patch, the carp's back, the trout's stripe
      { d: x2(ball([0.045, 0.02, 0.18], 0.014)), c: "#14101C", fine: 1 }], 0.008), SMOOTH]],
    tail: [[bake([1, -1].map((s) => ({ d: slab(cone([0, 0, 0.01], [0, s * 0.08, -0.12], 0.022, 0.03), [1, 0, 0], 0, 0.005), c: skin, k: 0.02 })), [0.0025, 0.007, 0.007], 500), SMOOTH]], // forked
  }];
}));
export const fish = (kind) => { const { g, add } = rig(), f = FISH[kind]; add(f.body, 0, 0, 0); return { g, tail: add(f.tail, 0, 0, -0.2) }; };

// a market stall: a wooden table on four posts under a striped awning, fruit on the table
export const stall = (scene, x, z, ry, colour) => {
  const g = new THREE.Group(), add = (geometry, material, px, py, pz) => { const m = new THREE.Mesh(geometry, typeof material === "string" ? paint(material) : material); m.position.set(px, py, pz); m.castShadow = m.receiveShadow = true; g.add(m); return m; };
  add(B(2.6, 0.12, 1.2, 0.04), WOOD, 0, 0.9, 0);
  add(B(2.4, 0.8, 1.0, 0.06), shade(WOOD, -0.2), 0, 0.42, 0);
  for (const [px, pz] of [[-1.25, -0.6], [1.25, -0.6], [-1.25, 0.6], [1.25, 0.6]]) add(B(0.12, 2.5, 0.12, 0.03), WOOD, px, 1.25 + (pz > 0 ? -0.15 : 0), pz);
  const stripes = canvasTexture(64, 64, (c, w) => { c.fillStyle = "#F6F0E4"; c.fillRect(0, 0, w, w); c.fillStyle = colour; for (let k = 0; k < w; k += 16) c.fillRect(k, 0, 8, w); });
  add(new RoundedBoxGeometry(3, 0.06, 1.9, 2, 0.025), paint(0xffffff, { map: stripes, flatShading: false }), 0, 2.45, 0.1).rotation.x = 0.16;
  for (let f = 0; f < 7; f++) add(ball(0.16, 1), ["#E0B050", "#C8643C", OLIVE, PINK][f % 4], -1 + f * 0.33, 1.08, (hash(f, 3) - 0.5) * 0.5);
  g.position.set(x, 0, z);
  g.rotation.y = ry;
  scene.add(g);
};

// the market's fountain: a plinth step, a basin of pink stones in two courses under a coping, a column ringed in violet, a scalloped bowl pouring four streams; the water rippling, tiny water lilies drifting round, ivy spilling over the rims; the coping and the plinth stand in solids, to step on
const pool = (r, y, hits, time) => { // a round sheet of water: slow swell, rings spreading from where the water falls, foam there and along the rim
  const m = new THREE.ShaderMaterial({ fog: true, uniforms: { ...THREE.UniformsUtils.clone(THREE.UniformsLib.fog), time, R: { value: r }, hits: { value: hits.map(([x, z]) => new THREE.Vector2(x, z)) } },
    vertexShader: `#include <fog_pars_vertex>
varying vec2 vP; void main() { vP = position.xz; vec4 mvPosition = modelViewMatrix * vec4(position, 1.0); gl_Position = projectionMatrix * mvPosition;
#include <fog_vertex>
}`,
    fragmentShader: `#include <fog_pars_fragment>
uniform float time, R; uniform vec2 hits[4]; varying vec2 vP;
void main() {
  float r = length(vP), w = 0.0, f = 0.0;
  for (int i = 0; i < 4; i++) { float d = length(vP - hits[i]); w += sin(d * 12.0 - time * 5.0) * exp(-d * 1.4); f += exp(-d * d * 30.0); }
  float s = sin(vP.x * 2.3 + time * 0.9 + 1.5 * sin(vP.y * 1.7 + time * 0.5)) + sin(vP.y * 2.9 - time * 0.7 + 1.5 * sin(vP.x * 2.1 - time * 0.4)), band = 0.6 * w + 0.25 * s;
  vec3 c = mix(vec3(0.09, 0.40, 0.48), vec3(0.30, 0.70, 0.68), 0.25 + 0.55 * smoothstep(0.0, R, r) + 0.06 * s);
  c += vec3(0.08, 0.13, 0.11) * smoothstep(0.3, 0.45, band); // lighter bands, drawn rather than shaded
  c = mix(c, vec3(0.93, 0.98, 0.97), clamp(0.75 * smoothstep(0.8, 0.95, band) + 0.8 * f + 0.55 * smoothstep(R - 0.15, R, r), 0.0, 1.0));
  gl_FragColor = vec4(c, 1.0);
#include <fog_fragment>
}` });
  const mesh = new THREE.Mesh(new THREE.CircleGeometry(r, 40).rotateX(-Math.PI / 2).translate(0, y, 0), m);
  mesh.receiveShadow = true;
  return mesh;
};
const streamTexture = canvasTexture(64, 32, (g, w, h) => { // pale water, white dashes along the fall
  g.fillStyle = "#9EDCD6";
  g.fillRect(0, 0, w, h);
  for (let k = 0; k < 26; k++) { g.fillStyle = hash(k, 61) < 0.6 ? "#F4FCFA" : "#5FC2C0"; g.fillRect(hash(k, 62) * w, hash(k, 63) * h, 6 + hash(k, 64) * 18, 2 + hash(k, 65) * 3); }
});
export const fountain = (scene, { solids, stones, props }) => {
  const time = { value: 0 }, ring = (n, turn, f) => Array.from({ length: n }, (_, k) => f(((k + turn) / n) * Math.PI * 2, k)); // turn, in steps: the courses stagger
  ticks.push((dt) => (time.value += dt));
  // the stones: the plinth step, two courses of the basin's wall, the coping on top, each a little rough, each its own shade
  for (const [n, r, turn, y, h, d, colour, seed] of [[24, 5.25, 0, 0, 0.16, 0.8, "#CFC8BA", 50], [20, 4.4, 0, 0.15, 0.24, 0.86, PINK, 51], [20, 4.4, 0.5, 0.39, 0.24, 0.86, shade(PINK, -0.06), 52], [20, 4.4, 0.25, 0.62, 0.2, 1.08, "#F2B8B0", 53]]) { // shortcut: shades rather than a painted texture; stone textures on these if the shades read too plain
    ring(n, turn, (a, k) => stones.push([place(Math.cos(a) * r, y + h / 2, Math.sin(a) * r, (2 * Math.PI * r) / n + 0.06, h, d * (0.96 + hash(k, seed) * 0.08), -a - Math.PI / 2 + (hash(seed, k) - 0.5) * 0.05), shade(colour, (hash(k, seed + 7) - 0.5) * 0.26)]));
  }
  // the column and the bowl, its edge scalloped in eight, a violet ring and finial; the bowl's profile runs out under it, round its lip, back in over its floor, so every face looks out
  const bowl = lathe([[0.22, 2.25], [0.6, 2.36], [1.2, 2.55], [1.6, 2.72], [1.8, 2.86], [1.74, 2.95], [1.56, 2.93], [1.3, 2.83], [0.2, 2.76]], 24), b = bowl.attributes.position;
  for (let k = 0; k < b.count; k++) { const x = b.getX(k), z = b.getZ(k), r = Math.hypot(x, z), s = r > 1.5 ? 1 + 0.06 * Math.cos(8 * Math.atan2(z, x)) : 1; b.setX(k, x * s); b.setZ(k, z * s); }
  bowl.computeVertexNormals();
  for (const [geometry, material] of [
    [lathe([[0.78, 0.15], [0.78, 0.3], [0.58, 0.42], [0.5, 0.58], [0.36, 0.74], [0.3, 1.3], [0.33, 1.95], [0.42, 2.08], [0.3, 2.2], [0.26, 2.4]], 12), paint("#CFC8BA")],
    [C(0.37, 0.37, 0.12, 12).translate(0, 1.32, 0), paint(VIOLET)],
    [bowl, paint(PINK)],
    [lathe([[0.3, 2.7], [0.22, 2.9], [0.11, 3.3], [0.18, 3.38], [0.12, 3.45]], 10), paint(VIOLET)],
    [ball(0.2, 1).translate(0, 3.6, 0), paint(VIOLET)],
  ]) { const m = new THREE.Mesh(geometry, material); m.castShadow = m.receiveShadow = true; scene.add(m); }
  // the water: the basin's and the bowl's, the four streams falling from the bowl's scallops into the basin, rings where they land
  const spouts = ring(4, 0.25, (a) => a), land = spouts.map((a) => [Math.cos(a) * 2.7, Math.sin(a) * 2.7]);
  for (const o of [pool(4.0, 0.5, land, time), pool(1.5, 2.87, ring(4, 0, (a) => [Math.cos(a) * 0.35, Math.sin(a) * 0.35]), time)]) { o.userData.cat = "eau"; scene.add(o); }
  const fall = paint(0xffffff, { map: flowing(streamTexture, -1.6, 0), transparent: true, opacity: 0.85, roughness: 0.2, flatShading: false });
  for (const a of spouts) {
    const at = (r, y) => new THREE.Vector3(Math.cos(a) * r, y, Math.sin(a) * r);
    scene.add(new THREE.Mesh(new THREE.TubeGeometry(new THREE.QuadraticBezierCurve3(at(1.72, 2.86), at(2.3, 2.97), at(2.7, 0.5)), 14, 0.07, 6), fall));
  }
  // tiny water lilies drifting slowly round the column, a few in flower
  const pad = new THREE.CircleGeometry(1, 10, 0.4, Math.PI * 2 - 0.4).rotateX(-Math.PI / 2), lilies = new THREE.Group(), pads = [[], []], flowers = [];
  for (let k = 0; k < 18; k++) {
    const a = hash(k, 70) * Math.PI * 2, r = 1.2 + hash(k, 71) * 2.4, s = 0.1 + hash(k, 72) * 0.16, x = Math.cos(a) * r, z = Math.sin(a) * r;
    pads[k % 2].push(pad.clone().scale(s, 1, s).rotateY(hash(k, 73) * 6.3).translate(x, 0.52, z));
    if (hash(k, 74) < 0.35) flowers.push(...[0, 1, 2, 3, 4].map((p) => C(0.0, 0.05, 0.09, 3).rotateZ(0.6).translate(0.045, 0, 0).rotateY(p * 1.26).translate(x, 0.56, z)), ball(0.03).translate(x, 0.585, z));
  }
  for (const [list, colour] of [[pads[0], "#4E7A2E"], [pads[1], "#6E9A3A"], [flowers, "#F6C8D8"]]) lilies.add(new THREE.Mesh(mergeGeometries(list.map(solid)), paint(colour, { side: THREE.DoubleSide })));
  lilies.userData.moves = true; // batch(): it turns
  ticks.push((dt) => (lilies.rotation.y += dt * 0.03));
  scene.add(lilies);
  // ivy spilling over the rims: strands down the basin's outside, tufts along its coping, a few down into the water and off the bowl's lip
  const leaf = (x, y, z, k, ry) => props.push([hash(k, 80) < 0.5 ? "ivy" : "ivy2", x, y, z, 0.7 + 0.5 * hash(k, 81), ry]);
  for (const [n, r0, top, low, seed] of [[10, 4.96, 0.8, 0.1, 90], [6, 3.86, 0.78, 0.5, 91], [4, 1.84, 2.92, 2.45, 92]]) {
    for (let s = 0; s < n; s++) {
      const a0 = hash(s, seed) * Math.PI * 2, long = low + (top - low) * hash(s, seed + 1) * 0.4;
      for (let y = top, k = 0; y > long; y -= 0.09, k++) for (let e = 0; e < 3; e++) { const a = a0 + ((hash(k * 3 + e, s + seed) - 0.5) * 0.8 * (1 - (0.6 * (top - y)) / (top - low))) / r0; leaf(Math.cos(a) * r0, y + (hash(e, k + s) - 0.5) * 0.06, Math.sin(a) * r0, k * 3 + e + s * 31, Math.PI / 2 - a + (hash(s + e, k + seed) - 0.5) * 0.7); }
      if (r0 > 4) for (let k = 0; k < 10; k++) { const a = a0 + ((hash(k, s + seed + 2) - 0.5) * 2.2) / r0, r = 4.5 + hash(k, s + seed + 3) * 0.42; leaf(Math.cos(a) * r, 0.84, Math.sin(a) * r, k + s * 17 + 5, Math.PI / 2 - a + (hash(k, s) - 0.5) * 1.2); }
    }
  }
  for (const [n, r, y] of [[24, 5.25, 0.16], [16, 4.4, 0.82]]) ring(n, 0, (a) => solids.push({ x0: Math.cos(a) * r - 0.55, z0: Math.sin(a) * r - 0.55, x1: Math.cos(a) * r + 0.55, z1: Math.sin(a) * r + 0.55, y })); // shortcut: the round plinth and rim as squares, enough to walk on
  solids.push({ x0: -0.5, z0: -0.5, x1: 0.5, z1: 0.5, y: 3.75 });
};

// the blocks' unit rounded box stretched by its instance: in the vertex shader, its flat middle (|p| < 0.25) takes the length and the rounded quarter at each end keeps 8 cm, so a long cornice and a thin stair cap round alike (the shadows keep sharp corners, a few cm)
const roundedBlocks = (m, r = 0.08, key = "rounded-blocks") => Object.assign(m, {
  onBeforeCompile: (s) => { s.vertexShader = s.vertexShader.replace("#include <begin_vertex>", `#include <begin_vertex>
#ifdef USE_INSTANCING
{ vec3 S = vec3(length(instanceMatrix[0].xyz), length(instanceMatrix[1].xyz), length(instanceMatrix[2].xyz)), bm = min(vec3(${r}), S * 0.25), a = abs(transformed), inner = 0.5 * S - bm;
  transformed = sign(transformed) * mix(a * 4.0 * inner, inner + (a - 0.25) * 4.0 * bm, step(0.25, a)) / S; }
#endif`); },
  customProgramCacheKey: () => key,
});
// all the instanced pieces at once: the stones (kerbs, coping, plinths, quoins) and the props, one mesh per part
const VEG = new Set(["bush", "shrub", "tuft", "tree", "pine", "agave", "log", "fronds", "fungus", "planter", "ivy", "palm", "deadtree", "deadpalm", "stump", "branch", "twig", "mushroom", "cactus", "fir", "stripetree", "bareshrub", "budtree", "birch", "bulbtree", "giant", "pot", "moss", "flowers", "rush", "bracken", "dry", "patch"]);
export const build = (scene, { props, stones, blocks }) => {
  const lod = !globalThis.location?.search.includes("lod=0"), far = (m) => (lod ? [FAR_BOX, m] : null); // ?lod=0: every stone rounded, to compare
  const sm = roundedBlocks(paint(0xffffff), 0.12, "rounded-stones"), bm = roundedBlocks(paint(0xffffff));
  instances(scene, STONES, sm, stones, true, BOX, far(sm));
  if (blocks.length) instances(scene, solid(new RoundedBoxGeometry(1, 1, 1, 1, 0.25)), bm, blocks, true, BOX, far(bm));
  const by = new Map();
  for (const p of props) (by.get(p[0]) ?? by.set(p[0], []).get(p[0])).push(p);
  for (const [name, list] of by) for (const [n, p] of PROPS[name].entries()) {
    const n0 = chunks.length;
    instances(scene, p.geometry, paint(0xffffff, p.extra), list.map(([, x, y, z, s, ry], k) => [place(x, y, z, s, s, s, ry), shade(p.colour, (hash(k, n + 40) - 0.5) * 0.16)]), name !== "mat");
    if (VEG.has(name)) for (const m of chunks.slice(n0)) m.userData.cat = "veg"; // the debug's perf panel
  }
};

// the whole world smooth-shaded (user 02/12: « les batiments, le sol, les falaises tout »): every flat-shaded mesh gets normals rounded below a fold of `crease`, so cliffs' flutes,
// rocks and clouds read round while a house's corners (90°) stay crisp; geometries and materials shared stay shared. Before bakeAO: it patches the materials it finds.
const blend = (g) => { // a rock's colours averaged where its faces meet: the columns and strata fade into each other instead of tiling in flat facets
  const p = g.attributes.position, c = g.attributes.color, sums = new Map(), key = (i) => `${Math.round(p.getX(i) * 100)},${Math.round(p.getY(i) * 100)},${Math.round(p.getZ(i) * 100)}`;
  if (!c) return g;
  for (let i = 0; i < p.count; i++) { const k = key(i), s = sums.get(k) ?? sums.set(k, [0, 0, 0, 0]).get(k); s[0] += c.getX(i); s[1] += c.getY(i); s[2] += c.getZ(i); s[3]++; }
  for (let i = 0; i < p.count; i++) { const s = sums.get(key(i)); c.setXYZ(i, s[0] / s[3], s[1] / s[3], s[2] / s[3]); }
  return g;
};
// toCreasedNormals leaves 3 vertices per triangle: shared again (02/12, soudure.js), a stone's 324 shaded vertices become 56, the whole world 2.2 M → 0.6 M, the GPU 9.5 → 8.2 ms
// at the fountain (?index=0 to compare)
export const weld = (g) => {
  const at = Object.entries(g.attributes);
  if (NO_INDEX || g.index || Object.keys(g.morphAttributes).length || at.some(([, a]) => a.isInstancedBufferAttribute || a.isInterleavedBufferAttribute)) return g;
  const { keep, remap } = souder(at.map(([, a]) => [a.array, a.itemSize]), g.attributes.position.count), out = new THREE.BufferGeometry();
  for (const [name, a] of at) {
    const s = a.itemSize, arr = new a.array.constructor(keep.length * s);
    keep.forEach((i, k) => arr.set(a.array.subarray(i * s, (i + 1) * s), k * s));
    out.setAttribute(name, new THREE.BufferAttribute(arr, s, a.normalized));
  }
  out.setIndex(new THREE.BufferAttribute(keep.length > 65535 ? remap : Uint16Array.from(remap), 1));
  for (const gr of g.groups) out.addGroup(gr.start, gr.count, gr.materialIndex); // a non-indexed group counts vertices: the same numbers in the index
  return out;
};
const NO_INDEX = globalThis.location?.search.includes("index=0");
export const smoothWorld = (scene, crease = 1.22) => {
  const gs = new Map(), ms = new Map(), t0 = performance.now();
  const mat = (m) => (!m?.flatShading ? m : ms.get(m) ?? ms.set(m, Object.assign(m.clone(), { flatShading: false, onBeforeCompile: m.onBeforeCompile, customProgramCacheKey: m.customProgramCacheKey })).get(m));
  scene.traverse((o) => {
    if (!o.isMesh || o.userData.flat || ![o.material].flat().some((m) => m?.flatShading)) return;
    const k = o.userData.crease ?? crease, key = o.geometry;
    if (!gs.has(key)) gs.set(key, new Map());
    const by = gs.get(key);
    if (!by.has(k)) by.set(k, weld(o.userData.rock ? blend(toCreasedNormals(o.geometry.clone(), 2.2)) : toCreasedNormals(o.geometry.clone(), k)));
    o.geometry = by.get(k);
    o.material = Array.isArray(o.material) ? o.material.map(mat) : mat(o.material);
  });
  console.log(`world smoothed in ${Math.round(performance.now() - t0)} ms`);
};

// ---- the still decor in few draws (02/12): paint() makes a material per call, so a market stall's 14 pieces were 14 draws, and as many again in the shadow pass.
// Meshes that never move, with alike materials (same kind, colour, textures, settings), are merged in world space, one mesh per 64 m block (culling kept). What moves, glows,
// is see-through, mirrored or carries userData of its own stays apart (a mover says so with userData.moves). After smoothWorld (final normals), before bakeAO (it patches what it finds).
const KEEP = new Set(["rock", "crease", "flat"]), MP = ["type", "flatShading", "roughness", "metalness", "opacity", "side", "vertexColors", "alphaTest", "depthWrite", "depthTest", "polygonOffset", "polygonOffsetFactor", "polygonOffsetUnits", "fog", "wireframe"];
const TEX = ["map", "normalMap", "roughnessMap", "metalnessMap", "aoMap", "emissiveMap", "alphaMap", "bumpMap", "envMap", "lightMap", "displacementMap"];
const UNFOLD = +(new URLSearchParams(globalThis.location?.search).get("unfold") ?? 2000); // vertices, all copies together; ?unfold=0 to compare, ?unfold=N to try another bound
export const batch = (scene) => {
  const t0 = performance.now(), base = THREE.Material.prototype.onBeforeCompile, draw = THREE.Object3D.prototype.onBeforeRender;
  const ok = (o, cat = false) => Object.keys(o.userData).every((k) => KEEP.has(k) || (cat && k === "cat")) && o.visible && o.layers.mask === 1 && o.onBeforeRender === draw;
  const still = (o) => ok(o) && (o.isMesh ? !o.isInstancedMesh && !o.isSkinnedMesh && o.frustumCulled && !Object.keys(o.geometry.morphAttributes).length && [o.material].flat().every((m) => !m.transparent)
    : (o.isGroup || o.type === "Object3D") && o.children.length > 0 && o.children.every(still));
  const mkey = (m) => (!m.isMeshStandardMaterial || m.onBeforeCompile !== base || m.emissive.getHex() ? m.uuid : [...MP.map((k) => m[k]), m.color.getHex(), ...TEX.map((k) => m[k]?.uuid)].join("|")); // a glow may be breathed on (desert): kept to itself
  const gkey = (g) => `${!!g.index}|${Object.keys(g.attributes).sort().map((n) => `${n}${g.attributes[n].itemSize}${g.attributes[n].array.constructor.name}${g.attributes[n].normalized ? "n" : ""}`)}`;
  const part = (g, { start, count }) => { // one material's share of a multi-material geometry
    if (g.index) { const s = new THREE.BufferGeometry(); for (const [n, a] of Object.entries(g.attributes)) s.setAttribute(n, a); s.setIndex(new THREE.BufferAttribute(g.index.array.slice(start, start + count), 1)); return s; }
    const s = new THREE.BufferGeometry(); for (const [n, a] of Object.entries(g.attributes)) s.setAttribute(n, new THREE.BufferAttribute(a.array.slice(start * a.itemSize, (start + count) * a.itemSize), a.itemSize, a.normalized)); return s;
  };
  const buckets = new Map(), box = new THREE.Box3(), c = new THREE.Vector3();
  const put = (block, o, g, m) => { const k = `${block}|${mkey(m)}|${gkey(g)}|${o.castShadow}|${o.receiveShadow}|${o.userData.cat ?? ""}`; (buckets.get(k) ?? buckets.set(k, { m, shadow: [o.castShadow, o.receiveShadow], cat: o.userData.cat, list: [] }).get(k)).list.push([o, g]); };
  // the instanced props with few vertices in all (a lamp, a crate, three tufts): one draw each was dear for so little; unfolded, each copy its own colour in its vertices,
  // into the block's merge (02/12; BatchedMesh tried: on ANGLE Metal each copy is a draw of its own, the GPU 8.5 → 17 ms). Instanced, all its copies lie in one 64 m block
  const vc = new Map(), col = new THREE.Color();
  const tint = (m) => vc.get(m) ?? vc.set(m, m.vertexColors ? m : Object.assign(m.clone(), { vertexColors: true })).get(m);
  const small = (o) => ok(o, true) && o.frustumCulled && !Array.isArray(o.material) && !o.material.transparent && mkey(o.material) !== o.material.uuid && o.count * o.geometry.attributes.position.count <= UNFOLD
    && !Object.keys(o.geometry.morphAttributes).length && Object.values(o.geometry.attributes).every((a) => !a.isInstancedBufferAttribute && !a.isInterleavedBufferAttribute);
  for (const top of scene.children) {
    if (top.isInstancedMesh && small(top)) {
      top.updateMatrixWorld(true);
      const mats = Array.from({ length: top.count }, (_, i) => { const w = new THREE.Matrix4(); top.getMatrixAt(i, w); return w.premultiply(top.matrixWorld); });
      if (mats.some((w) => w.determinant() < 0)) continue;
      const g0 = top.geometry, from = g0.attributes.color, n = g0.attributes.position.count, block = `${Math.floor(top.boundingSphere.center.x / CHUNK)},${Math.floor(top.boundingSphere.center.z / CHUNK)}`;
      mats.forEach((w, i) => {
        if (top.instanceColor) top.getColorAt(i, col); else col.setRGB(1, 1, 1);
        const g = g0.clone(), a = new Float32Array(n * 3);
        for (let v = 0; v < n; v++) { a[v * 3] = col.r * (from ? from.getX(v) : 1); a[v * 3 + 1] = col.g * (from ? from.getY(v) : 1); a[v * 3 + 2] = col.b * (from ? from.getZ(v) : 1); }
        g.setAttribute("color", new THREE.BufferAttribute(a, 3));
        put(block, { matrixWorld: w, castShadow: top.castShadow, receiveShadow: top.receiveShadow, userData: top.userData, src: top }, g, tint(top.material));
      });
      continue;
    }
    if (!still(top)) continue;
    top.updateMatrixWorld(true);
    box.setFromObject(top).getCenter(c);
    const block = `${Math.floor(c.x / CHUNK)},${Math.floor(c.z / CHUNK)}`;
    top.traverse((o) => {
      if (!o.isMesh || o.matrixWorld.determinant() < 0) return; // mirrored: its faces would turn inside out once baked
      const items = Array.isArray(o.material) ? o.geometry.groups.map((gr) => [part(o.geometry, gr), o.material[gr.materialIndex]]) : [[o.geometry, o.material]];
      for (const [g, m] of items) put(block, o, g, m);
    });
  }
  const done = new Set(), alone = []; // the meshes merged (in whole or in part), the pieces left on their own
  const add = (g, m, [cast, receive], name, cat) => {
    const mesh = new THREE.Mesh(g, m);
    Object.assign(mesh, { castShadow: cast, receiveShadow: receive, name, boundingSphere: g.computeBoundingSphere() ?? g.boundingSphere }); // in world space: the fog's culling (chunks) reads it as an InstancedMesh's
    if (cat) mesh.userData.cat = cat;
    scene.add(mesh);
    chunks.push(mesh);
  };
  const world = ([o, g]) => { const w = g.clone().applyMatrix4(o.matrixWorld); w.clearGroups(); return w; };
  let before = 0, after = 0;
  for (const { m, shadow, cat, list } of buckets.values()) {
    const merged = list.length > 1 && mergeGeometries(list.map(world));
    if (!merged) { alone.push(...list.map((e) => [e, m, shadow, cat])); continue; }
    add(merged, m, shadow, "batch", cat);
    before += list.length; after++;
    for (const [o] of list) done.add(o.src ?? o);
  }
  for (const [e, m, shadow, cat] of alone) if (done.has(e[0])) add(world(e), m, shadow, "batch-rest", cat); // (an unfolded copy is never left alone: its mesh's copies share one bucket) // a multi-material mesh merged in part: its other parts each on their own, else drawn twice
  const tops = new Set([...done].map((o) => { while (o.parent !== scene) o = o.parent; return o; }));
  for (const o of done) o.removeFromParent();
  for (let k = chunks.length; k--; ) if (done.has(chunks[k])) chunks.splice(k, 1);
  for (const top of tops) { let left = false; top.traverse((o) => { if (o.isMesh) left = true; }); if (!left) top.removeFromParent(); } // a stall's group, emptied
  console.log(`still decor batched in ${Math.round(performance.now() - t0)} ms: ${before} pieces in ${after} meshes`);
};

// ---- ambient occlusion, baked once instead of a screen pass each frame: the scene's heights seen from above, then for each texel how much the heights around rise over it.
// Every standard material then reads it: a surface facing up takes its texel's; a wall, the ground's at its foot, fading up a couple of metres; what is under a roof, a canopy or a bridge, darker the lower the cover.
const AO_GLSL = `{
  vec3 n = inverseTransformDirection(normal, viewMatrix);
  vec2 q = vAoW.xz + n.xz * 0.3, uv = vec2((q.x - aoBox.x) * aoBox.z, 1. - (q.y - aoBox.y) * aoBox.w);
  float o = 1.;
  if (uv == clamp(uv, 0., 1.)) {
    vec2 s = texture(aoBaked, uv).rg;
    o = vAoW.y < s.y - 0.4 ? mix(0.55, 0.9, smoothstep(0.5, 6., s.y - vAoW.y)) : mix(s.x, 1., smoothstep(0., 2., vAoW.y - s.y));
  }
  vec3 tint = aoCold.a > 0. && -vAoW.z > max(55., abs(vAoW.x)) ? aoCold.rgb : aoTint; // the cold's wedge, north of the centre between the diagonals, has its own
  vec3 f = mix(tint, vec3(1.), clamp(1. - (1. - o) * aoK, 0., 1.)); // the dark of the nooks, towards a colour
  reflectedLight.indirectDiffuse *= f;
  reflectedLight.directDiffuse *= mix(vec3(1.), f, 0.4);
}`;
export const bakeAO = (renderer, scene, x0, z0, x1, z1, { ppm = 8, strength = 2, tint = 0x5a2e24, cold } = {}) => {
  const w = Math.round((x1 - x0) * ppm), h = Math.round((z1 - z0) * ppm);
  const heights = new THREE.WebGLRenderTarget(w, h, { type: THREE.HalfFloatType, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter });
  const baked = new THREE.WebGLRenderTarget(w, h, { type: THREE.HalfFloatType, depthBuffer: false });
  const top = new THREE.OrthographicCamera(x0, x1, -z0, -z1, 1, 400); // from above, north up
  top.position.set(0, 200, 0);
  top.up.set(0, 0, -1);
  top.lookAt(0, 0, 0);
  top.updateMatrixWorld();
  const height = new THREE.ShaderMaterial({
    side: THREE.DoubleSide,
    vertexShader: `varying float vY;
void main() {
  vec4 w = vec4(position, 1.0);
  #ifdef USE_INSTANCING
  w = instanceMatrix * w;
  #endif
  w = modelMatrix * w;
  vY = w.y;
  gl_Position = projectionMatrix * viewMatrix * w;
}`,
    fragmentShader: "varying float vY; void main() { gl_FragColor = vec4(vY, 0.0, 0.0, 1.0); }",
  });
  const bg = scene.background;
  Object.assign(scene, { background: null, overrideMaterial: height });
  renderer.setRenderTarget(heights);
  renderer.render(scene, top);
  Object.assign(scene, { background: bg, overrideMaterial: null });
  const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), new THREE.ShaderMaterial({ // 12 directions, 8 steps out to 2.6 m: the highest horizon in each, nearer counting more
    uniforms: { H: { value: heights.texture }, px: { value: new THREE.Vector2(ppm / w, ppm / h) } },
    vertexShader: "varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }",
    fragmentShader: `uniform sampler2D H; uniform vec2 px; varying vec2 vUv;
void main() {
  float h0 = texture2D(H, vUv).r, occ = 0.0;
  for (int d = 0; d < 12; d++) {
    vec2 dir = vec2(cos(float(d) * 0.5236), sin(float(d) * 0.5236)) * px;
    float top = 0.0;
    for (int s = 0; s < 8; s++) {
      float r = 0.15 + float(s * s) * 0.05, t = (texture2D(H, vUv + dir * r).r - h0 - 0.1) / r; // what rises less than 10 cm, pebbles and flat stones, hides nothing
      top = max(top, t / sqrt(1.0 + t * t) * (1.0 - r / 3.2));
    }
    occ += top;
  }
  gl_FragColor = vec4(1.0 - occ / 12.0, h0, 0.0, 1.0);
}`,
  }));
  quad.frustumCulled = false;
  renderer.setRenderTarget(baked);
  renderer.render(quad, top);
  renderer.setRenderTarget(null);
  [heights, height, quad.geometry, quad.material].forEach((x) => x.dispose());
  const uniforms = { aoK: { value: strength }, aoTint: { value: new THREE.Color(tint) }, aoCold: { value: cold ? new THREE.Vector4(...new THREE.Color(cold).toArray(), 1) : new THREE.Vector4() }, aoBaked: { value: baked.texture }, aoBox: { value: new THREE.Vector4(x0, z0, 1 / (x1 - x0), 1 / (z1 - z0)) } }, done = new Set();
  scene.traverse((o) => [o.material].flat().forEach((m) => {
    if (!m?.isMeshStandardMaterial || done.has(m) || m.userData.noAO) return; // noAO: the giant snowman, each ball under the one above: seen from above in 12 cm texels, that cover drew a toothed ring (user 02/12: « très édenté »)
    done.add(m);
    const before = m.onBeforeCompile, key = m.customProgramCacheKey();
    m.onBeforeCompile = (s, r) => {
      before.call(m, s, r);
      Object.assign(s.uniforms, uniforms);
      s.vertexShader = "varying vec3 vAoW;\n" + s.vertexShader.replace("#include <project_vertex>", `#include <project_vertex>
  vec4 aoW = vec4(transformed, 1.0);
  #ifdef USE_INSTANCING
  aoW = instanceMatrix * aoW;
  #endif
  vAoW = (modelMatrix * aoW).xyz;`);
      s.fragmentShader = "uniform sampler2D aoBaked; uniform vec4 aoBox; uniform float aoK; uniform vec3 aoTint; uniform vec4 aoCold; varying vec3 vAoW;\n" + s.fragmentShader.replace("#include <aomap_fragment>", AO_GLSL);
    };
    m.customProgramCacheKey = () => key + "+ao";
    m.needsUpdate = true;
  }));
};

// the pieces and the rig, for the characters (especes.js)
export { B, C, ball, chain, merge, rig };
