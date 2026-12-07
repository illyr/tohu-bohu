// The voxel page's sky, water and fire (poc/voxel.html), worked out per pixel in the game's polygon world: the campagne first (user, 2026-12-01).
// They work in the colours as shown (sRGB, after the game's AgX curve).
import * as THREE from "three";

// shared by the sky, every water and the lit materials; the game sets them each frame
export const U = {
  vxTop: { value: new THREE.Color("#2F8FE8") }, vxHor: { value: new THREE.Color("#E4F2DC") }, vxSun: { value: new THREE.Color("#FFF6DC") }, vxSunDir: { value: new THREE.Vector3(-50, 42, -35).normalize() },
  vxT: { value: 0 }, vxClouds: { value: null }, fireAt: { value: new THREE.Vector3(0, -1e4, 0) }, fireGain: { value: 0 },
};

// the high clouds' pattern: fractal noise that wraps every 256 texels, as the voxel page's
{
  const P = 256, hash = (i, j, s) => { let h = (Math.imul(i, 374761393) + Math.imul(j, 668265263) + Math.imul(s, 982451653)) | 0; h = Math.imul(h ^ (h >>> 13), 1274126177); h ^= h >>> 16; return (h >>> 0) / 4294967296; };
  const mod = (a, p) => ((a % p) + p) % p, sm = (t) => t * t * (3 - 2 * t);
  const noise = (x, y, p, s) => { const i = Math.floor(x), j = Math.floor(y), u = sm(x - i), v = sm(y - j), a = hash(mod(i, p), mod(j, p), s), b = hash(mod(i + 1, p), mod(j, p), s), c = hash(mod(i, p), mod(j + 1, p), s), d = hash(mod(i + 1, p), mod(j + 1, p), s); return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; };
  const fbm = (x, y) => { let t = 0, a = 0.5, n = 0; for (let k = 0; k < 5; k++) { const c = 32 / 2 ** k; t += a * noise(x / c, y / c, Math.round(P / c), 91 + k); n += a; a *= 0.5; } return t / n; };
  const data = new Uint8Array(P * P);
  for (let j = 0; j < P; j++) for (let i = 0; i < P; i++) data[j * P + i] = Math.round(Math.min(1, Math.max(0, fbm(i, j))) * 255);
  const t = new THREE.DataTexture(data, P, P, THREE.RedFormat);
  t.wrapS = t.wrapT = THREE.RepeatWrapping; t.magFilter = t.minFilter = THREE.LinearFilter; t.needsUpdate = true;
  U.vxClouds.value = t;
}

// the sky as shown for a direction: the gradient, the clouds on a plane 260 m up, the sun's glow and disc (the voxel page's at full day)
export const SKY = /* glsl */ `
uniform vec3 vxTop, vxHor, vxSun, vxSunDir; uniform float vxT; uniform sampler2D vxClouds;
vec3 vxSrgb(vec3 c) { return mix(c * 12.92, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c)); }
vec3 vxLin(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }
vec3 vxSky(vec3 d, vec3 eye) {
  vec3 top = vxSrgb(vxTop), hor = vxSrgb(vxHor), sun = vxSrgb(vxSun);
  float hn = max(length(d.xz), 1e-4), el = d.y / hn, t = el <= 0.0 ? 0.0 : sqrt(min(1.0, el * 1.6));
  vec3 c = mix(hor, top, t);
  if (el > 0.015) {
    vec2 p = eye.xz + d.xz / hn * (260.0 / el) + vec2(vxT * 4.0, vxT * 2.0);
    float v = texture2D(vxClouds, (p / 9.0 + 0.5) / 256.0).r, cover = smoothstep(0.5, 0.72, v) * smoothstep(0.015, 0.12, el) * 0.92, shade = 1.0 - 0.4 * smoothstep(0.6, 0.85, v);
    c = mix(c, min(vec3(1.0), hor * 0.55 + sun * 0.6 + vec3(30.0, 30.0, 36.0) / 255.0) * shade, cover);
  }
  float cs = dot(d, vxSunDir);
  if (cs > 0.0) c += sun * (pow(cs, 8.0) * 0.22 + pow(cs, 64.0) * 0.45 + (pow(cs, 768.0) > 0.4 ? 3.0 : 0.0));
  return min(c, 1.0);
}`;

// the water: the sky mirrored (the décor's mirror dropped 02/12, 6–7 ms); shaken by ripples, more of it the flatter one looks, over the water's own paint darkened
const maps = [];
export const waterMaterial = (map, deep = 0.5) => {
  maps.push(map);
  return new THREE.ShaderMaterial({
    fog: true,
    uniforms: { ...THREE.UniformsUtils.clone(THREE.UniformsLib.fog), ...U, map: { value: map }, mapT: { value: map.matrix }, deep: { value: deep } },
    vertexShader: /* glsl */ `varying vec3 vW; varying vec2 vUv;
#include <fog_pars_vertex>
void main() { vUv = uv; vec4 p = vec4(position, 1.0);
#ifdef USE_INSTANCING
  p = instanceMatrix * p; // the floods' pools (vignette.js)
#endif
  vec4 w = modelMatrix * p; vW = w.xyz; vec4 mvPosition = viewMatrix * w; gl_Position = projectionMatrix * mvPosition;
#include <fog_vertex>
}`,
    fragmentShader: /* glsl */ `uniform sampler2D map; uniform mat3 mapT; uniform float deep; varying vec3 vW; varying vec2 vUv;
${SKY}
#include <fog_pars_fragment>
void main() {
  vec3 v = vW - cameraPosition; float z = length(v); vec2 w = vW.xz;
  float rip = sin(w.x * 0.8 + vxT * 1.7) * cos(w.y * 0.6 - vxT * 1.3) + 0.5 * sin(w.x * 1.9 - w.y * 1.4 + vxT * 2.6);
  vec3 r = reflect(v / z, vec3(0.0, 1.0, 0.0)); r.y = max(r.y + rip * 0.02, 0.0); vec3 m = vxSky(normalize(r), cameraPosition);
  float f = max(0.45, 0.03 + 0.97 * pow(1.0 - abs(v.y) / z, 5.0));
  vec3 under = vxSrgb(texture2D(map, (mapT * vec3(vUv, 1.0)).xy).rgb) * deep;
  gl_FragColor = vec4(mix(under, m, f), 1.0);
#include <fog_fragment>
}`,
  });
};
export const tickWater = () => { for (const t of maps) t.updateMatrix(); }; // three only does it for its own materials

// the fire's light on what stands near it, added to the colour as shown, as the voxel page does: put in a lit material's shader before its fog
export const FIRELIT = /* glsl */ `{ float k = max(0.0, 1.0 - length(vCloudW - fireAt) / 18.0); if (k > 0.0) gl_FragColor.rgb += pow(max(diffuseColor.rgb, 0.0), vec3(1.0 / 2.2)) * k * k * fireGain * vec3(1.0, 0.55, 0.2); }`;

// a campfire: a ring of stones, crossed logs, a soft glow and a few hundred specks of light rising off it (the voxel page's), 0.6 m of slack towards the eye
export const campfire = (scene, x, y, z, paint) => {
  const g = new THREE.Group(), stone = paint("#8A8478"), wood = paint("#5A3C28");
  for (let k = 0; k < 9; k++) { const a = (k / 9) * Math.PI * 2, s = new THREE.Mesh(new THREE.DodecahedronGeometry(0.2 + (k % 3) * 0.03, 0), stone); s.position.set(Math.cos(a) * 0.75, 0.08, Math.sin(a) * 0.75); s.scale.y = 0.6; s.rotation.y = a; s.castShadow = s.receiveShadow = true; g.add(s); }
  for (let k = 0; k < 3; k++) { const l = new THREE.Mesh(new THREE.CylinderGeometry(0.08, 0.1, 1.1, 6), wood); l.rotation.set(Math.PI / 2 - 0.35, (k / 3) * Math.PI * 2, 0, "YXZ"); l.position.y = 0.2; l.castShadow = true; g.add(l); }
  const MAX = 400, pos = new Float32Array(MAX * 3), col = new Float32Array(MAX * 3), rad = new Float32Array(MAX), geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(pos, 3)); geo.setAttribute("col", new THREE.BufferAttribute(col, 3)); geo.setAttribute("rad", new THREE.BufferAttribute(rad, 1));
  const add = { blending: THREE.AdditiveBlending, transparent: true, depthWrite: false, fog: false }, S = { value: 1 }, glowCol = { value: new THREE.Vector3() };
  const DISC = /* glsl */ `float d2 = dot(p, p); if (d2 >= 1.0) discard; float w = (1.0 - d2) * (1.0 - d2);`;
  const over = { ...add, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor }; // laid over, premultiplied: by day, over a bright ground, added specks burnt to white; laid over they keep their orange
  const specks = new THREE.Points(geo, new THREE.ShaderMaterial({ ...over, uniforms: { S },
    vertexShader: /* glsl */ `attribute vec3 col; attribute float rad; uniform float S; varying vec3 vCol; void main() { vCol = col; vec4 mv = modelViewMatrix * vec4(position, 1.0); float z = -mv.z; mv.z += 0.6; gl_Position = projectionMatrix * mv; gl_PointSize = 2.0 * max(0.8, rad * S / max(z, 0.4)); }`,
    fragmentShader: /* glsl */ `varying vec3 vCol; void main() { vec2 p = gl_PointCoord * 2.0 - 1.0; ${DISC} gl_FragColor = vec4(vCol, max(vCol.r, max(vCol.g, vCol.b))) * w; }` }));
  const glow = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), new THREE.ShaderMaterial({ ...add, uniforms: { glowCol }, // too big for a point: a square turned to the eye
    vertexShader: /* glsl */ `varying vec2 vP; void main() { vP = position.xy; vec4 mv = modelViewMatrix * vec4(0.0, 0.0, 0.0, 1.0); mv.xy += position.xy * 3.2; mv.z += 0.6; gl_Position = projectionMatrix * mv; }`,
    fragmentShader: /* glsl */ `uniform vec3 glowCol; varying vec2 vP; void main() { vec2 p = vP; ${DISC} gl_FragColor = vec4(glowCol * w, 1.0); }` }));
  glow.position.y = 0.7; specks.frustumCulled = glow.frustumCulled = false; specks.renderOrder = glow.renderOrder = 2;
  g.add(glow, specks);
  g.position.set(x, y, z);
  scene.add(g);
  U.fireAt.value.set(x, y + 0.5, z);
  const list = [], size = new THREE.Vector2();
  g.step = (dt, T, renderer, camera) => {
    const gain = 0.35 * (0.82 + 0.12 * Math.sin(13 * T) + 0.08 * Math.sin(29 * T + 1.7)); // the voxel page's at full day
    U.fireGain.value = gain;
    for (let n = Math.round(dt * 110); n > 0 && list.length < MAX; n--) { const e = Math.random() < 0.08; list.push({ x: (Math.random() - 0.5) * 0.9, y: 0.15, z: (Math.random() - 0.5) * 0.9, vy: e ? 2.5 + Math.random() * 2 : 1.1 + Math.random() * 1.3, vx: (Math.random() - 0.5) * (e ? 1.2 : 0.3), vz: (Math.random() - 0.5) * (e ? 1.2 : 0.3), life: 0, max: e ? 1.5 + Math.random() : 0.45 + Math.random() * 0.6, size: e ? 0.05 : 0.3 + Math.random() * 0.25, e }); }
    let n = 0;
    for (let k = list.length - 1; k >= 0; k--) {
      const p = list[k]; p.life += dt; if (p.life > p.max) { list.splice(k, 1); continue; }
      p.y += p.vy * dt; p.x += (p.vx + Math.sin(T * 3 + k) * 0.15) * dt; p.z += p.vz * dt;
      const u = p.life / p.max, c = p.e ? [255, 170, 60] : u < 0.25 ? [255, 235, 180] : u < 0.6 ? [255, 140, 40] : [200, 60, 20], fade = (p.e ? 1 - u : (1 - u * 0.7) * 0.7) / 255; // its opacity, the colour premultiplied: many overlap, each one faint
      pos.set([p.x, p.y, p.z], n * 3); col.set([c[0] * fade, c[1] * fade, c[2] * fade], n * 3); rad[n] = p.size * (p.e ? 1 : 1 - u * 0.6); n++;
    }
    geo.setDrawRange(0, n); for (const a of Object.values(geo.attributes)) a.needsUpdate = true;
    glowCol.value.set(70, 30, 8).multiplyScalar(gain / 255);
    S.value = renderer.getDrawingBufferSize(size).y / 2 / Math.tan((camera.fov * Math.PI) / 360);
  };
  return g;
};


// the fire walls as giant halos (the user's pick 2026-12-01, first mocked up apart): flames as tall as the wall, each in its glow, in the wall's plane close by, turning to the eye from 15 m to 40 m off;
// big ones standing and breathing, smaller ones rising off the ground and fading out. Per quad: halo = (x, z, width, height), meta = (seed, rising, foot's y, the wall's heading), tint in display colours, away = toward the territory of its colour (0: seen from both sides), fade = its strength (dimmed toward a wall's end); corners ±1.
// Premultiplied, to draw laid over (CustomBlending ONE / ONE_MINUS_SRC_ALPHA, DoubleSide, no depth write).
export const HALO = {
  vertexShader: /* glsl */ `attribute vec4 halo, meta; attribute vec3 tint; attribute vec2 away; uniform float time, size; varying vec2 vP; varying float vSeed, vLife; varying vec3 vTint; attribute float fade;
void main() {
  float seed = meta.x, w = halo.z * size, h = halo.w * size, y, life = 1.0;
  if (meta.y > 0.5) { float t = fract(time * 0.05 + seed); y = h * (0.2 + 1.4 * t); life = sin(t * 3.1416); } // rising, born and fading
  else { y = h * 0.42 + sin(time * 0.35 + seed * 6.28) * h * 0.012; } // standing, breathing
  vec3 c = vec3(halo.x, meta.z + y, halo.y), r = vec3(cos(meta.w), 0.0, sin(meta.w)), to = cameraPosition - c; to.y = 0.0;
  vec3 face = normalize(cross(vec3(0.0, 1.0, 0.0), to)); face *= sign(dot(face, r) + 1e-4); // turned to the eye, the same way round as the wall
  r = normalize(mix(r, face, smoothstep(15.0, 40.0, length(to)))); // in the wall's plane close by (nothing sticks out into the territory you stand in), turning to the eye far off (seen along the wall, flames, not streaks)
  vP = position.xy; vSeed = seed; vLife = life * fade; vTint = tint;
  if (dot(cameraPosition.xz - c.xz, away) > 0.0) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; } // a row painted for the territory you stand in: only seen from the other side, so a border shows the colour beyond it
  gl_Position = projectionMatrix * viewMatrix * vec4(c + r * position.x * w * 0.5 + vec3(0.0, position.y * h * 0.5, 0.0), 1.0);
}`,
  fragmentShader: /* glsl */ `uniform float time, dens; varying vec2 vP; varying float vSeed, vLife; varying vec3 vTint;
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vnoise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + 1.0), f.x), f.y); }
float fbm(vec2 p) { return 0.55 * vnoise(p) + 0.3 * vnoise(p * 2.1 + 3.7) + 0.15 * vnoise(p * 4.3 + 9.1); }
void main() {
  vec2 p = vP; float y = p.y * 0.5 + 0.5; // 0 at its foot, 1 at its tip
  float glow = exp(-2.6 * length(vec2(p.x, (p.y + 0.25) * 0.75))) * smoothstep(1.0, 0.75, max(abs(p.x), abs(p.y))); // the halo round it
  float wdt = mix(0.7, 0.2, pow(y, 0.8)), flick = dens * vLife * (0.85 + 0.15 * sin(time * 1.7 + vSeed * 40.0)); vec2 q = vec2(p.x * 5.0 + vSeed * 3.0, p.y * 4.0 - time * 1.1);
  if (abs(p.x) > 1.3 * wdt + 0.3 * y) { // no flame can reach here (|x| ≥ 1.3 keeps d ≥ 1): the glow alone, one noise for its tint, not two fbm (perf 02/12)
    float a = min(glow * 0.45, 0.95) * flick; if (a < 0.003) discard;
    gl_FragColor = vec4(vTint * (0.55 + 0.6 * vnoise(q)) * a, a); return;
  }
  float n = fbm(vec2(p.x * 2.5 + vSeed * 17.0, p.y * 2.0 - time * 0.6 + vSeed * 5.0)), m = fbm(q);
  float x = (p.x + (n - 0.5) * 0.6 * y) / wdt; // a flame: wide at its foot, narrowing to its tip, licking sideways higher up
  float d = length(vec2(x, max(0.0, 0.15 - y) * 6.0)) + (m - 0.5) * 0.6;
  float flame = smoothstep(1.0, 0.35, d) * smoothstep(1.0, 0.7, y + (n - 0.5) * 0.35), core = smoothstep(0.5, 0.0, d) * (1.0 - y);
  float a = min(flame * 0.9 + glow * 0.45, 0.95) * flick;
  vec3 c = mix(vTint * (0.55 + 0.6 * m), mix(vTint, vec3(1.0, 0.97, 0.86), 0.8 * core), flame);
  a = min(a, 0.95);
  gl_FragColor = vec4(c * a, a);
}`,
};
// the halos' material: uniforms { time, dens 0.9, size 1 } shared or given
export const haloMaterial = (uniforms) => new THREE.ShaderMaterial({ ...HALO, uniforms, transparent: true, depthWrite: false, side: THREE.DoubleSide, blending: THREE.CustomBlending, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor });
