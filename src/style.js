// The writing rules of charte.md (part 3) checked by machine: the debug bench 5 « Textes » and npm test run the same code (no import: node and the browser)

// every string literal of a JS source, with its line: comments skipped, ${…} left out of template literals, regex literals skipped
// shortcut: a hand tokenizer, a `/` after `)` is read as a division (a regex there is missed), enough for this code; a real parser if a phrase goes missing
export const litteraux = (src) => {
  const out = [], n = src.length;
  let i = 0, line = 1;
  const lit = (q) => { // i on the opening quote; leaves i past the closing one
    const at = line; let s = "";
    for (i++; i < n; i++) {
      const c = src[i];
      if (c === "\n") line++;
      if (c === "\\") { s += src[i + 1] === "n" ? " " : src[i + 1]; i++; continue; }
      if (q === "`" && c === "$" && src[i + 1] === "{") { i += 2; code(true); s += " "; continue; } // code() stops on the closing brace, the loop's i++ steps over it
      if (c === q) break;
      s += c;
    }
    out.push({ texte: s, ligne: at });
    i++;
  };
  const code = (inner) => { // until the end, or the brace closing a template's ${
    let depth = 0, prev = "";
    while (i < n) {
      const c = src[i], d = src[i + 1];
      if (c === "\n") { line++; i++; continue; }
      if (c === "/" && d === "/") { while (i < n && src[i] !== "\n") i++; continue; }
      if (c === "/" && d === "*") { const e = src.indexOf("*/", i + 2), end = e < 0 ? n : e + 2; line += src.slice(i, end).split("\n").length - 1; i = end; continue; }
      if (c === '"' || c === "'" || c === "`") { lit(c); prev = "x"; continue; }
      if (c === "/" && (!prev || "(,=:[!&|?{};+-*%<>~^".includes(prev) || /\b(return|typeof|case)$/.test(src.slice(Math.max(0, i - 8), i).trimEnd()))) { // a regex literal
        let cls = false;
        for (i++; i < n && src[i] !== "\n"; i++) { const e = src[i]; if (e === "\\") { i++; continue; } if (e === "[") cls = true; else if (e === "]") cls = false; else if (e === "/" && !cls) break; }
        i++; prev = "x"; continue;
      }
      if (c === "{") depth++;
      if (c === "}" && inner && depth-- === 0) return;
      if (!/\s/.test(c)) prev = c;
      i++;
    }
  };
  code(false);
  return out;
};

// a phrase a player reads: HTML tags and <style> taken out, then at least two French words; CSS, selectors, paths and code are not phrases
export const phrase = (s) => {
  const t = s.replace(/<style[\s\S]*?<\/style>/g, " ").replace(/<[^>]*>/g, " ").replace(/&[a-z]+;|&#\d+;/g, " ").replace(/\s+/g, " ").trim();
  if (!/[a-zà-ÿ]{2,}[ '’][a-zà-ÿ]{2,}/i.test(t)) return null;
  if (/[{}]|=>|\b(px|rem|rgba?|var|calc|const|let|function|return)\b|^[\w.#-]+( [\w.#>:-]+)*$/.test(t) && /[.#>:]/.test(t) && !/[àâçéèêëîïôûùüÿœ«»]/i.test(t)) return null;
  if (/^[a-z-]+: [^;]+;?$/i.test(t) || /([a-z-]+: ?[^;]+; ?){2}/i.test(t) || /(^|[\s;(])(varying|uniform|attribute|#ifdef|#ifndef|#endif|vec[234]|float|sampler2D)\b/.test(t) || /\b\w+ = [\w.()]+;/.test(t)) return null; // CSS (French puts a space before « : », CSS none), GLSL
  return t;
};

const REGLES = [
  ["tutoiement", /\b(vous|votre|vos)\b/i, "vouvoiement : on tutoie partout"],
  ["espace avant", /[a-zà-ÿ0-9»)][:;!?](?=\s|$|»)/i, "espace avant : ; ! ?"],
  ["guillemets", /«(?![\s  ])|(?<![\s  ])»/, "guillemets français espacés : « … »"],
  ["points de suspension", /\.\.\./, "points de suspension en un signe : …"],
  ["unités", /\b\d+(s|m|ms|min)\b(?![a-z])/i, "une espace entre le nombre et l'unité : 3 s"],
];
export const REGLES_NOMS = REGLES.map(([k]) => k);

// the faults of one phrase: [{ regle, aide, extrait }]
export const fautes = (t) => REGLES.flatMap(([regle, re, aide]) => { const m = t.match(re); return m ? [{ regle, aide, extrait: t.slice(Math.max(0, m.index - 18), m.index + m[0].length + 18) }] : []; });

// a whole source: its phrases, each with its faults
export const textes = (src, fichier = "") => litteraux(src).map(({ texte, ligne }) => ({ fichier, ligne, texte: phrase(texte) })).filter((p) => p.texte).map((p) => ({ ...p, fautes: fautes(p.texte) }));
