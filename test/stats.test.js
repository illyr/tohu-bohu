import { test } from "node:test";
import assert from "node:assert/strict";
import { statsDe } from "../src/stats.js";

const partie = (o) => ({ id: Math.random(), prenom: "David", moi: "Lapin", avecBots: false, minutes: 10, gagne: false, abandon: false, ligne: { pts: 10, kills: 2, deaths: 1, limbs: 3, feats: 1, best: 2 }, ...o });

test("stats: one first name is one player, bots apart, by species", () => {
  const h = [partie({ gagne: true }), partie({ prenom: " david ", moi: "Morse", ligne: { pts: 5, kills: 1, deaths: 4, limbs: 0, feats: 0, best: 5 } }), partie({ avecBots: true, abandon: true }), partie({ prenom: "Léa", gagne: true })];
  const s = statsDe(h, "David");
  assert.equal(s.humains.total.parties, 2);
  assert.equal(s.humains.total.victoires, 1);
  assert.equal(s.humains.total.points, 15);
  assert.equal(s.humains.total.serie, 5);
  assert.deepEqual(Object.keys(s.humains.especes).sort(), ["Lapin", "Morse"]);
  assert.equal(s.bots.total.parties, 1);
  assert.equal(s.bots.total.abandons, 1);
  assert.equal(s.bots.total.victoires, 0);
  assert.equal(statsDe(h, "Léa").humains.total.parties, 1);
  assert.equal(statsDe(h, "  ").humains.total.parties, 0);
});
