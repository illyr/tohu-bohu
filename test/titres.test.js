import { test } from "node:test";
import assert from "node:assert/strict";
import { titrer, NOMBRE } from "../maquettes/titres.js";

const s = (o) => ({ kills: 0, deaths: 0, limbs: 0, feats: 0, best: 0, heads: 0, wild: 0, par: {}, fate: {}, kind: {}, ...o });

test("titres: one each, never twice, by what sets each apart, kept while still deserved", () => {
  const eight = Array.from({ length: 8 }, (_, k) => [k, s({})]);
  const calm = titrer(eight);
  assert.equal(new Set(calm.values()).size, 8); // a quiet start: eight different calm titles
  eight[0][1] = s({ kills: 6, deaths: 1 }); eight[1][1] = s({ kills: 5, deaths: 1 }); eight[2][1] = s({ deaths: 7 }); eight[3][1] = s({ fate: { lava: 3 }, deaths: 3 });
  const t = titrer(eight, calm);
  assert.equal(new Set(t.values()).size, 8);
  assert.equal(t.get(0), "Hachoir sur pattes"); // the best killer, the first killer title
  assert.notEqual(t.get(1), t.get(0));
  assert.equal(t.get(2), "Sac de frappe");
  assert.equal(t.get(3), "Barbecue vivant");
  assert.equal(t.get(7), calm.get(7)); // nothing new: its calm title stays
  assert.ok(NOMBRE >= 100, `only ${NOMBRE} titles`);
});
