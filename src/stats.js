// A player's totals from the games kept on this machine (maquettes/rapports.js « historique », user 02/12): one first name is one player (several may play on one machine);
// the games with at least one bot apart from those between humans only. A game given up counts as played and lost.
const cle = (n) => String(n ?? "").trim().toLowerCase();
const vide = () => ({ parties: 0, victoires: 0, abandons: 0, points: 0, kills: 0, morts: 0, membres: 0, exploits: 0, serie: 0, minutes: 0 });
const ajoute = (t, h) => {
  const l = h.ligne ?? {};
  t.parties++; t.victoires += h.gagne ? 1 : 0; t.abandons += h.abandon ? 1 : 0; t.minutes += h.minutes ?? 0;
  t.points += l.pts ?? 0; t.kills += l.kills ?? 0; t.morts += l.deaths ?? 0; t.membres += l.limbs ?? 0; t.exploits += l.feats ?? 0; t.serie = Math.max(t.serie, l.best ?? 0);
};
export const statsDe = (historique, prenom) => {
  const out = { humains: { total: vide(), especes: {}, parties: [] }, bots: { total: vide(), especes: {}, parties: [] } };
  if (!cle(prenom)) return out;
  for (const h of historique) {
    if (cle(h.prenom) !== cle(prenom)) continue;
    const c = out[h.avecBots ? "bots" : "humains"];
    ajoute(c.total, h); ajoute((c.especes[h.moi] ??= vide()), h); c.parties.push(h);
  }
  return out;
};
