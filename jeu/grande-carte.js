// The full world map, opened from the room: who starts where (?persos=Morse:moi,Fennec:bot,…), the monuments, passages, jump pads and events.
import { portraits } from "./portraits.js";
import { CARDS, LEGENDE, LEGENDE_CSS, drawWorld } from "./plan-monde.js";

const picks = (new URLSearchParams(location.search).get("persos") ?? "").split(",").filter(Boolean).map((s) => { const [name, tag] = s.split(":"); return { card: CARDS.find((c) => c.name === name), mine: tag === "moi", bot: tag === "bot" }; }).filter((p) => p.card);
drawWorld(document.querySelector("canvas"), { picks, pics: portraits(), big: true });
document.head.append(Object.assign(document.createElement("style"), { textContent: LEGENDE_CSS }));
document.querySelector(".legende").innerHTML = LEGENDE;
