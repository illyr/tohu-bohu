import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { litteraux, phrase, fautes, textes } from "../src/style.js";

const regles = (t) => fautes(t).map((f) => f.regle);

test("the literals: comments, regexes and ${} left out", () => {
  const src = 'const a = "Lien copié !"; // l\'hôte\nconst r = /["\']/g, b = `Tu as ${n > 1 ? "des points" : \'un point\'} en plus`;';
  assert.deepEqual(litteraux(src).map((l) => l.texte), ["Lien copié !", "des points", "un point", "Tu as   en plus"]);
  assert.equal(litteraux('x\n\n"a b"')[0].ligne, 3);
});

test("a phrase is read text: not CSS, GLSL nor a selector", () => {
  assert.equal(phrase("<b>Mode debug</b> <i>ouvert</i>"), "Mode debug ouvert");
  assert.equal(phrase("font: 500 13px Fredoka; color: #fff;"), null);
  assert.equal(phrase("varying vec3 vGW;"), null);
  assert.equal(phrase("#debug button.on"), null);
});

test("each rule of the charte", () => {
  assert.deepEqual(regles("Choisissez votre animal"), ["tutoiement"]);
  assert.deepEqual(regles("Le Mirage: deux Fenfen"), ["espace avant"]);
  assert.deepEqual(regles("Lien copié!"), ["espace avant"]);
  assert.deepEqual(regles("le «Diagnostic auto»"), ["guillemets"]);
  assert.deepEqual(regles("Ouverture de la room..."), ["points de suspension"]);
  assert.deepEqual(regles("dure 3s au plus"), ["unités"]);
  assert.deepEqual(regles("Le Mirage : deux Fenfen ; tu prends une place, 3 s, « au hasard » !"), []);
});

test("every phrase of the game follows the charte", () => {
  const dir = new URL("../", import.meta.url), bad = [];
  for (const d of ["maquettes", "src"]) for (const f of readdirSync(new URL(d, dir))) if (f.endsWith(".js")) bad.push(...textes(readFileSync(new URL(`${d}/${f}`, dir), "utf8"), `${d}/${f}`).filter((p) => p.fautes.length));
  assert.deepEqual(bad.map((p) => `${p.fichier}:${p.ligne} ${p.fautes.map((f) => f.regle).join(", ")} : ${p.texte.slice(0, 80)}`), []);
});
