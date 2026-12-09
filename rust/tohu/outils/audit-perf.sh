#!/bin/sh
# The perf audit (the JS debug panel's « audit », perf.js): each of the JS audit's views measured whole, then with each part of the game left out (TOHU_SANS),
# that part's cost the difference. One TOHU_CAPTURE run per cell (≈ 15 s once the shaders are cached), its window on the second screen, without the focus.
#   tohu/outils/audit-perf.sh                     # views 0–4, every part
#   tohu/outils/audit-perf.sh "0 2" "veg heros"   # these views, these parts
# Prints the table (ms a frame, the GPU's in brackets; a part's cost on the GPU's time when there is one: the frame is held at 60 Hz under XWayland) and writes it to audit-perf.tsv here. From rust/, after `cargo build --release -p tohu`.
# shortcut: one run a cell, no repeat nor median; repeat a cell by hand when a cost is under ~0.5 ms
cd "$(dirname "$0")/../.." || exit 1
export LC_ALL=C # awk's decimal point, whatever the machine's language
VUES=${1:-"0 1 2 3 4"}
PARTIES=${2:-"decor veg pierres sol heros pattes bots hud"}
BIN=target/release/tohu
[ -x "$BIN" ] || { echo "pas de $BIN : cargo build --release -p tohu"; exit 1; }
TMP=$(mktemp -d)
OUT=audit-perf.tsv
mesure() { # $1 view, $2 parts left out: "ms gpu"
  TOHU_MUET=1 TOHU_VUE=$1 TOHU_SANS=$2 TOHU_SECONDES=8 TOHU_CAPTURE="$TMP/x.png" timeout 240 "$BIN" 2>/dev/null |
    awk '/^image/ { ms = $2 } /^ *elapsed_gpu :/ { gpu = $3 } END { printf "%s %s", (ms == "" ? "?" : ms), (gpu == "" ? "?" : gpu) }'
}
printf "vue\ttout" > "$OUT"
for p in $PARTIES; do printf "\t%s" "$p" >> "$OUT"; done
echo >> "$OUT"
for v in $VUES; do
  set -- $(mesure "$v" "")
  base=$1 gbase=$2
  ligne="$v\t$1 ($2)"
  for p in $PARTIES; do
    set -- $(mesure "$v" "$p")
    ligne="$ligne\t$(awk -v a="$base" -v b="$1" -v ga="$gbase" -v gb="$2" 'BEGIN { if (ga != "?" && gb != "?" && ga + 0 > 0) printf "%+.1f", ga - gb; else if (a == "?" || b == "?") print "?"; else printf "%+.1f", a - b }')"
  done
  printf "%b\n" "$ligne" >> "$OUT"
  printf "%b\n" "$ligne"
done
rm -rf "$TMP"
echo "(colonne tout : ms par image, GPU entre parenthèses ; les autres : ce que la partie coûte, en ms de GPU s'il est mesuré, sinon par image) → $OUT"
