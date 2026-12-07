// The game's front: one page, one loading (monde.html), then the room over the living world (user 02/12). Whoever opens it bare hosts a room (its code
// in the URL), the others open the shared link. In arrival order, each picks one of the species still free; the host adds bots on species nobody took,
// then « Jouer »: 3 2 1 and the game (vignette.js lancer). The end plays the fountain's ceremony (cine.js), then the recap; « Retour à la room » or, for the host, « Revanche ». The sheets and the big map open
// over the room at once, a clear button back. The host decides everything; the others send it their clicks.
import { newRoomCode, hostRoom, joinRoom, canalEtat, simule } from "../src/net.js";
import { JEU } from "../src/version.js";
import { portraits, portrait, SPECIES } from "./portraits.js";
import { drawWorld, LEGENDE, LEGENDE_CSS } from "./plan-monde.js";
import { HOME, nom } from "./carte.js";
import { regles, REGLES_CSS } from "./regles.js";
import { sens } from "./titres.js";
import { NIVEAUX, NIVEAUX_CSS, niveauBoutons, niveauGarde, niveauLu } from "./niveaux.js";
import * as fiche from "./fiche.js";
import { ICONES, coin } from "./raccourcis.js";
import { garder, machine, consoleLue, partieGarder, joueeGarder, historiqueLu, VERSION } from "./rapports.js";
import { statsDe } from "../src/stats.js";
import { defile } from "./defile.js";

// how a game ends (user 02/12): « score » = the first team to GOAL, within a limit of 5 to 60 min (20 by default); « temps » = the best team after 5 to 60 min (10 by default);
// when the time runs out the leading team wins, a tie → the next point wins
const finLue = (m) => { try { m ??= JSON.parse(sessionStorage.getItem("disc-fin")); } catch {} const mins = (v, d) => Math.max(5, Math.min(60, Math.round(+v || d))); return { mode: m?.mode === "temps" ? "temps" : "score", min: mins(m?.min, 10), lim: mins(m?.lim, 20) }; };
const finTexte = (f) => (f?.mode === "temps" ? `fin au bout de ${f.min} min` : `fin aux points, ${f.lim} min au plus`);
const finChoix = (f, go) => {
  const el = Object.assign(document.createElement("div"), { className: "niveaux fin" });
  el.innerHTML = `<span>Fin</span><button data-m="score" class="${f.mode === "score" ? "on" : ""}">Aux points</button><button data-m="temps" class="${f.mode === "temps" ? "on" : ""}">Au temps</button>${f.mode === "temps" ? `<input type="range" min="5" max="60" step="1" value="${f.min}" aria-label="Durée en minutes"><b>${f.min} min</b>` : `<input type="range" min="5" max="60" step="1" value="${f.lim}" aria-label="Limite en minutes" title="Au bout de ce temps, la meilleure équipe gagne"><b>${f.lim} min max</b>`}`;
  for (const b of el.querySelectorAll("button")) b.onclick = () => go({ ...f, mode: b.dataset.m });
  const r = el.querySelector("input");
  if (r) { const k = f.mode === "temps" ? "min" : "lim", tail = k === "lim" ? " min max" : " min"; r.oninput = () => (el.querySelector("b").textContent = r.value + tail); r.onchange = () => go({ ...f, [k]: +r.value }); } // shared on release: show() redraws the row
  return el;
};

const introVoulue = () => { const q = new URLSearchParams(location.search); if (q.get("intro") === "0" || q.has("recette")) return false; try { return localStorage.getItem("tohu-intro") !== "0"; } catch { return true; } }; // ?intro=0, or localStorage tohu-intro=0 (the browser tests)
const esc = (v) => String(v ?? "").replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`); // what a player typed: never HTML
const propre = (n) => (typeof n === "string" ? n.replace(/[\u0000-\u001f\u007f<>]/g, "").trim().slice(0, 16) : ""); // a first name: short, plain text
const prenomLu = () => { try { return propre(localStorage.getItem("disc-prenom") ?? ""); } catch { return ""; } };

export const accueil = (jeu) => {
  setTimeout(fiche.prepare); // the sheet's renderer once the game is loaded, not during it: its WebGL context waited ~55 s behind the cold hero shaders, the page frozen at 10 % (07/12, laptop + a tester's Chrome)
  const TEAM = { Froid: [nom("froid", "du"), "#8fd0ff"], Désert: [nom("desert", "du"), "#f0b050"], Montagne: [nom("montagne", "du"), "#c0a080"], Campagne: [nom("campagne", "du"), "#7ad060"] }; // as the game's board
  document.head.append(Object.assign(document.createElement("style"), { textContent: CSS + NIVEAUX_CSS + fiche.CSS + LEGENDE_CSS + REGLES_CSS }));
  const root = Object.assign(document.createElement("div"), { id: "accueil" }), carte = Object.assign(document.createElement("div"), { id: "carte-vue" }), sheet = Object.assign(document.createElement("div"), { id: "fiche" });
  const compte = Object.assign(document.createElement("div"), { id: "compte" }), recap = Object.assign(document.createElement("div"), { id: "recap" });
  root.innerHTML = `<div class="haut"><h1>Tohu-Bohu<small>Huit animaux, quatre territoires : la première équipe à ${jeu.GOAL} points gagne, ou la meilleure au bout du temps</small></h1><div class="salle"><label class="prenom"><span>Ton prénom</span><input maxlength="16" autocomplete="given-name" placeholder="ex. David"></label><button class="leger mes-stats">Mes stats</button><button class="leger mes-stats voir-regles">Règles du jeu</button><div class="code"></div><div class="joueurs"></div></div></div>
<div id="etat"></div><div class="milieu"><div id="persos"></div><aside class="plan"><div class="rogne"><canvas width="440" height="440"></canvas></div><button class="voir">Voir la carte</button></aside></div><div class="bas"></div>`;
  carte.innerHTML = `<main><header><h1>La carte du monde<small>Cinq régions, une équipe par territoire autour ${nom("centre", "du")}</small></h1><button class="retour">← Retour à la room</button></header>
<div class="box plan-grand"><div class="rogne"><canvas width="1320" height="1320"></canvas></div></div><aside class="legende">${LEGENDE}</aside></main>`; // the legend alone: the rules have their own page (user 02/12: « on mélange les 2 »)
  // in the game, beside H at the bottom right (user 02/12): S dies at once (a death at random), the flag asks « J'abandonne ? » and back to the room
  const jeuBtns = Object.assign(document.createElement("div"), { id: "jeu-btns", innerHTML: `<button class="voir-regles-jeu" title="Les règles du jeu (I)">${ICONES.livre}<kbd>I</kbd></button><button class="abandon" title="Abandonner la partie (L)">${ICONES.drapeau}<kbd>L</kbd></button><button class="suicide" title="Suicide : une mort au hasard (K)">${ICONES.crane}<kbd>K</kbd></button>` });
  const quit = Object.assign(document.createElement("div"), { id: "abandon", innerHTML: `<div class="boite"><b>J'abandonne ?</b><span>La partie s'arrête pour toi, retour à la room.</span><div><button class="non">Non, je reste</button><button class="oui">Oui, j'abandonne</button></div></div>` });
  const stats = Object.assign(document.createElement("div"), { id: "stats" }), regl = Object.assign(document.createElement("div"), { id: "regles", innerHTML: regles(jeu.REGLES, jeu.GOAL) });
  document.body.append(root, carte, sheet, stats, regl, compte, recap, quit); coin().append(jeuBtns);
  for (const el of [root, carte, sheet, stats, regl, recap]) defile(el); // our own scrollbar and « more below » (defile.js)
  jeuBtns.querySelector(".suicide").onclick = () => jeu.suicide();
  const ask = (on) => { quit.classList.toggle("on", on); if (on && document.pointerLockElement) document.exitPointerLock(); };
  jeuBtns.querySelector(".abandon").onclick = () => ask(true);
  quit.onclick = (e) => { if (e.target === quit || e.target.closest(".non")) ask(false); };
  quit.querySelector(".oui").onclick = () => { ask(false); home(); };
  const $ = (s) => root.querySelector(s), pics = portraits();

  // ---- the sheets and the big map, over the room, at once; Échap or the button back
  let closeSheet = null;
  const back = () => { carte.classList.remove("on"); stats.classList.remove("on"); regl.classList.remove("on"); sheet.classList.remove("on"); closeSheet?.(); closeSheet = null; };
  const openSheet = (name) => { closeSheet?.(); closeSheet = fiche.ouvrir(sheet, name, { label: "← Retour à la room", go: back }); sheet.classList.add("on"); };
  carte.querySelector(".retour").onclick = regl.querySelector(".retour").onclick = back;
  $(".voir").onclick = () => carte.classList.add("on");
  const openRules = () => { regl.querySelector(".retour").textContent = inGame ? "← Retour au jeu" : "← Retour à la room"; regl.classList.add("on"); regl.scrollTop = 0; if (document.pointerLockElement) document.exitPointerLock(); }; // in game too, I or the book (user 05/12)
  $(".voir-regles").onclick = jeuBtns.querySelector(".voir-regles-jeu").onclick = openRules;
  addEventListener("keydown", (e) => { if (e.code === "Escape") { back(); quit.classList.remove("on"); } if (e.code === "KeyL" && !e.repeat && inGame && !recap.classList.contains("on")) ask(!quit.classList.contains("on")); if (e.code === "KeyK" && !e.repeat && inGame && !quit.classList.contains("on")) jeu.suicide(); if (e.code === "KeyI" && !e.repeat && inGame && !recap.classList.contains("on")) regl.classList.contains("on") ? back() : openRules(); }); // L: give up (user 02/12)

  // ---- the room's state: the host plays the rules on every message (its own clicks too) and sends the whole state after each change
  const asked = new URLSearchParams(location.search);
  let code = asked.get("room");
  const hosting = !code || sessionStorage.getItem("disc-host") === code; // a reload: the host hosts the same room again
  if (!code) { code = newRoomCode(); asked.set("room", code); history.replaceState(null, "", `${location.pathname}?${asked}`); } // the other parameters stay (?lag, ?n of the recette…: lost before, recette 05/12)
  if (hosting) sessionStorage.setItem("disc-host", code);
  const HOST = "hote", RELIABLE = { serialization: "json", reliable: true };
  let state = { players: [], bots: [], go: null, niveau: niveauLu(), fin: finLue(), diag: sessionStorage.getItem("disc-diag") !== "0" }, me = hosting ? HOST : null, waiting = hosting ? "Ouverture de la room…" : "Connexion à la room…", games = 0, played = null, inGame = false;
  const pickDe = (id) => state.players.find((p) => p.id === id)?.pick; // a guest's species: what the game knows it by
  const turn = () => state.players.find((p) => !p.pick); // the first arrived who has not picked yet
  const takenBy = (name) => state.players.find((p) => p.pick === name);
  const cardOf = (name) => SPECIES.find((f) => f.card.name === name)?.card;
  const teams = () => new Set([...state.players.map((p) => p.pick), ...state.bots].filter(Boolean).map((n) => cardOf(n).home)).size; // a team is a home: a game needs two
  const may = (id) => { const p = state.players.find((q) => q.id === id); return !!p && (!!p.pick || turn() === p); }; // in turn, or already picked: may switch to another free one
  const rule = (id, m) => {
    if (state.go) return;
    if (m.t === "pick" && cardOf(m.name) && !takenBy(m.name) && may(id)) {
      state.players.find((p) => p.id === id).pick = m.name;
      state.bots = state.bots.filter((b) => b !== m.name); // a player takes the species over from its bot
    }
    if (m.t === "nom") { const p = state.players.find((q) => q.id === id); if (p) p.nom = propre(m.n) || null; }
    if (id !== HOST) return;
    if (m.t === "bot" && !takenBy(m.name)) state.bots = state.bots.includes(m.name) ? state.bots.filter((b) => b !== m.name) : [...state.bots, m.name];
    if (m.t === "tous") state.bots = SPECIES.map((f) => f.card.name).filter((n) => !takenBy(n));
    if (m.t === "aucun") state.bots = [];
    if (m.t === "niveau" && NIVEAUX[m.k]) niveauGarde((state.niveau = m.k));
    if (m.t === "fin") { state.fin = finLue(m); sessionStorage.setItem("disc-fin", JSON.stringify(state.fin)); }
    if (m.t === "diagnostic") { state.diag = !!m.on; sessionStorage.setItem("disc-diag", state.diag ? "1" : "0"); }
    if (m.t === "go" && !turn() && teams() >= 2) { state.go = ++games; state.intro = introVoulue() ? (games === 1 ? "long" : "court") : null; } // the story (cine.js): whole at the evening's first game, the title only after; the host's choice for all
    sessionStorage.setItem("disc-bots", JSON.stringify(state.bots));
  };
  const conns = new Map();
  let act = () => {}, part = () => {}, count = 0, lien = null; // lien: a guest's link to the host
  // ---- the game over the network (user 02/12): the positions in binary on each link's unreliable channel, the events (a throw, a death, a limb, points) on the reliable one
  // as { t: "J", e }; the host passes a guest's events on to the others. vignette.js sets `recu` ({ etat, evt }) and counts what goes by in `vu`
  const reseau = { hote: hosting, recu: null, vu: { in: 0, inB: 0, out: 0, outB: 0, ev: {} },
    evt: (e) => { const m = { t: "J", e }; if (hosting) { for (const c of conns.values()) if (c.open) c.send(m); } else if (lien?.open) lien.send(m); },
    etat: (b) => { if (hosting) { for (const c of conns.values()) c.etat?.send(b); } else lien?.etat?.send(b); } };
  const share = () => { for (const [id, c] of conns) if (c.open) c.send({ state, you: id }); show(); if (state.go && state.go !== played) play(); };
  if (hosting) {
    state.players.push({ id: HOST, n: ++count, pick: null, nom: prenomLu() || null });
    state.bots = JSON.parse(sessionStorage.getItem("disc-bots") ?? "[]");
    act = (m) => { rule(HOST, m); share(); };
    part = (c) => { if (!conns.has(c.peer)) return; const pk = pickDe(c.peer); if (inGame && pk) jeu.quitte(pk); conns.delete(c.peer); pingDe.delete(c.peer); vuDe.delete(c.peer); state.players = state.players.filter((p) => p.id !== c.peer); share(); }; // gone: a closed link, or silent too long
    const open = (tries = 0) => {
      const peer = hostRoom(code, {
        onOpen: () => { waiting = null; show(); },
        onJoin: (c) => { vuDe.set(c.peer, performance.now()); c.etat = canalEtat(c, (b) => reseau.recu?.etat(b, pickDe(c.peer))); conns.set(c.peer, c); state.players.push({ id: c.peer, n: ++count, pick: null }); share(); },
        onData: (c, m) => { vuDe.set(c.peer, performance.now()); if (m?.t === "J") { if (reseau.recu?.evt(m.e, pickDe(c.peer))) for (const [id, o] of conns) if (id !== c.peer && o.open) o.send(m); return; } /* passed on only once checked: a guest speaks for its own body */ if (m?.t === "p") { if (c.open) c.send({ t: "P", k: m.k }); return void pingDe.set(c.peer, m.r); } if (m?.t === "rapport") return void recu(c.peer, m.r); if (m?.t === "D") return void (m.fin ? finale(c.peer, m.fin) : ajoute(c.peer, m.r)); rule(c.peer, m); share(); },
        onLeave: (c) => part(c),
        onError: (e) => { if (e.type === "unavailable-id" && tries < 20) { peer.destroy(); waiting = "La room se rouvre…"; show(); setTimeout(() => open(tries + 1), 1500); } else { waiting = null; show(); } }, // the network down: the host plays alone
      });
    };
    if (window.Peer) open(); else waiting = null; // no PeerJS (offline): a game alone with bots
  } else {
    const join = () => {
      let link = null;
      const peer = joinRoom(code, {
        onOpen: (c) => { link = lien = c; pongT = performance.now(); c.etat = canalEtat(c, (b) => reseau.recu?.etat(b, HOST)); waiting = null; act = (m) => c.send(m); if (prenom) act({ t: "nom", n: prenom }); },
        onData: (m) => { if (m?.t === "version") { link.fini = true; lien = null; act = () => {}; waiting = `L'hôte a une autre version du jeu (${m.v}, toi ${JEU}) : rechargez la page tous les deux (Cmd+Shift+R)`; show(); return void setTimeout(() => peer.destroy(), 500); } if (m?.t === "exclu") { link.fini = true; lien = null; act = () => {}; waiting = "L'hôte t'a retiré de la room : recharge la page pour revenir"; show(); return void setTimeout(() => peer.destroy(), 500); } if (m?.t === "J") return void reseau.recu?.evt(m.e, HOST); if (m?.t === "P") return void pong(m.k); state = m.state; me = m.you; show(); if (state.go && state.go !== played) { if (pickDe(me)) play(); else played = state.go; } }, // arrived during a game (a reload too): the next one
        onClose: () => { if (link?.fini) return; if (link) link.fini = true; act = () => {}; lien = null; waiting = "L'hôte est parti : on attend qu'il revienne…"; if (inGame && !recap.classList.contains("on")) { toast("L'hôte a quitté la partie : retour à la room"); home(); } show(); peer.destroy(); setTimeout(join, 2000); },
        onError: (e) => { waiting = e.type === "peer-unavailable" ? "En attente de l'hôte…" : `Erreur réseau : ${e.type}`; show(); if (!link) { peer.destroy(); setTimeout(join, 2000); } },
      }, RELIABLE);
    };
    if (window.Peer) join(); else waiting = "Hors ligne : impossible de rejoindre la room";
  }

  // ---- network readings (user 02/12: « le ping avec l'host etc … aussi envoyé dans le rapport »): a guest pings the host every second on the room's link,
  // the host answers at once and learns each guest's ping from the next one; WebRTC's own stats tell the path (local, direct, TURN relay), its RTT and the bytes
  const pingDe = new Map(), sent = new Map(), pings = [], prev = new Map(), vuDe = new Map(), SILENCE = 8000; let seq = 0, net = null, pongT = 0; // SILENCE: no word for that long = gone (a crashed tab, a cut network: WebRTC takes far longer to tell)
  const pong = (k) => { pongT = performance.now(); const t = sent.get(k); if (t == null) return; sent.delete(k); pings.push(Math.round(performance.now() - t)); if (pings.length > 30) pings.shift(); };
  const PATH = { host: "réseau local", srflx: "direct", prflx: "direct", relay: "relais TURN" };
  const voie = async (c) => { // the pair of candidates in use on a link, and its bytes per second since the last look
    const pc = c?.peerConnection; if (!pc) return null;
    const st = await pc.getStats(); let pair = null;
    st.forEach((r) => { if (r.type === "transport" && r.selectedCandidatePairId) pair = st.get(r.selectedCandidatePairId); });
    st.forEach((r) => { if (!pair && r.type === "candidate-pair" && r.nominated && r.state === "succeeded") pair = r; });
    if (!pair) return null;
    const lo = st.get(pair.localCandidateId), re = st.get(pair.remoteCandidateId), now = performance.now(), was = prev.get(c) ?? { t: now, up: pair.bytesSent, down: pair.bytesReceived }, dt = Math.max(0.001, (now - was.t) / 1000);
    prev.set(c, { t: now, up: pair.bytesSent, down: pair.bytesReceived });
    return { chemin: PATH[lo?.candidateType === "relay" || re?.candidateType === "relay" ? "relay" : lo?.candidateType] ?? "?", local: lo?.candidateType, distant: re?.candidateType, protocole: lo?.protocol,
      iceRttMs: pair.currentRoundTripTime != null ? Math.round(pair.currentRoundTripTime * 1000) : null, montantOctetsS: Math.round((pair.bytesSent - was.up) / dt), descendantOctetsS: Math.round((pair.bytesReceived - was.down) / dt),
      canal: c.dataChannel ? { ordonne: c.dataChannel.ordered, renvoisMax: c.dataChannel.maxRetransmits, attente: c.dataChannel.bufferedAmount } : null };
  };
  const ko = (b) => (b == null ? "?" : (b / 1000).toFixed(1));
  const ligne = (v) => (v ? `${v.chemin}${v.protocole ? ` ${v.protocole}` : ""}${v.iceRttMs != null ? ` · réseau seul ${v.iceRttMs} ms` : ""} · ↑ ${ko(v.montantOctetsS)} ↓ ${ko(v.descendantOctetsS)} ko/s` : "chemin ?");
  const mesurer = async () => {
    const now = performance.now(), panel = document.querySelector("#perf");
    if (now - (mesurer.t ?? now) > 2500) { for (const id of vuDe.keys()) vuDe.set(id, now); pongT = now; } mesurer.t = now; // this page froze itself (shaders, a slow machine): the others' silence is ours, start again
    if (hosting) { for (const [id, c] of conns) if (now - (vuDe.get(id) ?? now) > SILENCE) { c.close(); part(c); } } else if (lien?.open && now - pongT > SILENCE) lien.close(); // close() fires their « close »: gone, the game goes on without them
    if (lien?.open) {
      for (const [k, t] of sent) if (now - t > 3000) { sent.delete(k); pings.push(null); if (pings.length > 30) pings.shift(); } // no answer in 3 s: lost
      sent.set(++seq, now); lien.send({ t: "p", k: seq, r: net?.pingMs ?? null });
    }
    const v = reseau.vu, was = mesurer.vu ?? v, pos = { recuesParS: v.in - was.in, envoyeesParS: v.out - was.out, octetsRecusParS: v.inB - was.inB, octetsEnvoyesParS: v.outB - was.outB, evenementsRecus: { ...v.ev }, simule }; mesurer.vu = { ...v };
    const due = ++tick % 10 === PHASE && diagOn();
    if (!panel && net && !due) return; // WebRTC's stats only while the panel is open (the report is sent from it), or for « Diagnostic auto »
    const ok = pings.filter((x) => x != null), d = ok.slice(1).map((x, j) => Math.abs(x - ok[j]));
    net = hosting ? { role: "hôte", positions: pos, invites: await Promise.all([...conns].map(async ([id, c]) => ({ de: qui(id), pingMs: pingDe.get(id) ?? null, ...(await voie(c).catch(() => null)) }))) }
      : { role: "invité", positions: pos, relie: !!lien?.open, pingMs: ok.at(-1) ?? null, moyenMs: ok.length ? Math.round(ok.reduce((a, b) => a + b, 0) / ok.length) : null, minMs: ok.length ? Math.min(...ok) : null, maxMs: ok.length ? Math.max(...ok) : null,
        gigueMs: d.length ? Math.round(d.reduce((a, b) => a + b, 0) / d.length) : null, perdus: pings.length - ok.length, sur: pings.length, ...(await voie(lien).catch(() => null)) };
    if (due) diag(net);
    if (!panel) return;
    const el = panel.querySelector(".reseau") ?? panel.insertBefore(Object.assign(document.createElement("div"), { className: "reseau dim" }), panel.querySelector(".envoi"));
    el.innerHTML = hosting ? (net.invites.length ? net.invites.map((g) => `${g.de} : ping ${g.pingMs ?? "?"} ms · ${ligne(g)}`).join("<br>") : "Réseau : tu es l'hôte, aucun joueur relié")
      : lien?.open ? `Ping hôte ${net.pingMs ?? "?"} ms (${net.minMs ?? "?"}–${net.maxMs ?? "?"}) · gigue ${net.gigueMs ?? "?"} ms · perdus ${net.perdus}/${net.sur}<br>${ligne(net)}` : "Réseau : pas relié à l'hôte";
    if (pos.recuesParS || pos.envoyeesParS) el.innerHTML += `<br>Positions : ${pos.envoyeesParS}/s envoyées, ${pos.recuesParS}/s reçues (${pos.recuesParS ? Math.round(pos.octetsRecusParS / pos.recuesParS) : 0} o le paquet)`;
    if (simule) el.innerHTML += `<br><b>Mauvais réseau simulé</b> : +${simule.lag} ms, gigue ${simule.gigue} ms, perte ${Math.round(simule.perte * 100)} %`;
  };
  if (window.Peer) setInterval(() => void mesurer().catch(() => {}), 1000);

  // ---- « Diagnostic auto » (user 02/12: « les autres machines enverraient périodiquement des données sur leur situation network et perf … faudrait pas que ça poutre la
  // connexion … on stocke ça en vue d'une analyse post game »): every 10 s each machine sums up its last seconds in ≈ 400 B (a random phase, so the guests don't all send
  // at once; skipped when the link is clogged); at the end each guest sends its machine and console once. The host keeps it all per game (rapports.js, IndexedDB), ?debug « Parties »
  const PHASE = Math.floor(Math.random() * 10), images = { n: 0, pire: 0, t: 0, depuis: 0 };
  let tick = 0, debut = 0, partie = null, fini = true, evVus = {}, errVue = -1, compteur = false;
  const diagOn = () => state.diag && inGame && !fini && (hosting ? !!partie : !!lien?.open);
  const compteImages = (t) => { if (images.t) { images.n++; images.pire = Math.max(images.pire, t - images.t); } images.t = t; requestAnimationFrame(compteImages); }; // the frames as shown, whatever their cost
  const ERR = new Set(["error", "erreur"]);
  const echantillon = (n) => {
    const now = performance.now(), ev = {}, log = consoleLue();
    for (const [k, v] of Object.entries(reseau.vu.ev)) if (v > (evVus[k] ?? 0)) ev[k] = v - (evVus[k] ?? 0);
    evVus = { ...reseau.vu.ev };
    const err = log.filter((c) => ERR.has(c.k) && c.t > errVue).slice(-5).map((c) => c.m.slice(0, 200)); errVue = log.at(-1)?.t ?? errVue; // only the new ones
    const s = { s: Math.round((now - debut) / 1000), img: +(images.n / Math.max(1, (now - images.depuis) / 1000)).toFixed(1), pireMs: Math.round(images.pire), pos: [n.positions.envoyeesParS, n.positions.recuesParS], ev, err };
    Object.assign(images, { n: 0, pire: 0, depuis: now });
    if (hosting) s.invites = n.invites.map((g) => ({ de: g.de, ping: g.pingMs, chemin: g.chemin, rttIce: g.iceRttMs, haut: g.montantOctetsS, bas: g.descendantOctetsS, attente: g.canal?.attente }));
    else {
      const p = pings.slice(-10), ok = p.filter((x) => x != null), d = ok.slice(1).map((x, j) => Math.abs(x - ok[j])), moy = (l) => (l.length ? Math.round(l.reduce((a, b) => a + b, 0) / l.length) : null);
      Object.assign(s, { ping: ok.length ? [Math.min(...ok), moy(ok), Math.max(...ok)] : null, gigue: moy(d), perdus: p.length - ok.length, chemin: n.chemin, rttIce: n.iceRttMs, haut: n.montantOctetsS, bas: n.descendantOctetsS, attente: n.canal?.attente });
    }
    return s;
  };
  const sauver = () => partie && void partieGarder(partie).catch((e) => console.warn("diagnostic non gardé", e));
  const joueur = (id) => (partie.joueurs[qui(id)] ??= { espece: pickDe(id) ?? null, echantillons: [] });
  const objet = (r, max) => !!r && typeof r === "object" && !Array.isArray(r) && JSON.stringify(r).length <= max; // from the network: an object, not too big, else dropped
  const ajoute = (id, r) => { if (!partie || !objet(r, 4000)) return; const l = joueur(id).echantillons; if (l.length < 720) l.push({ ...r, recuS: Math.round((performance.now() - debut) / 1000) }); }; // 2 h at most
  const finale = (id, r) => { if (!partie || !objet(r, 200000)) return; joueur(id).fin = r; sauver(); };
  const diag = (n) => {
    const s = echantillon(n);
    if (hosting) { ajoute(HOST, s); if (joueur(HOST).echantillons.length % 6 === 0) sauver(); } // kept every minute: a closed tab loses one minute at most
    else if ((lien.dataChannel?.bufferedAmount ?? 0) < 64000) lien.send({ t: "D", r: s }); // a clogged link: this one skipped, the game first
  };
  const bilan = () => { // once a game: the end, or giving up before it
    if (fini) return; fini = true;
    if (!state.diag) return;
    const fin = { machine: machine(window.renderer), console: consoleLue() };
    if (hosting) { if (partie) { partie.dureeS = Math.round((performance.now() - debut) / 1000); joueur(HOST).fin = fin; sauver(); } }
    else if (lien?.open) lien.send({ t: "D", fin });
  };
  const diagDebut = (mine, humains) => {
    debut = performance.now(); fini = false; evVus = { ...reseau.vu.ev }; errVue = consoleLue().at(-1)?.t ?? -1; Object.assign(images, { n: 0, pire: 0, t: 0, depuis: debut });
    if (!compteur) { compteur = true; requestAnimationFrame(compteImages); }
    partie = hosting && humains.length && state.diag ? { id: Date.now(), date: new Date().toISOString(), room: code, niveau: state.niveau, fin: state.fin, bots: state.bots, joueurs: { [qui(HOST)]: { espece: mine ?? null, echantillons: [] } } } : null;
  };

  // ---- debug reports (rapports.js, user 02/12): a player's goes to the host, who keeps it for ?debug; the host's own is kept at once
  const qui = (id) => { const p = state.players.find((q) => q.id === id); return `${id === HOST ? "Hôte" : `Joueur ${p?.n ?? "?"}`}${p?.nom ? ` (${p.nom})` : ""}`; };
  const toast = (t) => { const d = Object.assign(document.createElement("div"), { className: "toast-rapport", textContent: t }); document.body.append(d); setTimeout(() => d.remove(), 4000); };
  const recu = (id, r) => { // from the network: an object, not too big, else dropped
    if (!r || typeof r !== "object" || Array.isArray(r) || JSON.stringify(r).length > 200000) return;
    garder({ ...r, de: qui(id), recu: new Date().toISOString() });
    toast(`Rapport de debug reçu de ${qui(id)} : à lire dans le mode debug`);
  };
  addEventListener("tohu-rapport", (e) => {
    e.detail.reseau = net; // the last second's readings (the panel is open: the button is in it)
    if (hosting) { garder({ ...e.detail, de: qui(HOST), recu: new Date().toISOString() }); e.reponse = "Gardé ✓ (tu es l'hôte)"; }
    else if (!waiting) { act({ t: "rapport", r: e.detail }); e.reponse = "Envoyé ✓"; }
    else e.reponse = "Hôte injoignable";
  });

  // ---- « Jouer »: the world set up at once, 3 2 1, then play; the host's click also takes the mouse
  const play = () => {
    played = state.go; inGame = true;
    back();
    const mine = state.players.find((p) => p.id === me)?.pick;
    const humains = state.players.filter((p) => p.pick && p.id !== me).map((p) => p.pick); // the other humans: puppets moved by the network
    const noms = Object.fromEntries(state.players.filter((p) => p.pick && p.nom).map((p) => [p.pick, p.nom]));
    recap.classList.remove("on"); // « Revanche »: straight from the recap
    jeu.lancer({ room: code, moi: mine, bots: state.bots, niveau: state.niveau ?? "normal", fin: state.fin, humains, reseau: humains.length ? reseau : null, noms, intro: state.intro ?? null });
    joue = { prenom, avecBots: state.bots.length > 0 }; // kept in the history at the end, or when given up
    diagDebut(mine, humains);
    if (hosting && navigator.userActivation?.isActive) window.renderer?.domElement.requestPointerLock?.()?.catch?.(() => {}); // refused: the click after « Go » takes it
  };
  addEventListener("tohu-compte", () => { // the game says when: after the intro, or at once
    compte.className = "on"; document.body.classList.add("compte");
    ["3", "2", "1", "Go !"].forEach((n, k) => setTimeout(() => { compte.innerHTML = `<b class="${k === 3 ? "go" : ""}">${n}</b>`; }, k * 1000));
    setTimeout(() => document.body.classList.remove("compte"), 3000);
    setTimeout(() => (compte.className = ""), 3700);
  });
  addEventListener("tohu-fin", (e) => { bilan(); retiens(e.detail, false); showRecap(e.detail); });
  const home = () => {
    bilan(); if (joue) retiens(jeu.etatPartie(), true); recap.classList.remove("on"); compte.className = ""; document.body.classList.remove("compte"); inGame = false;
    jeu.versAccueil();
    if (hosting) { state.go = null; share(); } else show();
  };
  const finRevue = () => { revue = false; recap.classList.remove("on"); stats.style.visibility = root.style.visibility = ""; }; // an old recap seen from « Mes stats »: back there
  recap.addEventListener("click", (e) => { const b = e.target.closest("button"); if (!b) return; if (b.classList.contains("vers-stats")) finRevue(); if (b.classList.contains("vers-room")) home(); if (b.classList.contains("revanche")) { home(); act({ t: "go" }); } }); // buttons only (user 05/12: a dignified end, nothing lost to a stray click)

  // ---- the machine's history and each player's stats (user 02/12: « garder un historique des parties jouées … que chaque joueur ait ses statistiques globales … tous les persos
  // qu'il a joués avec les stats par perso … le fait de le changer passe à un autre joueur … on sépare (dès qu'il y a un bot → avec bots) »): rapports.js « historique », src/stats.js
  let joue = null, revue = false, prenom = prenomLu(), vue = "humains";
  const retiens = (R, abandon) => { // once a game; given up = played and lost
    const j = joue; joue = null;
    if (!j?.prenom || !R?.me) return;
    const ligne = R.rows.find((r) => r.name === R.me), home = ligne?.home;
    void joueeGarder({ id: Date.now(), date: new Date().toISOString(), version: VERSION, prenom: j.prenom, moi: R.me, avecBots: j.avecBots, mode: R.mode, minutes: +R.minutes.toFixed(1), gagne: !abandon && !!R.team && R.team === home, abandon, ligne, R }).catch((e) => console.warn("partie non gardée", e));
  };
  const pct = (a, b) => (b ? `${Math.round((a / b) * 100)} %` : "–"), kd = (t) => (t.morts ? (t.kills / t.morts).toFixed(2) : t.kills ? "∞" : "–"), moy = (a, b) => (b ? (a / b).toFixed(1) : "–");
  const montreStats = async () => {
    const h = await historiqueLu().catch(() => []), S = statsDe(h, prenom), c = S[vue], T = c.total;
    const fiche = (n) => SPECIES.find((f) => f.card.name === n)?.card;
    stats.innerHTML = `<main><header><h1>Mes stats<small>${prenom ? `${esc(prenom)} · ` : ""}version ${VERSION} du jeu · gardées sur cette machine, elles repartent de zéro à la prochaine version</small></h1><button class="retour">← Retour à la room</button></header>
${!prenom ? `<section class="box"><p>Écris ton prénom en haut de la room : tes parties sont gardées sous ce prénom.</p></section>` : `<div class="onglets"><button data-v="humains" class="${vue === "humains" ? "on" : ""}">Entre humains <b>${S.humains.total.parties}</b></button><button data-v="bots" class="${vue === "bots" ? "on" : ""}">Avec des bots <b>${S.bots.total.parties}</b></button></div>
${!T.parties ? `<section class="box"><p>Aucune partie ${vue === "humains" ? "entre humains" : "avec des bots"} encore. ${vue === "humains" ? "Une partie compte ici quand il n'y a aucun bot." : ""}</p></section>` : `
<section class="box chiffres">${[["Parties", T.parties], ["Victoires", `${T.victoires} · ${pct(T.victoires, T.parties)}`], ["Abandons", T.abandons], ["Points", `${T.points} · ${moy(T.points, T.parties)} / partie`], ["Kills", T.kills], ["Morts", T.morts], ["K/D", kd(T)], ["Membres", T.membres], ["Exploits", T.exploits], ["Meilleure série", T.serie], ["Temps de jeu", `${Math.round(T.minutes)} min`]].map(([k, v]) => `<div><span>${k}</span><b>${v}</b></div>`).join("")}</section>
<section class="box"><h2>Par animal</h2><table><tr><th>Animal</th><th>Parties</th><th>Victoires</th><th>Points / partie</th><th>Kills</th><th>Morts</th><th>K/D</th><th>Membres</th><th>Exploits</th><th>Série</th></tr>${Object.entries(c.especes).sort((p, q) => q[1].parties - p[1].parties).map(([n, t]) => `<tr style="--hue:${fiche(n)?.hue ?? "#fff"}"><td><span class="qui"><img src="${portrait(n, "tete")}" alt="">${fiche(n)?.nick ?? esc(n)}<em>${esc(n)}</em></span></td><td>${t.parties}</td><td>${t.victoires} · ${pct(t.victoires, t.parties)}</td><td>${moy(t.points, t.parties)}</td><td>${t.kills}</td><td>${t.morts}</td><td>${kd(t)}</td><td>${t.membres}</td><td>${t.exploits}</td><td>${t.serie}</td></tr>`).join("")}</table></section>
<section class="box"><h2>Dernières parties</h2><table><tr><th>Quand</th><th>Animal</th><th>Résultat</th><th>Points</th><th>Kills</th><th>Morts</th><th>Durée</th><th></th></tr>${c.parties.slice(0, 20).map((p, k) => `<tr><td>${new Date(p.date).toLocaleString("fr-FR", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" })}</td><td>${fiche(p.moi)?.nick ?? esc(p.moi)}</td><td class="${p.gagne ? "gagne" : ""}">${p.abandon ? "Abandon" : p.gagne ? "Victoire" : "Défaite"}</td><td>${p.ligne?.pts ?? 0}</td><td>${p.ligne?.kills ?? 0}</td><td>${p.ligne?.deaths ?? 0}</td><td>${Math.max(1, Math.round(p.minutes))} min</td><td>${p.abandon ? "" : `<button class="leger" data-r="${k}">Récap</button>`}</td></tr>`).join("")}</table></section>`}`}</main>`;
    stats.querySelector(".retour").onclick = back;
    for (const b of stats.querySelectorAll("[data-v]")) b.onclick = () => { vue = b.dataset.v; montreStats(); };
    for (const b of stats.querySelectorAll("[data-r]")) b.onclick = () => { revue = true; stats.style.visibility = root.style.visibility = "hidden"; showRecap(c.parties[+b.dataset.r].R); }; // the stats would show through the recap
    stats.classList.add("on");
  };
  $(".mes-stats").onclick = () => void montreStats();
  const champ = $(".prenom input");
  champ.value = prenom;
  champ.oninput = () => { prenom = propre(champ.value); try { localStorage.setItem("disc-prenom", prenom); } catch {} show(); }; // another first name = another player
  champ.onchange = () => act({ t: "nom", n: prenom }); // shared with the room when typed

  // ---- the recap's trophies (user 05/12: « une fin de partie digne »): the best of each kind, a face, a funny title, the number
  const TROPHEES = [["kills", "Grand chasseur", "kills"], ["limbs", "Collectionneur de pattes", "membres arrachés"], ["feats", "Artiste", "exploits"], ["best", "Inarrêtable", "kills d'affilée"], [(r) => (r.par?.take ?? 0) + (r.par?.hold ?? 0), "Bâtisseur", "points de monuments"], [(r) => r.par?.essence ?? 0, "Ramasse-âmes", "points d'essences"], ["deaths", "Abonné au cimetière", "morts"]];
  const trophees = (rows, who) => {
    const cartes = TROPHEES.map(([k, t, u]) => { const v = (r) => (typeof k === "function" ? k(r) : r[k] ?? 0), r = [...rows].sort((p, q) => v(q) - v(p) || q.pts - p.pts)[0]; return r && v(r) > 0 ? `<div class="trophee" style="--hue:${r.hue}"><img src="${pics.get(r.name)}" alt=""><span><b>${t}</b>${who(r)}<em>${v(r)} ${u}</em></span></div>` : ""; }).join("");
    return cartes ? `<section class="trophees"><h2>Trophées</h2><div>${cartes}</div></section>` : "";
  };
  // the teams' points over the game (vignette.js samples them every 10 s): one line a team in its colour, dashes and its name at the end so it never rests on colour alone; hover: the values at that minute
  const DASH = { Froid: "", Désert: "", Montagne: "7 5", Campagne: "2 4" };
  const courbe = (R, sum) => {
    const C = R.courbe ?? []; if (C.length < 2) return "";
    const W = 900, H = 230, L = 34, B = 26, T = 12, Rm = 150, tm = Math.max(1, C.at(-1)[0]), homes = Object.keys(C.at(-1)[1]), top = Math.max(10, ...C.flatMap(([, o]) => Object.values(o)));
    const x = (m) => L + (m / tm) * (W - L - Rm), y = (v) => H - B - (v / top) * (H - B - T);
    const grid = [0, 0.5, 1].map((f) => Math.round(top * f)).map((v) => `<line x1="${L}" x2="${W - Rm}" y1="${y(v)}" y2="${y(v)}"/><text x="${L - 6}" y="${y(v) + 4}" text-anchor="end">${v}</text>`).join("");
    const pas = tm > 30 ? 10 : tm > 10 ? 5 : tm > 4 ? 2 : 1, mins = Array.from({ length: Math.floor(tm / pas) + 1 }, (_, i) => i * pas).map((m) => `<text x="${x(m)}" y="${H - 6}" text-anchor="middle">${m} min</text>`).join("");
    const ends = homes.map((h) => [h, C.at(-1)[1][h] ?? 0]).sort((a, b) => b[1] - a[1]); let last = -Infinity; const labY = {}; // the end labels by their line, highest first, each pushed down 16 px at least below the one above
    for (const [h, v] of ends) { labY[h] = Math.max(y(v) + 4, last + 16); last = labY[h]; }
    const lines = homes.map((h) => `<polyline style="--hue:${TEAM[h][1]}" stroke-dasharray="${DASH[h]}" points="${C.map(([m, o]) => `${x(m).toFixed(1)},${y(o[h] ?? 0).toFixed(1)}`).join(" ")}"/><text class="fin" x="${W - Rm + 8}" y="${labY[h]}">${TEAM[h][0].replace(/^(de la |du |de l'|des |de )/, "")} · ${C.at(-1)[1][h] ?? 0}</text>`).join("");
    return `<section class="courbe"><h2>La partie, minute par minute</h2><svg viewBox="0 0 ${W} ${H}" role="img" aria-label="Points des équipes au fil de la partie">${grid}${mins}${lines}<line class="curseur" y1="${T}" y2="${H - B}"/><rect class="zone" x="${L}" y="${T}" width="${W - L - Rm}" height="${H - B - T}"/></svg><div class="bulle-courbe"></div></section>`;
  };
  const survolCourbe = (svg, R) => {
    const C = R.courbe, tm = Math.max(1, C.at(-1)[0]), cur = svg.querySelector(".curseur"), tip = svg.parentElement.querySelector(".bulle-courbe"), W = 900, L = 34, Rm = 150;
    svg.querySelector(".zone").onpointermove = (e) => {
      const b = svg.getBoundingClientRect(), m = (((e.clientX - b.left) / b.width) * W - L) / (W - L - Rm) * tm, s = C.reduce((p, q) => (Math.abs(q[0] - m) < Math.abs(p[0] - m) ? q : p)), px = L + (s[0] / tm) * (W - L - Rm);
      cur.setAttribute("x1", px); cur.setAttribute("x2", px); cur.style.opacity = 1;
      tip.innerHTML = `<b>${Math.floor(s[0])} min ${String(Math.round((s[0] % 1) * 60)).padStart(2, "0")}</b>${Object.entries(s[1]).sort((a, c) => c[1] - a[1]).map(([h, v]) => `<span style="--hue:${TEAM[h][1]}"><i></i>${TEAM[h][0].replace(/^(de la |du |de l'|des |de )/, "")}<em>${v}</em></span>`).join("")}`;
      tip.style.left = `${((px / W) * b.width).toFixed(0)}px`; tip.style.opacity = 1;
    };
    svg.querySelector(".zone").onpointerleave = () => { cur.style.opacity = 0; tip.style.opacity = 0; };
  };
  // ---- the recap, over the world: the team that won, the podium, every player's line
  const showRecap = (R) => {
    if (document.pointerLockElement) document.exitPointerLock();
    const sum = (h) => R.rows.filter((r) => r.home === h).reduce((n, r) => n + r.pts, 0), mine = R.rows.find((r) => r.name === R.me)?.home;
    const rows = [...R.rows].sort((p, q) => sum(q.home) - sum(p.home) || (q.home === mine) - (p.home === mine) || q.home.localeCompare(p.home) || q.pts - p.pts || q.kills - p.kills), rank = (r) => rows.filter((o) => o.pts > r.pts).length + 1, win = rows.find((r) => r.name === R.winner) ?? rows[0];
    const teamRank = (h) => new Set(rows.filter((o) => sum(o.home) > sum(h)).map((o) => o.home)).size + 1, champ = R.team ?? win.home, who = (r) => (r.name === R.me ? "Toi" : r.bot ? `${r.nick} (bot)` : r.nick);
    const ORIG = [["Monuments", "take", "hold"], ["Kills", "kill"], ["Poussées", "push"], ["Essences", "essence"], ["Membres", "limb", "total"], ["Exploits", "feat"]]; // where the points came from (user 02/12)
    const orig = (rs) => ORIG.map(([t, ...ks]) => [t, rs.reduce((n, r) => n + ks.reduce((m, k) => m + (r.par?.[k] ?? 0), 0), 0)]).filter(([, n]) => n).sort((a, b) => b[1] - a[1]);
    const pills = (rs) => orig(rs).map(([t, n]) => `<span class="orig">${t} <b>${n}</b></span>`).join("");
    const podium = [...R.rows].sort((p, q) => q.pts - p.pts || q.kills - p.kills); // the podium stays the players' own points
    recap.innerHTML = `<main><h1>${champ === mine ? "Ton équipe gagne !" : `L'équipe ${TEAM[champ][0]} gagne !`}<small>${sum(champ)} points pour l'équipe, ${win.name === R.me ? "dont le coup final par toi" : `coup final : ${win.nick}`} · ${Math.max(1, Math.round(R.minutes))} min de partie</small></h1>
<div class="podium">${[podium[1], podium[0], podium[2]].filter(Boolean).map((r) => `<div class="marche r${rank(r)}" style="--hue:${r.hue}"><img src="${pics.get(r.name)}" alt=""><div class="socle"><b>${rank(r)}</b><strong>${who(r)}</strong>${r.alias ? `<small>alias ${esc(r.alias)}</small>` : ""}<span>${r.pts} points</span></div></div>`).join("")}</div>
<table><tr><th>#</th><th>Joueur</th><th>Points</th><th>Kills</th><th>Morts</th><th>Membres</th><th>Exploits</th><th>Série</th></tr>${rows.map((r, k) => `${rows[k - 1]?.home !== r.home ? `<tr class="eq" style="--hue:${TEAM[r.home][1]}"><td>${teamRank(r.home)}</td><td>Équipe ${TEAM[r.home][0]}</td><td class="pts">${sum(r.home)}</td><td colspan="5" class="origs">${pills(rows.filter((o) => o.home === r.home))}</td></tr>` : ""}<tr class="${r.name === R.me ? "moi" : ""}" style="--hue:${r.hue}" title="${orig([r]).map(([t, n]) => `${t} ${n}`).join(" · ")}"><td>${rank(r)}</td><td><span class="qui"><i></i>${who(r)}${r.title ? `<b class="titre-vif" title="${esc(sens(r.title))}">${esc(r.title)}</b>` : ""}<em>${r.alias ? `alias ${esc(r.alias)} · ` : ""}${r.name} · ${HOME[r.home] ? nom(HOME[r.home]) : esc(r.home)}</em></span></td><td class="pts">${r.pts}</td><td>${r.kills}</td><td>${r.deaths}</td><td>${r.limbs}</td><td>${r.feats}</td><td>${r.best}</td></tr>`).join("")}</table>
<span class="note">Monuments : prise et tenue · Essences : les points d'un kill, gagnés par qui ramasse l'essence · Poussées : dans la lave, l'eau ou le vide, gagnés tout de suite</span>
${trophees(R.rows, who)}${courbe(R, sum)}
<div class="boutons">${revue ? `<button class="vers-stats">← Retour à mes stats</button>` : `<button class="vers-room">← Retour à la room</button>${hosting ? `<button class="revanche">Revanche</button>` : `<span class="note">L'hôte peut relancer une revanche</span>`}`}</div></main>`;
    back(); recap.classList.add("on"); recap.scrollTop = 0;
    const svg = recap.querySelector(".courbe svg"); if (svg) survolCourbe(svg, R);
  };

  // ---- the room
  let drawn = null;
  const show = () => {
    const now = turn(), mine = state.players.find((p) => p.id === me), link = `${location.origin}${location.pathname}?room=${code}`;
    $(".code").innerHTML = `<span>Room</span><b>${code}</b><button class="copie" title="${link}">Copier le lien</button>`;
    $(".copie").onclick = () => { navigator.clipboard?.writeText(link); $(".copie").textContent = "Lien copié !"; };
    $(".joueurs").innerHTML = state.players.map((p) => { const f = cardOf(p.pick); return `<span class="j ${p === now ? "tour" : ""} ${p.id === me ? "moi" : ""}" style="${f ? `--hue:${f.hue}` : ""}">${f ? `<img src="${portrait(f.name, "tete")}" alt="">` : `<i>${p.n}</i>`}${p.nom ? esc(p.nom) : p.id === HOST ? "Hôte" : `Joueur ${p.n}`}${p.nom && p.id === HOST ? " · hôte" : ""}${p.id === me ? " · toi" : ""}${hosting && p.id !== HOST ? `<button class="exclure" data-id="${esc(p.id)}" title="Retirer de la room">✕</button>` : ""}</span>`; }).join("") + (state.bots.length ? `<span class="j"><i>🤖</i>${state.bots.length} bot${state.bots.length > 1 ? "s" : ""}</span>` : "");
    $(".joueurs").onclick = (e) => { const c = conns.get(e.target.closest(".exclure")?.dataset.id); if (!c) return; if (c.open) c.send({ t: "exclu" }); part(c); setTimeout(() => c.close(), 300); }; // the host removes a player (user 05/12: one who never picks blocks the room); the close waits for the word to go
    const et = $("#etat");
    et.className = !waiting && mine && (now === mine || !prenom) && !state.go ? "toi" : "";
    $(".prenom").classList.toggle("vide", !prenom);
    et.textContent = waiting ?? (state.go ? (inGame ? "La partie est en cours…" : "Une partie est en cours : tu joueras la suivante") : !mine ? "…" : !prenom ? "Écris ton prénom en haut" : now === mine ? "Choisis ton animal !" : now ? `${now.id === HOST ? "L'hôte" : `Joueur ${now.n}`} choisit son animal…` : teams() < 2 ? (hosting ? "Une seule équipe : ajoute un bot d'un autre territoire" : "Une seule équipe : il en faut deux") : hosting ? "Ajoute des bots si tu veux, puis joue !" : "L'hôte va lancer la partie");
    const free = !waiting && mine && may(me) && !state.go && !!prenom; // a first name first: the stats are kept under it
    const card = ({ card: c }) => {
      const who = takenBy(c.name), bot = state.bots.includes(c.name), mineP = who?.id === me;
      const tag = mineP ? `<span class="tag mien">Toi</span>` : who ? `<span class="tag">${who.id === HOST ? "Hôte" : `Joueur ${who.n}`}</span>` : bot && !hosting ? `<span class="tag bot">Bot</span>` : "";
      return `<div class="p ${who ? (mineP ? "mien" : "pris") : "libre"} ${!who && free ? "choix" : ""}" data-n="${c.name}" style="--hue:${c.hue}">${tag}${hosting && !who && !state.go ? `<button class="botb ${bot ? "on" : ""}" data-bot="${c.name}">${bot ? "Bot ✓" : "+ Bot"}</button>` : ""}<img src="${pics.get(c.name)}" alt=""><b class="nom">${c.nick}</b>${who?.nom ? `<span class="alias">alias ${esc(who.nom)}</span>` : ""}<span class="esp">${c.name}</span><span class="arme">${c.weapon.split(" :")[0].replace(/ \(.*\)/, "")} · ${c.action.split(" :")[0]}</span><button class="voir-fiche" data-fiche="${c.name}">Fiche</button></div>`;
    };
    $("#persos").innerHTML = Object.entries(TEAM).map(([h, [of, hue]]) => `<section class="equipe" style="--team:${hue}"><h3>Équipe ${of}</h3><div class="duo">${SPECIES.filter((f) => f.card.home === h).map(card).join("")}</div></section>`).join("");
    for (const el of root.querySelectorAll(".p.choix")) el.onclick = (e) => { if (!e.target.closest("button")) act({ t: "pick", name: el.dataset.n }); };
    for (const el of root.querySelectorAll("[data-bot]")) el.onclick = () => act({ t: "bot", name: el.dataset.bot });
    for (const el of root.querySelectorAll("[data-fiche]")) el.onclick = () => openSheet(el.dataset.fiche);
    const bas = $(".bas");
    bas.innerHTML = hosting ? `<button class="leger" id="tous">Bots partout</button><button class="leger" id="aucun">Aucun bot</button><button id="go" ${now || waiting || state.go || teams() < 2 ? "disabled" : ""}>Jouer</button>` : `<span class="note">L'hôte choisit les bots et lance la partie · bots ${NIVEAUX[state.niveau ?? "normal"].nom} · ${finTexte(state.fin)}${state.diag ? " · diagnostic auto : ta machine envoie ses mesures à l'hôte" : ""}</span>`;
    if (hosting) { bas.prepend(niveauBoutons(state.niveau, (k) => act({ t: "niveau", k })), finChoix(state.fin, (fin) => act({ t: "fin", ...fin }))); $("#tous").onclick = () => act({ t: "tous" }); $("#aucun").onclick = () => act({ t: "aucun" }); $("#go").onclick = () => act({ t: "go" });
      const d = Object.assign(document.createElement("label"), { className: "diag", title: "Toutes les 10 s, chaque machine envoie à l'hôte son ping, ses images par seconde et ses erreurs (≈ 400 octets). Gardé sur ta machine pour l'analyse après la partie : mode debug, « Parties »", innerHTML: `<input type="checkbox" ${state.diag ? "checked" : ""}>Diagnostic auto` });
      d.querySelector("input").onchange = (e) => act({ t: "diagnostic", on: e.target.checked }); $("#go").before(d); }
    const picks = [...state.players.filter((p) => p.pick).map((p) => ({ card: cardOf(p.pick), mine: p.id === me })), ...state.bots.map((n) => ({ card: cardOf(n), bot: true }))];
    const key = JSON.stringify(picks.map((p) => [p.card.name, !!p.mine])); // drawn again only when the roster changes; the big one too, so it opens at once
    if (key !== drawn) { drawn = key; drawWorld($(".plan canvas"), { picks, pics }); drawWorld(carte.querySelector("canvas"), { picks, pics, big: true }); }
  };
  show();
};

const CSS = `
@font-face { font-family: "Lilita One"; src: url(${new URL("fonts/lilita-one.woff2", import.meta.url)}) format("woff2"); }
@font-face { font-family: "Fredoka"; src: url(${new URL("fonts/fredoka.woff2", import.meta.url)}) format("woff2"); font-weight: 300 700; }
@font-face { font-family: "Shantell Sans"; src: url(${new URL("fonts/shantell-sans.woff2", import.meta.url)}) format("woff2"); font-weight: 300 800; }
body.accueil > :not(canvas, #accueil, #carte-vue, #stats, #regles, #fiche, #recap, #compte, #raccourcis, #coin, #volumes, #perf, #recette, .toast-rapport, .defile-ui) { display: none !important; }
#accueil, #carte-vue, #stats, #recap { --ink: #f6f2ff; --dim: #d6cde6; --gold: #ffd84a; --night: #140f22; color: var(--ink); font: 600 16px/1.4 Fredoka, system-ui, sans-serif; -webkit-font-smoothing: antialiased; box-sizing: border-box; }
#accueil *, #carte-vue *, #stats *, #recap * { box-sizing: border-box; }
#accueil > *, #carte-vue > *, #stats > *, #recap > *, #abandon > * { zoom: var(--t, 1); } /* the player's text size (volumes.js) */
#accueil button, #carte-vue button, #stats button { font: 600 14px Fredoka, sans-serif; color: #fff; cursor: pointer; }

#accueil { position: fixed; inset: 0; z-index: 40; overflow: hidden auto; display: grid; grid-template-rows: auto 1fr auto auto; gap: 14px; padding: 24px 32px 26px;
  background: linear-gradient(180deg, #140f2299 0%, #140f2200 26%, #140f2200 42%, #140f22b0 78%, #140f22e0 100%); }
body:not(.accueil) #accueil { display: none; }
#accueil .haut { display: flex; justify-content: space-between; align-items: start; gap: 16px 24px; flex-wrap: wrap; }
#accueil h1 { margin: 0; font: 500 96px/0.85 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; letter-spacing: -1px; color: #fff1cc; text-shadow: 0 2px 18px #0009, 0 0 2px #0006; } /* user 02/12: Lilita trop grasse, « épuré et artistique » puis « plus joueuse » : lettres qui rebondissent */
#accueil h1 small { display: block; margin-top: 22px; font: 600 16px Fredoka, sans-serif; letter-spacing: 0.3px; color: #fff; -webkit-text-stroke: 0; text-shadow: 0 1px 8px #000c; }
#accueil .salle { display: flex; flex-wrap: wrap; justify-content: end; align-items: center; gap: 8px; max-width: 760px; }
#accueil .code { display: flex; align-items: center; gap: 10px; padding: 5px 5px 5px 16px; border-radius: 999px; background: #140f22a8; backdrop-filter: blur(10px); border: 1px solid #ffffff24; }
#accueil .code span { font-size: 12px; letter-spacing: 1.6px; text-transform: uppercase; color: var(--dim); }
#accueil .code b { font: 24px/1 "Lilita One", sans-serif; letter-spacing: 3px; }
#accueil .copie, #accueil .leger, #accueil .voir, #accueil .voir-fiche { border: 1px solid #ffffff2a; border-radius: 999px; background: #ffffff18; padding: 6px 14px; transition: background 0.15s; }
#accueil .copie:hover, #accueil .leger:hover, #accueil .voir:hover, #accueil .voir-fiche:hover { background: #ffffff33; }
#accueil .joueurs { display: flex; flex-wrap: wrap; justify-content: end; gap: 6px; width: 100%; }
#accueil .j { display: inline-flex; align-items: center; gap: 7px; padding: 3px 12px 3px 3px; border-radius: 999px; background: #140f22a0; backdrop-filter: blur(10px); border: 1px solid color-mix(in srgb, var(--hue, #fff) 40%, transparent); font-size: 14px; }
#accueil .j img, #accueil .j i { width: 26px; height: 26px; border-radius: 50%; background: var(--hue, #ffffff30); display: grid; place-items: center; font-style: normal; font-size: 13px; color: #140f22; }
#accueil .j .exclure { margin: 0 -4px 0 2px; padding: 0 3px; border: 0; background: none; color: #ffffff80; font: inherit; font-size: 12px; cursor: pointer; }
#accueil .j .exclure:hover { color: #fff; }
#accueil .j.tour { border-color: var(--gold); box-shadow: 0 0 0 2px #ffd84a55; }
#accueil #etat { align-self: end; justify-self: center; text-align: center; font: 600 38px/1.1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; color: #fff; text-shadow: 0 2px 10px #000c, 0 0 26px #000a; min-height: 38px; }
#accueil #etat.toi { color: var(--gold); animation: accueil-pulse 1.2s ease-in-out infinite; }
@keyframes accueil-pulse { 50% { transform: scale(1.04); } }
#accueil .milieu { display: flex; flex-wrap: wrap; gap: 14px; justify-content: center; align-items: end; }
#accueil #persos { display: flex; flex-wrap: wrap; gap: 14px; justify-content: center; }
#accueil .equipe { display: grid; gap: 6px; }
#accueil .equipe h3 { margin: 0 0 0 4px; display: flex; align-items: center; gap: 8px; font: 600 13px Fredoka, sans-serif; letter-spacing: 1.6px; text-transform: uppercase; color: var(--team); text-shadow: 0 1px 2px #000, 0 0 10px #000c; }
#accueil .equipe h3::before { content: ""; width: 18px; height: 4px; border-radius: 2px; background: var(--team); }
#accueil .duo { display: flex; gap: 8px; }
#accueil .p { position: relative; width: 142px; padding: 8px 8px 10px; display: grid; justify-items: center; gap: 1px; border-radius: 22px; border: 1px solid #ffffff1c; backdrop-filter: blur(10px);
  background: linear-gradient(180deg, color-mix(in srgb, var(--hue) 38%, #140f2290) 0%, #140f22c0 72%); transition: transform 0.15s, box-shadow 0.15s, opacity 0.2s; }
#accueil .p img { width: 108px; height: 136px; object-fit: contain; filter: drop-shadow(0 8px 8px #0008); }
#accueil .p .nom { font: 600 23px/1.05 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; text-shadow: 0 2px 6px #0009; }
#accueil .p .esp { font-size: 11px; letter-spacing: 1.2px; text-transform: uppercase; color: var(--dim); }
#accueil .p .arme { min-height: 31px; font-size: 12px; font-weight: 500; line-height: 1.3; text-align: center; color: var(--dim); }
#accueil .p .voir-fiche { margin-top: 5px; padding: 3px 14px; font-size: 13px; }
#accueil .p.choix { cursor: pointer; }
#accueil .p.choix:hover { transform: translateY(-5px); box-shadow: 0 0 0 2px var(--hue), 0 16px 30px #0008; }
#accueil .p.pris { opacity: 0.5; }
#accueil .p.mien { box-shadow: 0 0 0 3px var(--gold), 0 16px 30px #0008; }
#accueil .p .tag, #accueil .p .botb { position: absolute; top: 8px; z-index: 1; padding: 2px 9px; border-radius: 999px; font-size: 12px; }
#accueil .p .tag { left: 8px; background: #000a; }
#accueil .p .tag.bot { background: #f6f2ffe0; color: #1c1626; }
#accueil .p .tag.mien { background: var(--gold); color: #3a2410; }
#accueil .p .botb { right: 8px; border: 1px solid #ffffff2a; background: #140f22a0; transition: background 0.15s; }
#accueil .p .botb:hover { background: #140f22d8; border-color: #ffffff55; }
#accueil .p .botb.on { background: #f6f2ffe0; border-color: #fff; color: #1c1626; } /* a soft white chip, no loud blue */
#accueil .plan { width: 190px; padding: 8px 8px 10px; display: grid; justify-items: center; gap: 8px; border-radius: 22px; border: 1px solid #ffffff1c; background: #140f22c0; backdrop-filter: blur(10px); }
#accueil .plan .rogne { width: 100%; }
#accueil .bas { display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 10px; }
#accueil .bas .niveaux { margin: 0 8px 0 0; }
#accueil .diag { display: flex; align-items: center; gap: 6px; font: 600 14px Fredoka, system-ui, sans-serif; color: #fff; opacity: 0.85; cursor: pointer; margin-right: 6px; }
#accueil .diag input { accent-color: #ffd84a; width: 16px; height: 16px; margin: 0; }
#accueil .fin input { width: 120px; accent-color: #ffd84a; cursor: pointer; }
#accueil .fin b { min-width: 78px; font-weight: 600; }
#accueil #go { margin-left: 8px; display: inline-flex; align-items: center; gap: 14px; font: 600 19px/1 Fredoka, sans-serif; letter-spacing: 3px; text-transform: uppercase; padding: 15px 30px 15px 40px; border: 1px solid #ffe7a0; border-radius: 999px; color: #2a1e0c; background: #ffd84a; box-shadow: 0 0 0 5px #ffd84a24, 0 12px 30px #0007; transition: box-shadow 0.2s, transform 0.2s, background 0.2s; }
#accueil #go::after { content: "→"; font-size: 20px; letter-spacing: 0; transition: transform 0.2s; } /* the one bright thing in the room: a plain gold pill, a soft halo, an arrow that leans forward */
#accueil #go:hover:not(:disabled) { background: #ffe066; box-shadow: 0 0 0 8px #ffd84a30, 0 14px 34px #0008; transform: translateY(-1px); }
#accueil #go:hover:not(:disabled)::after { transform: translateX(4px); }
#accueil #go:disabled { background: #ffffff12; border-color: #ffffff2a; color: #ffffff70; box-shadow: none; cursor: default; }
#accueil .note { font-size: 14px; color: var(--dim); text-shadow: 0 1px 6px #000c; }

#carte-vue, #fiche, #stats { display: none; }
#carte-vue.on, #fiche.on, #stats.on { display: block; }
#stats { position: fixed; inset: 0; z-index: 60; overflow: auto; padding: 22px 16px 40px; --glass: #1c1626a8; --edge: #ffffff2e; background: radial-gradient(ellipse at 70% 8%, #5a4a88 0%, #3a2f58 50%, #1d1730 100%); }
#stats main { max-width: 1060px; margin: 0 auto; display: grid; gap: 16px; }
#stats h1 { margin: 0; font: 600 62px/0.95 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; color: #fff; text-shadow: 0 2px 14px #0008, 0 0 30px #8a70d080; }
#stats h1 small { display: block; margin-top: 16px; font: 600 16px Fredoka, sans-serif; color: var(--dim); -webkit-text-stroke: 0; text-shadow: none; }
#stats .box { padding: 14px 16px 16px; background: var(--glass); backdrop-filter: blur(6px); border: 1px solid var(--edge); border-radius: 18px; box-shadow: 0 8px 28px #0004; overflow-x: auto; }
#stats h2 { margin: 0 0 8px; font: 700 26px/1.1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 50, "INFM" 100; color: #fff; }
#stats p { margin: 0; color: var(--dim); font-weight: 500; }
#stats .onglets { display: flex; gap: 8px; }
#stats .onglets button { padding: 7px 16px; border: 1px solid #ffffff2e; border-radius: 999px; background: #ffffff14; }
#stats .onglets button.on { background: var(--gold); border-color: var(--gold); color: #2a1e3a; }
#stats .onglets b { margin-left: 4px; opacity: 0.7; }
#stats .chiffres { display: flex; flex-wrap: wrap; gap: 10px 26px; }
#stats .chiffres span { display: block; font-size: 12px; letter-spacing: 1px; text-transform: uppercase; color: var(--dim); }
#stats .chiffres b { font: 26px/1.1 "Lilita One", sans-serif; }
#stats table { width: 100%; border-collapse: collapse; white-space: nowrap; }
#stats th, #stats td { padding: 7px 10px; text-align: right; }
#stats th { font-size: 12px; text-transform: uppercase; letter-spacing: 1px; color: var(--dim); font-weight: 600; }
#stats th:nth-child(-n+2), #stats td:nth-child(-n+2) { text-align: left; }
#stats tr + tr td { border-top: 1px solid #ffffff14; }
#stats td .qui { display: inline-flex; align-items: center; gap: 8px; }
#stats td .qui img { width: 30px; height: 30px; border-radius: 50%; background: color-mix(in srgb, var(--hue) 60%, #1c1626); }
#stats td em { font-style: normal; font-size: 12px; color: var(--dim); }
#stats td.gagne { color: var(--gold); }
#stats .leger { padding: 3px 10px; border: 1px solid #ffffff2a; border-radius: 999px; background: #ffffff18; font-size: 13px; }
#accueil .prenom { display: flex; align-items: center; gap: 8px; padding: 4px 4px 4px 14px; border-radius: 999px; background: #140f22a8; backdrop-filter: blur(10px); border: 1px solid #ffffff24; }
#accueil .prenom span { font-size: 12px; letter-spacing: 1.6px; text-transform: uppercase; color: var(--dim); }
#accueil .prenom input { width: 130px; padding: 5px 12px; border: 1px solid #ffffff2a; border-radius: 999px; background: #ffffff14; color: #fff; font: 600 15px Fredoka, sans-serif; outline: none; }
#accueil .prenom input:focus { border-color: var(--gold); }
#accueil .prenom.vide { border-color: var(--gold); box-shadow: 0 0 0 3px #ffd84a40; animation: prenom-appel 1.2s ease-in-out infinite; } /* a glow, not a scale: the field stays still under the cursor */
@keyframes prenom-appel { 50% { box-shadow: 0 0 0 7px #ffd84a26; } }
#accueil .mes-stats { padding: 8px 16px; }
#accueil .p .alias { margin-top: -1px; font-size: 12px; font-weight: 500; color: #fff; opacity: 0.85; }
#recap .socle small { font-size: 13px; color: var(--dim); }
#carte-vue { position: fixed; inset: 0; z-index: 60; overflow: auto; padding: 22px 16px 40px; --glass: #1c1626a8; --edge: #ffffff2e; background: radial-gradient(ellipse at 25% 10%, #5a4a88 0%, #3a2f58 50%, #1d1730 100%); } /* as the sheet (fiche.js) */
#carte-vue main { max-width: 1240px; margin: 0 auto; display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 18px; align-items: start; }
@media (max-width: 920px) { #carte-vue main { grid-template-columns: 1fr; } }
#carte-vue header { grid-column: 1 / -1; }
#carte-vue h1 { margin: 0; font: 600 66px/0.95 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; color: #fff; text-shadow: 0 2px 14px #0008, 0 0 30px #8a70d080; }
#carte-vue h1 small { display: block; margin-top: 16px; font: 600 17px Fredoka, sans-serif; color: var(--dim); -webkit-text-stroke: 0; text-shadow: none; letter-spacing: 0.5px; }
#carte-vue .box { background: var(--glass); backdrop-filter: blur(6px); border: 1px solid var(--edge); border-radius: 18px; box-shadow: 0 8px 28px #0004; }
#carte-vue .plan-grand { padding: 12px; justify-self: end; width: min(100%, calc(100vh - 146px)); }
#carte-vue .plan-grand .rogne { width: 100%; }
.rogne { overflow: hidden; border-radius: 12px; aspect-ratio: 1; } /* the world's purple rim cut off: thick once the map is big */
.rogne canvas { display: block; width: 104.4% !important; margin: -2.2%; aspect-ratio: 1; border: 0 !important; border-radius: 0 !important; }
#carte-vue .retour, #fiche .retour, #stats .retour { position: fixed; top: 18px; right: 24px; z-index: 2; font: 600 15px/1 Fredoka, sans-serif; letter-spacing: 0.4px; padding: 11px 20px 11px 16px; border: 1px solid #ffffff3a; border-radius: 999px; background: #140f22c0; backdrop-filter: blur(10px); color: #fff; box-shadow: 0 8px 24px #0005; transition: background 0.2s, border-color 0.2s; } /* quiet glass: the gold is kept for « Jouer » (user 02/12: « plus classe / plus épuré ») */
#carte-vue .retour:hover, #fiche .retour:hover, #stats .retour:hover { background: #2a2042e0; border-color: #ffd84a99; }

#jeu-btns { display: flex; gap: 6px; }
#jeu-btns .abandon:hover { background: #a0303080; }
#abandon { position: fixed; inset: 0; z-index: 80; display: none; place-items: center; padding: 16px; background: #0008; }
#abandon.on { display: grid; }
#abandon .boite { display: grid; gap: 10px; justify-items: center; padding: 22px 28px 24px; border: 1px solid #ffffff2e; border-radius: 20px; background: #1c1626ee; color: #f6f2ff; font: 600 15px Fredoka, system-ui, sans-serif; text-align: center; box-shadow: 0 12px 34px #0007; }
#abandon b { font: 36px/1 "Lilita One", sans-serif; color: #ffd84a; }
#abandon span { color: #d6cde6; font-weight: 500; }
#abandon .boite > div { display: flex; gap: 10px; margin-top: 6px; }
#abandon button { padding: 9px 20px; border: 1px solid #ffffff2e; border-radius: 999px; background: #ffffff1c; color: #fff; font: 600 15px Fredoka, sans-serif; cursor: pointer; }
#abandon button:hover { background: #ffffff33; }
#abandon .oui { background: #b8463e; border-color: #e0807866; }
#abandon .oui:hover { background: #c9524a; }
#compte { position: fixed; inset: 0; z-index: 55; display: none; place-items: center; pointer-events: none; }
#compte.on { display: grid; }
#compte b { font: 220px/1 "Lilita One", sans-serif; color: #fff; -webkit-text-stroke: 4px #2a1a30; text-shadow: 0 10px 0 #0006, 0 0 60px #0008; animation: compte-pop 1s ease-out both; }
#compte b.go { color: var(--gold, #ffd84a); font-size: 170px; animation: compte-go 0.7s ease-out both; }
@keyframes compte-pop { 0% { transform: scale(1.8); opacity: 0; } 18% { transform: scale(1); opacity: 1; } 80% { opacity: 1; } 100% { transform: scale(0.85); opacity: 0; } }
@keyframes compte-go { 0% { transform: scale(0.6); opacity: 0; } 30% { transform: scale(1.1); opacity: 1; } 100% { transform: scale(1.4); opacity: 0; } }

#recap { position: fixed; inset: 0; z-index: 70; display: none; overflow: auto; padding: 28px 16px 40px; background: radial-gradient(ellipse at 50% 0%, #7a5aa0e8 0%, #3a2f58ee 45%, #1d1730f6 100%); }
#recap.on { display: block; }
.toast-rapport { position: fixed; right: 14px; bottom: 54px; z-index: 60; max-width: 360px; padding: 8px 14px; border: 1px solid #ffffff2e; border-radius: 12px; background: #1c1626e6; color: #fff; font: 600 14px Fredoka, system-ui, sans-serif; pointer-events: none; }
#recap main { max-width: 980px; margin: 0 auto; display: grid; gap: 22px; justify-items: center; }
#recap h1 { margin: 0; text-align: center; font: 600 60px/1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; color: var(--gold); text-shadow: 0 2px 14px #0009; }
#recap h1 small { display: block; margin-top: 16px; font: 600 18px Fredoka, sans-serif; color: var(--dim); -webkit-text-stroke: 0; text-shadow: none; }
#recap .podium { display: flex; align-items: end; justify-content: center; gap: 14px; width: 100%; }
#recap .marche { flex: 0 1 230px; display: grid; justify-items: center; }
#recap .marche img { width: 100%; max-width: 190px; filter: drop-shadow(0 10px 10px #0007); }
#recap .marche.r1 img { max-width: 230px; }
#recap .socle { width: 100%; display: grid; justify-items: center; gap: 2px; padding: 12px 8px 14px; border-radius: 16px 16px 6px 6px; background: linear-gradient(180deg, color-mix(in srgb, var(--hue) 55%, #1c1626), #1c1626d0); border: 1px solid color-mix(in srgb, var(--hue) 60%, transparent); }
#recap .r1 .socle { min-height: 150px; } #recap .r2 .socle { min-height: 110px; } #recap .r3 .socle { min-height: 80px; }
#recap .socle b { font: 44px/1 "Lilita One", sans-serif; color: #fff; text-shadow: 0 3px 0 #0007; }
#recap .r1 .socle b { color: var(--gold); }
#recap .socle strong { font: 600 26px/1 "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 100, "INFM" 100; }
#recap .socle span { color: var(--dim); font-size: 14px; }
#recap table { width: 100%; border-collapse: collapse; overflow: hidden; background: #1c1626a8; border: 1px solid #ffffff2e; border-radius: 18px; }
#recap th, #recap td { padding: 9px 12px; text-align: right; }
#recap th { font-size: 12px; text-transform: uppercase; letter-spacing: 1px; color: var(--dim); font-weight: 600; }
#recap th:nth-child(-n+2), #recap td:nth-child(-n+2) { text-align: left; }
#recap tr + tr td { border-top: 1px solid #ffffff14; }
#recap tr.moi td { background: #ffd84a1f; }
#recap tr.eq td { padding-top: 16px; font: 600 13px Fredoka, sans-serif; letter-spacing: 1px; text-transform: uppercase; color: color-mix(in srgb, var(--hue) 60%, #fff); border-top: 1px solid color-mix(in srgb, var(--hue) 60%, transparent); }
#recap tr.eq td.pts { font: 24px "Lilita One", sans-serif; color: var(--hue); }
#recap td .qui { display: inline-flex; align-items: center; gap: 10px; }
#recap td .qui i { width: 14px; height: 14px; border-radius: 50%; background: var(--hue); box-shadow: 0 0 0 2px #0005; }
#recap td em { font-style: normal; font-size: 12px; color: var(--dim); margin-left: 6px; }
#recap td .titre-vif { margin-left: 8px; font: 600 13px Fredoka, sans-serif; color: color-mix(in srgb, var(--hue) 45%, #fff); }
#recap td.pts { font: 22px "Lilita One", sans-serif; }
#recap tr.eq td.origs { text-align: left; text-transform: none; letter-spacing: 0; }
#recap .orig { display: inline-block; margin: 2px 6px 2px 0; padding: 1px 9px; border-radius: 999px; background: #ffffff14; border: 1px solid color-mix(in srgb, var(--hue) 45%, transparent); color: var(--dim); font: 500 13px Fredoka, sans-serif; }
#recap .orig b { color: #fff; font-weight: 600; }
#recap .note { font-size: 14px; color: var(--dim); }
#recap h2 { margin: 0 0 10px; font: 600 22px "Shantell Sans", sans-serif; font-variation-settings: "BNCE" 50; text-align: center; }
#recap .trophees, #recap .courbe { width: 100%; }
#recap .trophees > div { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; }
#recap .trophee { display: flex; align-items: center; gap: 10px; padding: 8px 14px 8px 8px; border-radius: 16px; background: #1c1626a8; border: 1px solid #ffffff2e; border-left: 3px solid var(--hue); }
#recap .trophee img { width: 46px; height: 46px; object-fit: contain; }
#recap .trophee span { display: grid; font-size: 15px; line-height: 1.25; }
#recap .trophee b { font: 600 15px "Shantell Sans", sans-serif; color: var(--gold); }
#recap .trophee em { font-style: normal; font-size: 13px; color: var(--dim); }
#recap .courbe { position: relative; padding: 14px 16px 8px; border-radius: 18px; background: #1c1626a8; border: 1px solid #ffffff2e; }
#recap .courbe svg { width: 100%; height: auto; display: block; overflow: visible; }
#recap .courbe line { stroke: #ffffff1c; stroke-width: 1; }
#recap .courbe text { fill: var(--dim); font: 500 12px Fredoka, sans-serif; }
#recap .courbe text.fin { fill: var(--ink); font-size: 13px; font-weight: 600; }
#recap .courbe polyline { fill: none; stroke: var(--hue); stroke-width: 2.5; stroke-linejoin: round; stroke-linecap: round; }
#recap .courbe .curseur { stroke: #ffffff70; opacity: 0; }
#recap .courbe .zone { fill: transparent; cursor: crosshair; }
#recap .bulle-courbe { position: absolute; top: 44px; transform: translateX(-50%); margin-left: 16px; display: grid; gap: 2px; padding: 8px 12px; border-radius: 12px; background: #140f22f0; border: 1px solid #ffffff2e; font-size: 13px; pointer-events: none; opacity: 0; transition: opacity 0.15s; white-space: nowrap; }
#recap .bulle-courbe span { display: flex; align-items: center; gap: 6px; } #recap .bulle-courbe i { width: 10px; height: 3px; border-radius: 2px; background: var(--hue); } #recap .bulle-courbe em { margin-left: auto; padding-left: 12px; font-style: normal; font-weight: 600; }
#recap .boutons { display: flex; flex-wrap: wrap; gap: 12px; align-items: center; justify-content: center; }
#recap .boutons button { font: 600 17px/1 Fredoka, sans-serif; padding: 14px 26px; border-radius: 999px; border: 1px solid #ffffff3a; background: #ffffff14; color: var(--ink); cursor: pointer; }
#recap .boutons button:hover { background: #ffffff24; }
#recap .boutons .revanche { letter-spacing: 3px; text-transform: uppercase; background: var(--gold); border-color: #ffe7a0; color: #2a1a30; box-shadow: 0 0 0 6px #ffd84a24; }
#recap .boutons .revanche:hover { background: #ffe066; }
`;
