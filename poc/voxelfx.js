// The three things the voxel page does best, its sky, its water and its fire, worked out by the graphics card so they sit in a polygon world.
// Each one paints the very colours the voxel page works out (sRGB, as shown). Where three.js draws into a picture that is tone-mapped later
// (the water's mirror, the effects after the picture), they write instead the scene value that ACES turns back into that colour (vxUntone).
// shortcut: the inverse is ACES's, the page's curve; the game uses AgX and will need AgX's inverse.
import * as THREE from "three";
import { Reflector } from "three/addons/objects/Reflector.js";
import { N, WATER, FIRE, fbm } from "./terrain.js";

// shared with every shader below, set by the page: the hour's colours, the tone curve's exposure, the time, the fire
export const U = { vxExp: { value: 1 }, T: { value: 0 }, day: { value: 1 }, top: { value: new THREE.Vector3() }, hor: { value: new THREE.Vector3() }, sunc: { value: new THREE.Vector3() }, sunDir: { value: new THREE.Vector3() }, fogD: { value: 0 }, inPic: { value: 0 }, firePos: { value: new THREE.Vector3(FIRE.x, FIRE.y, FIRE.z) }, fireGain: { value: 0 } };

const TONE = /* glsl */ `
uniform float vxExp;
const mat3 vxIn = mat3(0.59719, 0.07600, 0.02840, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777), vxOut = mat3(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602);
vec3 vxLin(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }
vec3 vxSrgb(vec3 c) { return mix(c * 12.92, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c)); }
vec3 vxTone(vec3 c) { c = vxIn * (c * vxExp / 0.6); c = (c * (c + 0.0245786) - 0.000090537) / (c * (0.983729 * c + 0.4329510) + 0.238081); return vxSrgb(clamp(vxOut * c, 0.0, 1.0)); }
vec3 vxUntone(vec3 d) { vec3 y = clamp(inverse(vxOut) * vxLin(min(d, vec3(0.985))), 0.0, 0.999), a = 1.0 - 0.983729 * y, b = 0.0245786 - 0.432951 * y, k = -(0.000090537 + 0.238081 * y); return max(inverse(vxIn) * ((-b + sqrt(b * b - 4.0 * a * k)) / (2.0 * a)), 0.0) * 0.6 / vxExp; }
`;
// the same inverse for one colour: the fog's, inside a picture tone-mapped later
const IN = new THREE.Matrix3().fromArray([0.59719, 0.076, 0.0284, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777]).invert(), OUT = new THREE.Matrix3().fromArray([1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602]).invert();
export const untone = (srgb, exposure) => {
  const c = new THREE.Color().setRGB(...srgb.map((v) => Math.min(v, 0.985)), THREE.SRGBColorSpace), y = new THREE.Vector3(c.r, c.g, c.b).applyMatrix3(OUT);
  const v = y.toArray().map((t) => { t = Math.min(Math.max(t, 0), 0.999); const a = 1 - 0.983729 * t, b = 0.0245786 - 0.432951 * t, k = -(0.000090537 + 0.238081 * t); return (-b + Math.sqrt(b * b - 4 * a * k)) / (2 * a); });
  const x = new THREE.Vector3(...v).applyMatrix3(IN).multiplyScalar(0.6 / exposure);
  return new THREE.Color(Math.max(x.x, 0), Math.max(x.y, 0), Math.max(x.z, 0));
};
const inPicture = (renderer) => (renderer.getRenderTarget() ? 1 : 0);
const WORLD_VS = /* glsl */ `varying vec3 vW; void main() { vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`;

// the sky: the gradient, the sun's glow, the clouds on a plane 260 m up, stars by night, per pixel as on the voxel page
export const voxelSky = () => {
  const data = new Uint8Array(256 * 256);
  for (let j = 0; j < 256; j++) for (let i = 0; i < 256; i++) data[j * 256 + i] = Math.max(0, Math.min(255, Math.round(fbm(i * 2, j * 2, 64, 5, 91) * 255)));
  const cl = new THREE.DataTexture(data, 256, 256, THREE.RedFormat); cl.wrapS = cl.wrapT = THREE.RepeatWrapping; cl.magFilter = cl.minFilter = THREE.LinearFilter; cl.needsUpdate = true;
  const inT = { value: 0 }, mat = new THREE.ShaderMaterial({
    uniforms: { ...U, cl: { value: cl }, inT }, side: THREE.BackSide, depthTest: false, depthWrite: false, vertexShader: WORLD_VS,
    fragmentShader: /* glsl */ `
uniform vec3 top, hor, sunc, sunDir; uniform float day, T, inT; uniform sampler2D cl; varying vec3 vW;
${TONE}
void main() {
  vec3 d = normalize(vW - cameraPosition); float hn = max(length(d.xz), 1e-4), el = d.y / hn, t = el <= 0.0 ? 0.0 : sqrt(min(1.0, el * 1.6));
  vec3 c = mix(hor, top, t);
  if (el > 0.015) {
    vec2 p = cameraPosition.xz + d.xz / hn * (260.0 / el) + vec2(T * 4.0, T * 2.0);
    float v = texture(cl, (p / 9.0 + 0.5) / 256.0).r, cover = smoothstep(0.5, 0.72, v) * smoothstep(0.015, 0.12, el) * 0.92, shade = 1.0 - 0.4 * smoothstep(0.6, 0.85, v);
    c = mix(c, min(vec3(1.0), hor * 0.55 + sunc * 0.6 * day + vec3(30.0, 30.0, 36.0) / 255.0) * shade, cover);
    if (day < 0.6) { float s = fract(sin(floor(atan(d.z, d.x) * 500.0) * 12.9898 + floor(el * 500.0) * 78.233) * 43758.5453); if (s > 0.997) c += (1.0 - day / 0.6) * (200.0 / 255.0) * (1.0 - cover); }
  }
  float cs = dot(d, sunDir);
  if (cs > 0.0) c += sunc * ((pow(cs, 8.0) * 0.22 + pow(cs, 64.0) * 0.45) * (day > 0.5 ? 1.0 : 0.3) + (pow(cs, 768.0) > 0.4 ? 3.0 : 0.0));
  gl_FragColor = vec4(inT > 0.5 ? vxUntone(c) : min(c, 1.0), 1.0);
}`,
  });
  const sky = new THREE.Mesh(new THREE.SphereGeometry(3500, 32, 16), mat); // the camera never leaves the middle tile, so it is always well inside
  sky.position.set(N / 2, 0, N / 2); sky.renderOrder = -1; sky.frustumCulled = false;
  sky.onBeforeRender = (renderer) => { inT.value = inPicture(renderer); mat.uniformsNeedUpdate = true; };
  return sky;
};

// the water: a true mirror of the land only (the flames and anything on layer 1 stay out), shaken by ripples, more of it the flatter one looks, over a dark body and the riverbed seen through
export const voxelWater = (scene) => {
  const bed = new THREE.DataTexture(new Uint8Array(N * N * 4), N, N); bed.wrapS = bed.wrapT = THREE.RepeatWrapping; bed.magFilter = bed.minFilter = THREE.LinearFilter;
  const water = new Reflector(new THREE.PlaneGeometry(3 * N, 3 * N), {
    clipBias: 0.003, multisample: 0,
    shader: {
      name: "eau voxel", uniforms: { color: { value: null }, tDiffuse: { value: null }, textureMatrix: { value: null } },
      vertexShader: /* glsl */ `uniform mat4 textureMatrix; varying vec4 vUv; varying vec3 vW; void main() { vUv = textureMatrix * vec4(position, 1.0); vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`,
      fragmentShader: /* glsl */ `
uniform sampler2D tDiffuse, bed; uniform vec3 hor; uniform float day, T, inT, sOverH, fogD; varying vec4 vUv; varying vec3 vW;
${TONE}
void main() {
  vec3 v = vW - cameraPosition; float z = length(v); vec2 w = vW.xz;
  float rip = sin(w.x * 0.8 + T * 1.7) * cos(w.y * 0.6 - T * 1.3) + 0.5 * sin(w.x * 1.9 - w.y * 1.4 + T * 2.6);
  vec2 uv = vUv.xy / vUv.w; uv.y += rip * 0.3 * sOverH / (z + 6.0);
  vec3 m = vxTone(texture(tDiffuse, uv).rgb);
  float f = max(0.45, 0.03 + 0.97 * pow(1.0 - abs(v.y) / z, 5.0));
  vec3 body = vec3(18.0 + 30.0 * day, 40.0 + 40.0 * day, 40.0 + 30.0 * day) / 255.0;
  vec3 c = mix(texture(bed, (w + 0.5) / ${N}.0).rgb * 0.2 + body, m, f);
  c = mix(c, hor, 1.0 - exp(-fogD * fogD * z * z));
  gl_FragColor = vec4(inT > 0.5 ? vxUntone(c) : c, 1.0);
}`,
    },
  });
  Object.assign(water.material.uniforms, U, { bed: { value: bed }, inT: { value: 0 }, sOverH: { value: 1 } });
  water.rotation.x = -Math.PI / 2; water.position.set(N / 2, WATER, N / 2);
  const mirror = water.onBeforeRender;
  water.onBeforeRender = function (renderer, sc, camera) {
    mirror.call(this, renderer, sc, camera);
    scene.onBeforeRender(renderer, scene, camera, renderer.getRenderTarget()); // the mirror changed what the fog needs; back to this picture's
    this.material.uniforms.inT.value = inPicture(renderer); this.material.uniformsNeedUpdate = true;
  };
  // the riverbed's colours, the light baked in (0–255 rgb), and the mirror at half the screen's size
  water.setBed = (rgb) => { const d = bed.image.data; for (let i = 0; i < N * N; i++) { d[i * 4] = rgb[i * 3]; d[i * 4 + 1] = rgb[i * 3 + 1]; d[i * 4 + 2] = rgb[i * 3 + 2]; d[i * 4 + 3] = 255; } bed.needsUpdate = true; };
  water.resize = (w, h, fov) => { water.getRenderTarget().setSize(Math.round(w / 2), Math.round(h / 2)); water.material.uniforms.sOverH.value = 0.5 / Math.tan((fov * Math.PI) / 360); };
  return water;
};

// the fire: a soft glow and a few hundred specks of light rising off it, added to the picture where nothing nearer hides them (0.6 m of slack, as on the voxel page)
export const voxelFire = () => {
  const MAX = 400, pos = new Float32Array(MAX * 3), col = new Float32Array(MAX * 3), rad = new Float32Array(MAX), geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(pos, 3)); geo.setAttribute("col", new THREE.BufferAttribute(col, 3)); geo.setAttribute("rad", new THREE.BufferAttribute(rad, 1));
  const add = { blending: THREE.AdditiveBlending, transparent: true, depthWrite: false }, S = { value: 1 }, glowCol = { value: new THREE.Vector3() };
  const DISC = /* glsl */ `float d2 = dot(p, p); if (d2 >= 1.0) discard; float w = (1.0 - d2) * (1.0 - d2);`;
  const specks = new THREE.Points(geo, new THREE.ShaderMaterial({ ...add, uniforms: { S },
    vertexShader: /* glsl */ `attribute vec3 col; attribute float rad; uniform float S; varying vec3 vCol; void main() { vCol = col; vec4 mv = modelViewMatrix * vec4(position, 1.0); float z = -mv.z; mv.z += 0.6; gl_Position = projectionMatrix * mv; gl_PointSize = 2.0 * max(0.8, rad * S / max(z, 0.4)); }`,
    fragmentShader: /* glsl */ `varying vec3 vCol; void main() { vec2 p = gl_PointCoord * 2.0 - 1.0; ${DISC} gl_FragColor = vec4(vCol * w, 1.0); }` }));
  const glow = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), new THREE.ShaderMaterial({ ...add, uniforms: { glowCol }, // too big for a point: a square turned to the camera
    vertexShader: /* glsl */ `varying vec2 vP; void main() { vP = position.xy; vec4 mv = modelViewMatrix * vec4(0.0, 0.0, 0.0, 1.0); mv.xy += position.xy * 3.2; mv.z += 0.6; gl_Position = projectionMatrix * mv; }`,
    fragmentShader: /* glsl */ `uniform vec3 glowCol; varying vec2 vP; void main() { vec2 p = vP; ${DISC} gl_FragColor = vec4(glowCol * w, 1.0); }` }));
  glow.position.y = 0.7; specks.frustumCulled = glow.frustumCulled = false;
  const fire = new THREE.Group(); fire.add(glow, specks); fire.position.set(FIRE.x, FIRE.y, FIRE.z);
  fire.traverse((o) => o.layers.set(1)); // not land: the mirror leaves it out

  const list = [];
  fire.step = (dt, gain, T, sPx) => {
    for (let n = Math.round(dt * 110); n > 0 && list.length < MAX; n--) { const e = Math.random() < 0.08; list.push({ x: (Math.random() - 0.5) * 0.9, y: 0.15, z: (Math.random() - 0.5) * 0.9, vy: e ? 2.5 + Math.random() * 2 : 1.1 + Math.random() * 1.3, vx: (Math.random() - 0.5) * (e ? 1.2 : 0.3), vz: (Math.random() - 0.5) * (e ? 1.2 : 0.3), life: 0, max: e ? 1.5 + Math.random() : 0.45 + Math.random() * 0.6, size: e ? 0.05 : 0.3 + Math.random() * 0.25, e }); }
    let n = 0;
    for (let k = list.length - 1; k >= 0; k--) {
      const p = list[k]; p.life += dt; if (p.life > p.max) { list.splice(k, 1); continue; }
      p.y += p.vy * dt; p.x += (p.vx + Math.sin(T * 3 + k) * 0.15) * dt; p.z += p.vz * dt;
      const u = p.life / p.max, c = p.e ? [255, 170, 60] : u < 0.25 ? [255, 235, 180] : u < 0.6 ? [255, 140, 40] : [200, 60, 20], fade = (p.e ? 1 - u : (1 - u * 0.7) * 0.55) / 255; // many overlap: each one faint, or the heart burns white
      pos.set([p.x, p.y, p.z], n * 3); col.set([c[0] * fade, c[1] * fade, c[2] * fade], n * 3); rad[n] = p.size * (p.e ? 1 : 1 - u * 0.6); n++;
    }
    geo.setDrawRange(0, n); for (const a of Object.values(geo.attributes)) a.needsUpdate = true;
    glowCol.value.set(70, 30, 8).multiplyScalar(gain / 255); S.value = sPx;
  };
  return fire;
};

// the fire's light on what stands near it, flickering, far stronger by night: the material's own colour (or the land's, from its albedo attribute) warmed within 18 m,
// added to the colour as shown, as the voxel page does (inside a picture tone-mapped later: shown, warmed, then turned back; the page sets U.inPic per picture)
export const fireLit = (mat, land = false) => {
  mat.customProgramCacheKey = () => (land ? "feu-sol" : "feu");
  mat.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { firePos: U.firePos, fireGain: U.fireGain, inPic: U.inPic, vxExp: U.vxExp });
    const alb = land ? "attribute vec3 albedo; varying vec3 vAlb;" : "";
    s.vertexShader = s.vertexShader.replace("#include <common>", `#include <common>\nvarying vec3 vFireW; ${alb}`).replace("#include <project_vertex>", `#include <project_vertex>\n{ vec4 fw = vec4(transformed, 1.0);\n#ifdef USE_INSTANCING\nfw = instanceMatrix * fw;\n#endif\nvFireW = (modelMatrix * fw).xyz; }${land ? " vAlb = albedo;" : ""}`);
    s.fragmentShader = s.fragmentShader.replace("#include <common>", `#include <common>\nuniform vec3 firePos; uniform float fireGain, inPic; varying vec3 vFireW; ${land ? "varying vec3 vAlb;" : ""}\n${TONE}`)
      .replace("#include <fog_fragment>", `{ vec3 d = vFireW - firePos; d.xz -= round(d.xz / ${N}.0) * ${N}.0; float k = max(0.0, 1.0 - length(d) / 18.0); if (k > 0.0 && fireGain > 0.0) { vec3 warm = pow(${land ? "vAlb" : "diffuseColor.rgb"}, vec3(1.0 / 2.2)) * k * k * fireGain * vec3(1.0, 0.55, 0.2); gl_FragColor.rgb = inPic > 0.5 ? vxUntone(vxTone(gl_FragColor.rgb) + warm) : gl_FragColor.rgb + warm; } }\n#include <fog_fragment>`);
  };
};
