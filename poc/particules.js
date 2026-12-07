// Little round bits flying: blood, ice, embers, smoke, ash, dust, bubbles. Drawn after the curved shapes as lit balls facing the eye,
// tested against the depth those shapes wrote, so a drop behind a body stays hidden.
export const NEAR = 0.05, FAR = 200;
const lin = (hex) => [1, 3, 5].map((i) => (parseInt(hex.slice(i, i + 2), 16) / 255) ** 2.2);
const KINDS = {
  blood: { c: "#8A1424", s: [0.025, 0.05], v: 2.2, up: 1.6, g: 9.8, life: 2.5, bounce: 0, stick: 1, glow: 0 },
  ice: { c: "#CFF4FF", s: [0.04, 0.09], v: 2.4, up: 2, g: 9.8, life: 2.5, bounce: 0.35, glow: 0.05 },
  spark: { c: "#FFFFFF", s: [0.015, 0.03], v: 2.5, up: 1, g: 4, life: 0.4, glow: 0.5 },
  ember: { c: "#FF6A1A", s: [0.02, 0.035], v: 0.6, up: 1.2, g: -0.6, life: 1.2, glow: 1 },
  smoke: { c: "#3E3A38", s: [0.03, 0.06], grow: 0.05, v: 0.2, up: 0.6, g: -0.3, life: 1.2, drag: 1.5 }, // opaque balls: kept small, or they read as black blobs
  ash: { c: "#5E5852", s: [0.02, 0.04], v: 0.5, up: 0.2, g: 0.8, life: 3, drag: 2 },
  dust: { c: "#B8AC94", s: [0.06, 0.1], grow: 0.3, v: 2.6, up: 0.3, g: 0, life: 0.9, drag: 3, flat: 1 },
  bubble: { c: "#9AF060", s: [0.02, 0.045], v: 0.15, up: 0.4, g: 0, life: 0.9, glow: 0.3 },
  goo: { c: "#78C83A", s: [0.03, 0.05], v: 1, up: 0.5, g: 9.8, life: 1.5, bounce: 0, stick: 1, glow: 0.1 },
  fur: { c: "#A08262", s: [0.015, 0.03], v: 1.6, up: 1.2, g: 1.5, life: 2.2, drag: 1.8 }, // tufts or feathers, floating down; the coat's colour given at the spawn
  bolt: { c: "#9FE4FF", s: [0.012, 0.025], v: 3.2, up: 0.5, g: 0, life: 0.18, glow: 2 },
  flash: { c: "#FFE0A0", s: [0.1, 0.18], grow: 1.2, v: 0.5, up: 0.3, g: 0, life: 0.14, glow: 3 },
};
for (const k of Object.values(KINDS)) k.rgb = lin(k.c);

export const bits = (gl) => {
  const sh = (type, src) => { const s = gl.createShader(type); gl.shaderSource(s, src); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s)); return s; };
  const prog = gl.createProgram();
  gl.attachShader(prog, sh(gl.VERTEX_SHADER, `#version 300 es
in vec3 p; in vec4 c; in float s;
uniform mat3 cam; uniform vec3 eye; uniform float fov, aspect, H;
out vec4 col;
void main() {
  vec3 v = (p - eye) * cam; float z = max(-v.z, 0.01); // the eye's frame: right, up, back
  gl_Position = vec4(v.x / (fov * aspect), v.y / fov, z * ${((FAR + NEAR) / (FAR - NEAR)).toFixed(6)} - ${((2 * FAR * NEAR) / (FAR - NEAR)).toFixed(6)}, z);
  gl_PointSize = min(s / (fov * z) * H * 0.5, 256.0);
  col = c;
}`));
  gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, `#version 300 es
precision highp float;
in vec4 col; out vec4 o; uniform mat3 cam;
const vec3 SUN = normalize(vec3(-0.45, 0.75, 0.55));
void main() {
  vec2 c = gl_PointCoord * 2.0 - 1.0; c.y = -c.y; float r2 = dot(c, c);
  if (r2 > 1.0) discard;
  vec3 n = vec3(c, sqrt(max(1.0 - r2, 0.0))), k = col.rgb * (0.5 + 1.5 * max(dot(n, SUN * cam), 0.0)) + col.rgb * col.a * 3.0;
  k *= 0.7; k = k * (2.51 * k + 0.03) / (k * (2.43 * k + 0.59) + 0.14);
  o = vec4(pow(clamp(k, 0.0, 1.0), vec3(1.0 / 2.2)), 1.0);
}`));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog));
  const u = Object.fromEntries(["cam", "eye", "fov", "aspect", "H"].map((n) => [n, gl.getUniformLocation(prog, n)]));
  const MAX = 3000, data = new Float32Array(MAX * 8), buf = gl.createBuffer(), vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, data.byteLength, gl.DYNAMIC_DRAW);
  [["p", 3, 0], ["c", 4, 12], ["s", 1, 28]].forEach(([n, k, o]) => { const l = gl.getAttribLocation(prog, n); gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, k, gl.FLOAT, false, 32, o); });
  gl.bindVertexArray(null);
  const all = [], R = Math.random;

  // n bits of a kind round a point: thrown every way at the kind's speed, plus up, plus a push
  const spawn = (kind, at, n = 1, spread = 0.05, push = [0, 0, 0], rgb = null) => {
    const K = KINDS[kind];
    for (let i = 0; i < n && all.length < MAX; i++) {
      let d = [R() * 2 - 1, R() * 2 - 1, R() * 2 - 1];
      if (K.flat) d[1] = 0;
      const l = Math.hypot(...d) || 1, v = K.v * (0.4 + 0.6 * R());
      all.push({ K, p: at.map((x) => x + (R() * 2 - 1) * spread), v: d.map((x, j) => (x / l) * v + push[j] + (j === 1 ? K.up * (0.5 + 0.5 * R()) : 0)), s: K.s[0] + (K.s[1] - K.s[0]) * R(), age: 0, life: K.life * (0.7 + 0.6 * R()), still: false, rgb: rgb ?? K.rgb });
    }
  };
  const step = (dt) => {
    for (let i = all.length - 1; i >= 0; i--) {
      const b = all[i], K = b.K;
      if ((b.age += dt) > b.life) { all.splice(i, 1); continue; }
      if (b.still) continue;
      b.v[1] -= K.g * dt;
      if (K.drag) b.v = b.v.map((x) => x * Math.exp(-K.drag * dt));
      b.p = b.p.map((x, j) => x + b.v[j] * dt);
      if (K.grow) b.s += K.grow * dt;
      const floor = b.s * (K.stick ? 0.3 : 0.5); // the plinth's top is at 0
      if (b.p[1] < floor && b.v[1] < 0) {
        b.p[1] = floor;
        if (K.stick) b.still = true; // a drop stays where it fell
        else { b.v[1] *= -(K.bounce ?? 0); b.v[0] *= 0.6; b.v[2] *= 0.6; }
      }
    }
  };
  const draw = (cam, eye, fov, aspect, H) => {
    if (!all.length) return;
    all.forEach((b, i) => {
      const fade = Math.min(1, (b.life - b.age) / (b.life * 0.3)), o = i * 8;
      data.set(b.p, o); data.set(b.rgb, o + 3); data[o + 6] = b.K.glow ?? 0; data[o + 7] = b.s * fade;
    });
    gl.useProgram(prog);
    gl.uniformMatrix3fv(u.cam, false, cam); gl.uniform3fv(u.eye, eye); gl.uniform1f(u.fov, fov); gl.uniform1f(u.aspect, aspect); gl.uniform1f(u.H, H);
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, data, 0, all.length * 8);
    gl.drawArrays(gl.POINTS, 0, all.length);
    gl.bindVertexArray(null);
  };
  return { spawn, step, draw, clear: () => (all.length = 0), count: () => all.length };
};
