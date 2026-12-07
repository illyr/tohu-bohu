// The other POC: the same land in polygons (three.js, as the game is made), with the effects that would give the Outcast feel, each one switchable to see what it brings:
// a sky with scattering, a haze tinted by the hour, sun shadows, a mirror water with ripples, the fire's light and glow (bloom), a soft blur far off, and the light baked in the colours as Outcast did.
// The voxel page's sky, water and fire can stand in for the polygon ones (voxelfx.js): the user found them far finer (2026-11-30).
import * as THREE from "three";
import { EffectComposer } from "three/addons/postprocessing/EffectComposer.js";
import { RenderPass } from "three/addons/postprocessing/RenderPass.js";
import { UnrealBloomPass } from "three/addons/postprocessing/UnrealBloomPass.js";
import { BokehPass } from "three/addons/postprocessing/BokehPass.js";
import { OutputPass } from "three/addons/postprocessing/OutputPass.js";
import { Sky } from "three/addons/objects/Sky.js";
import { Water } from "three/addons/objects/Water.js";
import { N, M, WATER, FIRE, START, albedo, trees, light, bake, groundAt, heightAt } from "./terrain.js";
import { fly } from "./vol.js";
import { U, untone, voxelSky, voxelWater, voxelFire, fireLit } from "./voxelfx.js";

const $ = (s) => document.querySelector(s), canvas = $("#vue"), cam = { ...START }, step = fly(canvas, cam, groundAt, heightAt);
const renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
renderer.setPixelRatio(Math.min(devicePixelRatio, 1.5));
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.shadowMap.enabled = true; renderer.shadowMap.type = THREE.PCFSoftShadowMap;
const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(50, 1, 0.3, 4000);
const lin = (v) => Math.pow(v, 2.2);

// the land, 1 m a vertex, laid 3 × 3 times so its edges never show (the map wraps round, the camera stays in the middle one)
const geo = new THREE.PlaneGeometry(N, N, N, N).rotateX(-Math.PI / 2).translate(N / 2, 0, N / 2), pos = geo.attributes.position;
const paint = new Float32Array(pos.count * 3);
for (let v = 0; v < pos.count; v++) { const x = pos.getX(v), z = pos.getZ(v), o = ((Math.round(z) & M) * N + (Math.round(x) & M)) * 3; pos.setY(v, groundAt(x, z)); for (let c = 0; c < 3; c++) paint[v * 3 + c] = lin(albedo[o + c]); }
geo.computeVertexNormals();
geo.setAttribute("color", new THREE.BufferAttribute(paint.slice(), 3));
geo.setAttribute("albedo", new THREE.BufferAttribute(paint, 3)); // what the voxel fire warms, lit or baked
const litMat = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.95 }), cookedMat = new THREE.MeshBasicMaterial({ vertexColors: true });
fireLit(litMat, true); fireLit(cookedMat, true);
const tiles = [];
for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) { const m = new THREE.Mesh(geo, litMat); m.position.set(i * N, 0, j * N); m.receiveShadow = m.castShadow = true; scene.add(m); tiles.push(m); }

// the trees: a faceted crown on a trunk, as in the game (the voxel page has them as domes in the height map)
const crown = new THREE.IcosahedronGeometry(1, 1), trunk = new THREE.CylinderGeometry(0.18, 0.28, 1, 6).translate(0, 0.5, 0);
const crowns = new THREE.InstancedMesh(crown, new THREE.MeshStandardMaterial({ flatShading: true, roughness: 0.9 }), trees.length * 9), trunks = new THREE.InstancedMesh(trunk, new THREE.MeshStandardMaterial({ color: 0x5a4030, roughness: 1 }), trees.length * 9);
{
  const m = new THREE.Matrix4(), q = new THREE.Quaternion(), c = new THREE.Color(), A = new THREE.Color(0x2c521e), B = new THREE.Color(0x4d7d2a);
  let n = 0;
  for (let j = -1; j <= 1; j++) for (let i = -1; i <= 1; i++) for (const t of trees) {
    const g = groundAt(t.x, t.z), x = t.x + i * N, z = t.z + j * N;
    crowns.setMatrixAt(n, m.compose(new THREE.Vector3(x, g + t.t * 0.62, z), q, new THREE.Vector3(t.r, t.t * 0.42, t.r))); crowns.setColorAt(n, c.copy(A).lerp(B, t.tint));
    trunks.setMatrixAt(n, m.compose(new THREE.Vector3(x, g, z), q, new THREE.Vector3(1, t.t * 0.4, 1)));
    n++;
  }
}
crowns.castShadow = crowns.receiveShadow = trunks.castShadow = true;
fireLit(crowns.material); fireLit(trunks.material);
scene.add(crowns, trunks);

// the water: a true mirror with moving ripples, or a flat blue sheet
const normals = new THREE.TextureLoader().load("https://cdn.jsdelivr.net/gh/mrdoob/three.js@r170/examples/textures/waternormals.jpg", (t) => { t.wrapS = t.wrapT = THREE.RepeatWrapping; });
const water = new Water(new THREE.PlaneGeometry(3 * N, 3 * N), { textureWidth: 1024, textureHeight: 1024, waterNormals: normals, sunDirection: new THREE.Vector3(), sunColor: 0xffffff, waterColor: 0x1b3f3a, distortionScale: 2.2, fog: true });
water.rotation.x = -Math.PI / 2; water.position.set(N / 2, WATER, N / 2); water.material.uniforms.size.value = 3;
const sheet = new THREE.Mesh(new THREE.PlaneGeometry(3 * N, 3 * N).rotateX(-Math.PI / 2), new THREE.MeshStandardMaterial({ color: 0x2f5f66, roughness: 0.35 }));
sheet.position.copy(water.position);
scene.add(water, sheet);

// the sky: light scattered in the air (three's Sky), or a flat colour
const sky = new Sky(); sky.scale.setScalar(3500);
sky.material.uniforms.turbidity.value = 4; sky.material.uniforms.rayleigh.value = 1.2; sky.material.uniforms.mieCoefficient.value = 0.006; sky.material.uniforms.mieDirectionalG.value = 0.85;
scene.add(sky);

// the lights: the sun (or the moon), the sky's light from above and the ground's from below
const sun = new THREE.DirectionalLight(0xffffff, 3), hemi = new THREE.HemisphereLight(0xffffff, 0x4a5a30, 0.6);
sun.shadow.mapSize.set(2048, 2048); Object.assign(sun.shadow.camera, { left: -90, right: 90, top: 90, bottom: -90, near: 1, far: 700 }); sun.shadow.bias = -0.0004; sun.shadow.normalBias = 0.5;
scene.add(sun, sun.target, hemi);

// the fire: logs, a ring of stones, flames as glowing sprites bright enough to bloom, a flickering light
const fire = new THREE.Group(); fire.position.set(FIRE.x, FIRE.y, FIRE.z); scene.add(fire);
const logMat = new THREE.MeshStandardMaterial({ color: 0x3a2618, roughness: 1 }), stoneMat = new THREE.MeshStandardMaterial({ color: 0x8a857c, roughness: 0.9, flatShading: true });
fireLit(logMat); fireLit(stoneMat);
for (const a of [0.3, 1.9]) { const log = new THREE.Mesh(new THREE.CylinderGeometry(0.11, 0.13, 1.5, 6), logMat); log.rotation.set(Math.PI / 2, 0, a); log.position.y = 0.15; fire.add(log); }
for (let k = 0; k < 10; k++) { const a = (k / 10) * Math.PI * 2, s = new THREE.Mesh(new THREE.DodecahedronGeometry(0.28), stoneMat); s.position.set(Math.cos(a) * 1.7, 0.12, Math.sin(a) * 1.7); s.castShadow = true; fire.add(s); }
const glowMap = (() => { const c = document.createElement("canvas"); c.width = c.height = 64; const g = c.getContext("2d"), r = g.createRadialGradient(32, 32, 0, 32, 32, 32); r.addColorStop(0, "#fff"); r.addColorStop(0.4, "#ffffff80"); r.addColorStop(1, "#fff0"); g.fillStyle = r; g.fillRect(0, 0, 64, 64); return new THREE.CanvasTexture(c); })();
const flames = Array.from({ length: 70 }, () => { const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: glowMap, blending: THREE.AdditiveBlending, depthWrite: false, transparent: true })); fire.add(s); return { s, life: Math.random(), max: 1 }; });
const flame = new THREE.PointLight(0xff8a3a, 30, 30, 1.7); flame.position.y = 1.2; fire.add(flame);

// taken from the voxel page: its sky, its water, its fire (voxelfx.js); the flames live on layer 1, which the water's mirror does not see
const vSky = voxelSky(), vWater = voxelWater(scene), vFire = voxelFire();
scene.add(vSky, vWater, vFire); camera.layers.enable(1);

// the effects after the picture: a soft blur far off, the glow round what is bright, then the colours to the screen
const composer = new EffectComposer(renderer), bokeh = new BokehPass(scene, camera, { focus: 25, aperture: 0.00012, maxblur: 0.006 }), bloom = new UnrealBloomPass(new THREE.Vector2(256, 256), 0.5, 0.2, 2.4) // only what is far brighter than the sky: the fire, the sun's disc;
composer.addPass(new RenderPass(scene, camera)); composer.addPass(bokeh); composer.addPass(bloom); composer.addPass(new OutputPass());

// the switches
const on = (id) => $(`#${id}`).checked;
let L, cooked = null, baked = null, bedOf = null, vx = {}, fogS = new THREE.Color(), fogT = new THREE.Color();
const rgbOfHour = () => (baked ??= bake(L)); // the light baked for this hour, half a second: once per hour let go
// the fog's colour shows as the horizon's on screen; in a picture tone-mapped later (the mirror, the effects) it must be the value ACES turns into it
scene.onBeforeRender = (r, s, c, rt) => { U.inPic.value = rt ? 1 : 0; if (s.fog) s.fog.color.copy(rt && (rt === vWater.getRenderTarget() || vx.sky) ? fogT : fogS); };
const apply = () => {
  const sunDir = new THREE.Vector3(...L.sun), real = new THREE.Vector3(...L.sunReal), hor = new THREE.Color().setRGB(...L.hor, THREE.SRGBColorSpace);
  sun.color.setRGB(...L.sunCol, THREE.SRGBColorSpace); sun.intensity = 0.4 + 2.8 * L.day;
  hemi.color.setRGB(...[0.3, 0.38, 0.65].map((v, i) => v + (L.top[i] - v) * L.day), THREE.SRGBColorSpace); hemi.groundColor.setRGB(0.3 * L.day + 0.05, 0.32 * L.day + 0.06, 0.16 * L.day + 0.1); hemi.intensity = 0.5 + 0.6 * L.day; // a bluish moonlit sky by night
  sky.material.uniforms.sunPosition.value.copy(real);
  vx = { sky: on("cielvx"), water: on("eauvx"), fire: on("feuvx") };
  renderer.toneMappingExposure = 0.42 + 0.5 * (1 - L.day);
  U.vxExp.value = renderer.toneMappingExposure; U.day.value = L.day; U.top.value.set(...L.top); U.hor.value.set(...L.hor); U.sunc.value.set(...L.sunCol); U.sunDir.value.set(...L.sun); U.fogD.value = on("voile") ? 0.0028 : 0;
  fogS.copy(hor); fogT.copy(untone(L.hor, renderer.toneMappingExposure));
  vSky.visible = vx.sky; sky.visible = on("ciel") && !vx.sky; scene.background = on("ciel") || vx.sky ? null : hor;
  scene.fog = on("voile") ? new THREE.FogExp2(hor, 0.0028) : null;
  sun.castShadow = on("ombres");
  vWater.visible = vx.water; water.visible = on("eau") && !vx.water; sheet.visible = !on("eau") && !vx.water;
  if (vx.water && bedOf !== rgbOfHour()) vWater.setBed((bedOf = rgbOfHour()));
  vFire.visible = vx.fire; for (const f of flames) f.s.visible = !vx.fire;
  water.material.uniforms.sunDirection.value.copy(sunDir); water.material.uniforms.sunColor.value.setRGB(...L.sunCol, THREE.SRGBColorSpace);
  bloom.enabled = on("halo"); bokeh.enabled = on("flou");
  const cook = on("cuit");
  if (cook && !cooked) { const rgb = rgbOfHour(), pal = new Float32Array(pos.count * 3); for (let v = 0; v < pos.count; v++) { const o = ((Math.round(pos.getZ(v)) & M) * N + (Math.round(pos.getX(v)) & M)) * 3; for (let c = 0; c < 3; c++) pal[v * 3 + c] = lin(rgb[o + c] / 255); } cooked = pal; }
  geo.attributes.color.array.set(cook ? cooked : paint); geo.attributes.color.needsUpdate = true;
  for (const t of tiles) t.material = cook ? cookedMat : litMat;
  $("#h").textContent = `${Math.floor(L.hour)} h ${String(Math.round((L.hour % 1) * 60)).padStart(2, "0")}`;
};
const hour = (h) => { L = light(h); cooked = baked = null; apply(); };
for (const el of document.querySelectorAll(".panneau input[type=checkbox]")) el.addEventListener("change", apply);
$("#heure").value = START.hour;
$("#heure").addEventListener("input", (e) => { L = light(+e.target.value); apply(); });
$("#heure").addEventListener("change", (e) => hour(+e.target.value));

const size = () => {
  renderer.setSize(innerWidth, innerHeight, false); composer.setSize(innerWidth, innerHeight);
  camera.aspect = innerWidth / innerHeight; camera.fov = (2 * Math.atan(0.806 / camera.aspect) * 180) / Math.PI; camera.updateProjectionMatrix(); // the same field as the voxel page
  const b = renderer.getDrawingBufferSize(new THREE.Vector2()); vWater.resize(b.x, b.y, camera.fov);
};
addEventListener("resize", size);
size(); hour(START.hour);

let last = performance.now(), avg = 16, T = 0;
const frame = (now) => {
  const dt = Math.min(0.05, (now - last) / 1000); last = now; T += dt;
  step(dt);
  camera.position.set(cam.x, cam.y, cam.z); camera.rotation.set(cam.pitch, cam.yaw, 0, "YXZ");
  const ahead = new THREE.Vector3(-Math.sin(cam.yaw), 0, -Math.cos(cam.yaw));
  sun.target.position.copy(camera.position).addScaledVector(ahead, 50); sun.position.copy(sun.target.position).addScaledVector(new THREE.Vector3(...L.sun), 300);
  water.material.uniforms.time.value += dt * 0.6;
  const gain = (0.35 + 1.2 * (1 - L.day)) * (0.82 + 0.12 * Math.sin(T * 13) + 0.08 * Math.sin(T * 29 + 1.7));
  flame.intensity = vx.fire ? 0 : 30 * gain; U.fireGain.value = vx.fire ? gain : 0; U.T.value = T;
  if (vx.fire) { const b = renderer.getDrawingBufferSize(new THREE.Vector2()); vFire.step(dt, gain, T, b.y / 2 / Math.tan((camera.fov * Math.PI) / 360)); }
  for (const f of flames) {
    f.life += dt / f.max;
    if (f.life >= 1) { f.life = 0; f.max = 0.45 + Math.random() * 0.6; f.x = (Math.random() - 0.5) * 0.9; f.z = (Math.random() - 0.5) * 0.9; f.v = 1.1 + Math.random() * 1.3; }
    const u = f.life, c = u < 0.25 ? [1, 0.9, 0.6] : u < 0.6 ? [1, 0.5, 0.12] : [0.8, 0.2, 0.05], k = 7 * (1 - u * 0.7);
    f.s.position.set((f.x ?? 0) + Math.sin(T * 3 + f.max * 9) * 0.1 * u, 0.2 + u * f.max * (f.v ?? 1.5), f.z ?? 0); f.s.scale.setScalar(0.7 * (1 - u * 0.6));
    f.s.material.color.setRGB(c[0] * k, c[1] * k, c[2] * k);
  }
  const t0 = performance.now();
  if (bloom.enabled || bokeh.enabled) composer.render(); else renderer.render(scene, camera); // without them, the colours go straight to the screen
  avg = avg * 0.95 + (performance.now() - t0) * 0.05;
  $("#ms").textContent = `${avg.toFixed(1)} ms par image (côté processeur)`;
  requestAnimationFrame(frame);
};
requestAnimationFrame(frame);
