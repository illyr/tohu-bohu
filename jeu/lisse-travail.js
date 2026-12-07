// a worker of lisse.js's pool: layers come as specs (lisse-calcul.js make), the meshes go back as arrays, transferred
import { boxed, make, cuire } from "./lisse-calcul.js";
onmessage = ({ data: { id, layers, h, most } }) => {
  const gs = cuire(layers.map((L) => ({ ...L, d: boxed(make(L.spec), ...L.box) })), h, most);
  postMessage({ id, gs }, gs.flatMap((g) => [g.pos.buffer, g.nor.buffer, g.col.buffer, g.idx.buffer]));
};
