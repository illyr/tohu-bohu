// A game's positions in binary (user 02/12: « transmettre le moins de data possible, le strict minimum »): one packet a tick, sent on the
// unreliable channel, each replacing the last. 5 bytes of header (kind, the sender's clock in ms), then 10 bytes a body:
// species index, x y z in cm on 16 bits (±327 m: the world is ±165), the heading on 16 bits, a byte of flags. 8 bodies: 85 bytes.
export const ETAT = 1, TAILLE = 10;
export const CACHE = 1, BOUCLIER = 2, ETOURDI = 4; // the flags: hidden (underground, flying the map), the M shield up, stunned (the stars)
const cm = (v) => Math.max(-32768, Math.min(32767, Math.round(v * 100)));
const TOUR = Math.PI * 2;

export const coder = (t, corps) => {
  const v = new DataView(new ArrayBuffer(5 + corps.length * TAILLE));
  v.setUint8(0, ETAT); v.setUint32(1, Math.round(t) >>> 0);
  corps.forEach((c, j) => {
    const o = 5 + j * TAILLE;
    v.setUint8(o, c.k); v.setInt16(o + 1, cm(c.x)); v.setInt16(o + 3, cm(c.y)); v.setInt16(o + 5, cm(c.z));
    v.setUint16(o + 7, Math.round((((c.yaw % TOUR) + TOUR) % TOUR) / TOUR * 65535)); v.setUint8(o + 9, c.f ?? 0);
  });
  return v.buffer;
};

// null when it is not a positions packet, or a broken one (it comes from another machine)
export const decoder = (buf) => {
  if (!(buf instanceof ArrayBuffer) || buf.byteLength < 5 || (buf.byteLength - 5) % TAILLE) return null;
  const v = new DataView(buf);
  if (v.getUint8(0) !== ETAT) return null;
  const corps = [];
  for (let o = 5; o < buf.byteLength; o += TAILLE) corps.push({ k: v.getUint8(o), x: v.getInt16(o + 1) / 100, y: v.getInt16(o + 3) / 100, z: v.getInt16(o + 5) / 100, yaw: (v.getUint16(o + 7) / 65535) * TOUR, f: v.getUint8(o + 9) });
  return { t: v.getUint32(1), corps };
};

// a heading halfway: the short way round
export const cap = (a, b, k) => { const d = ((((b - a) % TOUR) + TOUR * 1.5) % TOUR) - Math.PI; return a + d * k; };
