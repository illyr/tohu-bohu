import { test } from "node:test";
import assert from "node:assert/strict";
import { prevoir, part, retenir } from "../src/chargement.js";

const E = [{ nom: "a", ms: [1000, 10] }, { nom: "b", ms: [3000, 30] }];

test("first run: cold, the given cold times", () => {
  assert.deepEqual(prevoir(null, "k1", E), { froid: true, ms: [1000, 3000] });
});

test("same shader text: warm, the times measured warm last time", () => {
  const m = retenir(retenir(null, "k1", true, E, [800, 2500]), "k1", false, E, [12, 40]);
  assert.deepEqual(prevoir(m, "k1", E), { froid: false, ms: [12, 40] });
  assert.deepEqual(prevoir(m, "k2", E), { froid: true, ms: [800, 2500] }); // changed text: the cold times measured
});

test("the share done: steps over plus the current one, held under 97 %", () => {
  assert.equal(part([1000, 3000], 0, 0), 0);
  assert.equal(part([1000, 3000], 1, 0), 0.25);
  assert.equal(part([1000, 3000], 1, 1500), 0.625);
  assert.ok(part([1000, 3000], 1, 1e6) < 1);
  assert.equal(part([1000, 3000], 2, 0), 1);
});
