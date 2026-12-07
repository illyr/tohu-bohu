import { test } from "node:test";
import assert from "node:assert/strict";
import { souder } from "../maquettes/soudure.js";

test("les sommets identiques partagés, les autres gardés", () => {
  // two triangles sharing an edge (vertices 1=3, 2=4), and vertex 5 alike in position but not in normal
  const pos = [0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0], nor = [0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 1, 0];
  const { keep, remap } = souder([[pos, 3], [nor, 3]], 6);
  assert.deepEqual(keep, [0, 1, 2, 5]);
  assert.deepEqual([...remap], [0, 1, 2, 1, 2, 3]);
});
test("à 1e-4 près : fusionnés, au-delà : gardés", () => {
  assert.deepEqual(souder([[[0.50001, 0.500012], 1]], 2).keep, [0]);
  assert.deepEqual(souder([[[0.5, 0.5002], 1]], 2).keep, [0, 1]);
});
