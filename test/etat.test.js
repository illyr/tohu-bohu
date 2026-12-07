import { test } from "node:test";
import assert from "node:assert/strict";
import { coder, decoder, cap, TAILLE } from "../src/etat.js";

test("positions: round trip to the cm, 10 bytes a body", () => {
  const corps = [{ k: 3, x: -164.987, y: 12.345, z: 99.991, yaw: -0.5, f: 2 }, { k: 7, x: 0, y: -3.2, z: 0.004, yaw: 7, f: 0 }];
  const buf = coder(123456.7, corps), d = decoder(buf);
  assert.equal(buf.byteLength, 5 + 2 * TAILLE);
  assert.equal(d.t, 123457);
  for (const [j, c] of corps.entries()) {
    for (const a of ["x", "y", "z"]) assert.ok(Math.abs(d.corps[j][a] - c[a]) <= 0.005, `${a} ${d.corps[j][a]} ${c[a]}`);
    assert.ok(Math.abs(Math.sin(d.corps[j].yaw) - Math.sin(c.yaw)) < 1e-3 && Math.abs(Math.cos(d.corps[j].yaw) - Math.cos(c.yaw)) < 1e-3);
    assert.equal(d.corps[j].k, c.k); assert.equal(d.corps[j].f, c.f);
  }
});

test("positions: anything else is refused", () => {
  assert.equal(decoder(new ArrayBuffer(7)), null);
  assert.equal(decoder("texte"), null);
  const b = coder(0, [{ k: 0, x: 0, y: 0, z: 0, yaw: 0 }]); new DataView(b).setUint8(0, 9);
  assert.equal(decoder(b), null);
});

test("heading: the short way round", () => {
  assert.ok(Math.abs(cap(3.1, -3.1, 0.5) - Math.PI) < 0.01 || Math.abs(cap(3.1, -3.1, 0.5) + Math.PI) < 0.01);
  assert.ok(Math.abs(cap(0, 1, 0.5) - 0.5) < 1e-9);
});
