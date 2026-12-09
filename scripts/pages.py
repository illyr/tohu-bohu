"""Builds the GitHub Pages site: copies the game to OUT and tags every relative module URL with ?v=SHA,
so a browser never mixes modules of two deploys (Pages caches each file 10 min). Usage: pages.py OUT SHA"""
import re, shutil, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIT = re.compile(r"""(["'])((?:\.{1,2}/)[^"'?\s]+\.js)\1""")  # "./x.js", '../src/y.js'
SRC = re.compile(r"""(<script[^>]*\ssrc=")([^"/:?]+\.js)(")""")  # <script src="x.js"> in the poc pages


def build(out: Path, sha: str) -> int:
    shutil.rmtree(out, ignore_errors=True)
    shutil.copytree(ROOT, out, ignore=shutil.ignore_patterns(".git", ".github", ".playwright-mcp", "node_modules", "rust", "test", "zz-*", ".DS_Store"))
    tagged = 0
    for f in [*out.rglob("*.js"), *out.rglob("*.html")]:
        s = f.read_text(encoding="utf-8")
        t, n = LIT.subn(lambda m: f"{m[1]}{m[2]}?v={sha}{m[1]}", s)
        t, k = SRC.subn(lambda m: f"{m[1]}{m[2]}?v={sha}{m[3]}", t)
        if f.name == "version.js":
            t = t.replace('JEU = "dev"', f'JEU = "{sha}"')
            assert sha in t, "version.js not stamped"
        if t != s:
            f.write_text(t, encoding="utf-8")
        tagged += n + k
    (out / ".nojekyll").write_text("")  # serve the files as they are
    return tagged


if __name__ == "__main__":
    n = build(Path(sys.argv[1]).resolve(), sys.argv[2])
    assert n > 100, f"only {n} module URLs tagged"
    print(f"{n} module URLs tagged with ?v={sys.argv[2]}")
