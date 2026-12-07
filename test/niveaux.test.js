import test from "node:test";
import assert from "node:assert/strict";
import { NIVEAUX, niveauLu } from "../maquettes/niveaux.js";

test("le niveau vient de l'URL, sinon Normal", () => {
  assert.equal(niveauLu(new URLSearchParams("niveau=facile")), "facile");
  assert.equal(niveauLu(new URLSearchParams("niveau=inconnu")), "normal");
  assert.equal(niveauLu(), "normal");
});

test("chaque niveau est plus doux que le suivant", () => {
  const [f, n, d] = ["facile", "normal", "difficile"].map((k) => NIVEAUX[k]);
  for (const [a, b] of [[f, n], [n, d]]) assert.ok(a.sight < b.sight && a.slow > b.slow && a.off > b.off && a.act > b.act && a.react > b.react);
});
