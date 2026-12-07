// Rooms over WebRTC between the players' browsers. The PeerJS public broker (0.peerjs.com) only
// introduces them to each other; the game itself goes peer to peer. Peer comes from index.html.
import { JEU } from "./version.js";
const PREFIX = "disc-arena-";
// Whole states go over it, each replacing the last: a lost one need not be sent again.
const OPTIONS = { serialization: "json", reliable: false };
const CODE_LETTERS = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

// A bad network on one machine (user 02/12: test the lag without two places): ?lag=100 adds 100 ms to the ping (half each way), ?gigue=20 up to
// 20 ms more each way at random, ?perte=2 drops 2 % of the packets: lost on the positions' channel, sent again a lag later on the reliable one
const q = new URLSearchParams(globalThis.location?.search ?? ""), SIM = { lag: +q.get("lag") || 0, gigue: +q.get("gigue") || 0, perte: (+q.get("perte") || 0) / 100 };
export const simule = SIM.lag || SIM.gigue || SIM.perte ? SIM : null;
const passe = (fiable) => { // one way through the bad network: in order when reliable
  let last = 0;
  return (fn) => {
    if (!simule) return fn();
    let d = SIM.lag / 2 + Math.random() * SIM.gigue;
    if (Math.random() < SIM.perte) { if (!fiable) return; d += SIM.lag + 30; }
    const at = performance.now() + d;
    setTimeout(fn, (fiable ? (last = Math.max(last, at)) : at) - performance.now());
  };
};
const lent = (conn, onData) => { // the reliable link's both ways through it
  if (!simule) return onData;
  const send = conn.send.bind(conn), out = passe(true), inn = passe(true);
  conn.send = (d) => out(() => conn.open && send(d));
  return (d) => inn(() => onData(d));
};

// The positions' channel, beside PeerJS' own on the same connection: no order, never sent again (a lost packet is replaced by the next one).
// negotiated: both ends open it with the same id, no message needed
export const canalEtat = (conn, recu) => {
  const ch = conn.peerConnection.createDataChannel("etat", { negotiated: true, id: 100, ordered: false, maxRetransmits: 0 }), out = passe(false), inn = passe(false);
  ch.binaryType = "arraybuffer";
  ch.onmessage = (e) => inn(() => recu(e.data));
  return { ch, send: (b) => out(() => ch.readyState === "open" && ch.send(b)) };
};

export const newRoomCode = () =>
  Array.from({ length: 5 }, () => CODE_LETTERS[Math.floor(Math.random() * CODE_LETTERS.length)]).join("");

export function hostRoom(code, { onOpen, onJoin, onData, onLeave, onError }) {
  const peer = new Peer(PREFIX + code);
  addEventListener("pagehide", () => peer.destroy(), { once: true }); // a closed tab says goodbye: WebRTC alone takes ages to notice
  peer.on("open", onOpen);
  peer.on("error", onError);
  peer.on("connection", (conn) => {
    if (conn.metadata?.v !== JEU) return void conn.on("open", () => { conn.send({ t: "version", v: JEU }); setTimeout(() => conn.close(), 1000); }); // another deploy of the game: told, never let in
    const got = lent(conn, (data) => onData(conn, data));
    conn.on("open", () => onJoin(conn));
    conn.on("data", got);
    conn.on("close", () => onLeave(conn));
  });
  return peer;
}

export function joinRoom(code, { onOpen, onData, onClose, onError }, options = OPTIONS) {
  const peer = new Peer();
  addEventListener("pagehide", () => peer.destroy(), { once: true });
  peer.on("error", onError);
  peer.on("open", () => {
    const conn = peer.connect(PREFIX + code, { ...options, metadata: { v: JEU } });
    conn.on("open", () => onOpen(conn));
    conn.on("data", lent(conn, onData));
    conn.on("close", onClose);
  });
  return peer;
}
