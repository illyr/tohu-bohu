// Our own scrollbar (user 02/12: « de jolis scrollbars à nous … éviter celles du browser dont on n'a pas le contrôle … ex : fiche perso → ça scroll en mode browser natif et c'est
// moche et c'est pas clair qu'on peut scroller vers le bas »). The native bar hidden; a thin pill drawn over the right edge (drag it, click the track; the wheel and the keys as
// before), and while there is more below: a fade at the bottom and a round « ⌄ » that goes down one screen. Drawn in a layer on <body>, fitted to the box it scrolls.
const CSS = `
.defile { scrollbar-width: none; }
.defile::-webkit-scrollbar { display: none; }
.defile-ui { position: fixed; pointer-events: none; }
.defile-ui[hidden] { display: none; }
.defile-ui::after { content: ""; position: absolute; left: 0; right: 0; bottom: 0; height: 80px; background: linear-gradient(#100c1c00, #100c1cb0); opacity: 0; transition: opacity 0.3s; }
.defile-ui.bas::after { opacity: 1; }
.defile-ui .piste { position: absolute; top: 10px; bottom: 10px; right: 4px; width: 14px; pointer-events: auto; cursor: pointer; z-index: 1; }
.defile-ui .piste i { position: absolute; top: 0; right: 3px; width: 6px; border-radius: 999px; background: #ffffff52; box-shadow: 0 0 0 1px #0000001f; cursor: grab; transition: width 0.15s, background 0.15s; }
.defile-ui .piste:hover i, .defile-ui.tire .piste i { width: 9px; background: #ffd84ad0; }
.defile-ui.tire .piste i { cursor: grabbing; }
.defile-ui .plus { position: absolute; left: 50%; bottom: 16px; z-index: 1; width: 44px; height: 44px; margin-left: -22px; padding: 0; display: grid; place-items: center; border: 1px solid #ffffff3a; border-radius: 50%; background: #140f22c8; backdrop-filter: blur(10px); color: #fff; box-shadow: 0 8px 24px #0005; cursor: pointer; opacity: 0; transition: opacity 0.3s, border-color 0.2s; }
.defile-ui .plus:hover { border-color: #ffd84a99; }
.defile-ui.bas .plus { opacity: 1; pointer-events: auto; animation: defile-hop 1.8s ease-in-out infinite; }
@keyframes defile-hop { 50% { transform: translateY(4px); } }
`;
const CHEVRON = `<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><path d="M6 9.5l6 6 6-6" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></svg>`;

export const defile = (el) => {
  if (!document.getElementById("defile-css")) document.head.append(Object.assign(document.createElement("style"), { id: "defile-css", textContent: CSS }));
  el.classList.add("defile");
  const ui = Object.assign(document.createElement("div"), { className: "defile-ui", hidden: true, innerHTML: `<div class="piste"><i></i></div><button class="plus" aria-label="Défiler vers le bas" title="Plus bas">${CHEVRON}</button>` });
  document.body.append(ui);
  const piste = ui.querySelector(".piste"), pouce = piste.firstChild;
  let attente = 0;
  const maj = () => {
    attente = 0;
    const r = el.getBoundingClientRect(), h = el.scrollHeight, v = el.clientHeight, on = r.height > 0 && h > v + 2;
    ui.hidden = !on;
    if (!on) return;
    Object.assign(ui.style, { left: `${r.left}px`, top: `${r.top}px`, width: `${r.width}px`, height: `${r.height}px`, zIndex: (parseInt(getComputedStyle(el).zIndex) || 0) + 1 });
    const T = piste.clientHeight, th = Math.max(40, (T * v) / h);
    pouce.style.height = `${th}px`;
    pouce.style.transform = `translateY(${((T - th) * el.scrollTop) / (h - v)}px)`;
    ui.classList.toggle("bas", el.scrollTop < h - v - 80); // a few px left (the room at 900 px high): the pill alone, no chevron over the bottom buttons
  };
  const plan = () => { attente ||= requestAnimationFrame(maj); };
  const ro = new ResizeObserver(plan); // shown, hidden (display none = size 0), resized; its content growing (pictures loading)
  const suivre = () => { ro.disconnect(); ro.observe(el); for (const c of el.children) ro.observe(c); plan(); };
  new MutationObserver(suivre).observe(el, { childList: true }); // the content drawn again (innerHTML)
  el.addEventListener("scroll", plan, { passive: true });
  addEventListener("resize", plan);
  suivre();
  pouce.onpointerdown = (e) => { // drag the pill
    e.preventDefault(); e.stopPropagation();
    pouce.setPointerCapture(e.pointerId); ui.classList.add("tire");
    const y0 = e.clientY, s0 = el.scrollTop, k = (el.scrollHeight - el.clientHeight) / Math.max(1, piste.clientHeight - pouce.offsetHeight);
    pouce.onpointermove = (m) => { el.scrollTop = s0 + (m.clientY - y0) * k; };
    pouce.onpointerup = pouce.onpointercancel = () => { pouce.onpointermove = null; ui.classList.remove("tire"); };
  };
  piste.onpointerdown = (e) => { // the track: one screen up or down, towards the click
    if (e.target !== piste) return;
    el.scrollBy({ top: (e.clientY < pouce.getBoundingClientRect().top ? -1 : 1) * el.clientHeight * 0.9, behavior: "smooth" });
  };
  ui.querySelector(".plus").onclick = () => el.scrollBy({ top: el.clientHeight * 0.8, behavior: "smooth" });
  return ui;
};
