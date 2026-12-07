// Moving over the land in both POCs: drag to look round; the keys where they sit (ZQSD on a French keyboard, WASD elsewhere) to move; Space and C up and down; F to walk or fly; Shift to go faster.
// forward is (-sin yaw, -cos yaw) on (x, z), right is (cos yaw, -sin yaw): the same as a three.js camera turned by yaw.
import { N, WATER } from "./terrain.js";

export const fly = (el, s, groundAt, heightAt) => {
  const keys = new Set();
  let drag = null;
  el.addEventListener("pointerdown", (e) => { drag = [e.clientX, e.clientY]; el.setPointerCapture(e.pointerId); el.style.cursor = "grabbing"; });
  el.addEventListener("pointermove", (e) => { if (!drag) return; s.yaw += (e.clientX - drag[0]) * 0.004; s.pitch = Math.max(-0.8, Math.min(0.8, s.pitch + (e.clientY - drag[1]) * 0.004)); drag = [e.clientX, e.clientY]; });
  el.addEventListener("pointerup", () => { drag = null; el.style.cursor = ""; });
  addEventListener("keydown", (e) => { if (e.target.closest?.("input, select")) return; keys.add(e.code); if (e.code === "KeyF") s.walk = !s.walk; if (e.code === "Space") e.preventDefault(); });
  addEventListener("keyup", (e) => keys.delete(e.code));
  addEventListener("blur", () => keys.clear());
  const on = (...codes) => (codes.some((c) => keys.has(c)) ? 1 : 0);
  return (dt) => {
    const sp = (on("ShiftLeft", "ShiftRight") ? 3 : 1) * (s.walk ? 6 : 18) * dt, ahead = on("KeyW", "ArrowUp") - on("KeyS", "ArrowDown"), side = on("KeyD", "ArrowRight") - on("KeyA", "ArrowLeft");
    s.x += (-Math.sin(s.yaw) * ahead + Math.cos(s.yaw) * side) * sp;
    s.z += (-Math.cos(s.yaw) * ahead - Math.sin(s.yaw) * side) * sp;
    s.x = ((s.x % N) + N) % N; s.z = ((s.z % N) + N) % N; // the land wraps round
    if (s.walk) s.y = Math.max(groundAt(s.x, s.z), WATER) + 1.8;
    else s.y = Math.max(s.y + (on("Space") - on("KeyC")) * sp, Math.max(heightAt(s.x, s.z), WATER) + 1.2);
  };
};
