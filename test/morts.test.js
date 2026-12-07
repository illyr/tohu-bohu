import { test } from "node:test";
import assert from "node:assert/strict";
import { MORTS, mortPar } from "../maquettes/morts.js";

const ESPECES = ["Morse", "Manchot", "Fennec", "Varan", "Bouquetin", "Chouette", "Grenouille", "Lapin"];

test("every death can be dealt by some weapon", () => {
  const dealt = new Set();
  for (const e of ESPECES) for (const tete of [false, true]) for (const torse of [false, true]) for (const zone of [false, true]) dealt.add(mortPar(e, { tete, torse, zone }));
  const missing = MORTS.map((nom, k) => [k, nom]).filter(([k]) => k && !dealt.has(k)).map(([, nom]) => nom);
  assert.deepEqual(missing, []);
  assert.ok(!dealt.has(0), "each species' weapon gives a death");
});

test("the three new ones come where agreed", () => {
  assert.equal(MORTS[mortPar("Varan")], "explosé");
  assert.equal(MORTS[mortPar("Varan", { zone: true })], "carbonisé");
  assert.equal(MORTS[mortPar("Bouquetin", { tete: true })], "aplati");
  assert.equal(MORTS[mortPar("Bouquetin")], "électrocuté");
  assert.equal(MORTS[mortPar("Bouquetin", { tete: true, zone: true })], "électrocuté");
  assert.equal(MORTS[mortPar("Grenouille", { tete: true })], "volatilisé");
  assert.equal(MORTS[mortPar("Grenouille", { torse: true })], "fondu");
});
