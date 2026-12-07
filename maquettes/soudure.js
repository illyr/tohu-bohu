// vertices welded back (02/12): toCreasedNormals leaves 3 vertices per triangle, the GPU shading each; the exact copies (every attribute alike) shared through an index.
// Plain arrays, no three: attrs = [[array, itemSize], …] of n vertices; returns the kept vertices' old numbers and each old vertex's new one. Hashed on numbers, not
// strings (three's mergeVertices: 0.57 s more at load for the whole world); alike within 1e-4 as three's (the creased normals of one corner differ in their last bits)
export const souder = (attrs, n) => {
  const seen = new Map(), keep = [], remap = new Uint32Array(n), q = (v) => Math.round(v * 1e4);
  const same = (i, j) => attrs.every(([a, s]) => { for (let c = 0; c < s; c++) if (q(a[i * s + c]) !== q(a[j * s + c])) return false; return true; });
  for (let i = 0; i < n; i++) {
    let h = 0;
    for (const [a, s] of attrs) for (let c = 0; c < s; c++) h = Math.imul(h ^ q(a[i * s + c]), 16777619);
    const l = seen.get(h);
    let j = l?.find((k) => same(keep[k], i));
    if (j === undefined) { j = keep.length; keep.push(i); l ? l.push(j) : seen.set(h, [j]); }
    remap[i] = j;
  }
  return { keep, remap };
};
