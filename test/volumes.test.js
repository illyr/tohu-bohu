import { test } from "node:test";
import assert from "node:assert/strict";
import { BASE, SECTIONS, gains, lire } from "../maquettes/volumes.js";

test("par défaut, tout à 100 % : le mélange de BASE, voix au-dessus, ambiance au fond", () => {
  const g = gains(lire()); // sans localStorage (node) : les valeurs par défaut
  assert.deepEqual(g, BASE);
  assert.ok(g.voix >= g.effets && g.effets > g.ambiance && g.musique < g.voix);
});

test("un curseur à la moitié : le quart du gain (≈ −12 dB), à zéro : silence", () => {
  const v = Object.fromEntries(SECTIONS.map(([k]) => [k, 100]));
  assert.equal(gains({ ...v, voix: 50 }).voix, BASE.voix / 4);
  assert.equal(gains({ ...v, musique: 0 }).musique, 0);
});
