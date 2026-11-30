#!/bin/sh
# Proved bounds for every polygon of data/polygons.txt: S exact, the inradius and the
# bounded-turning constant K enclosed.  One report per polygon in results/proved/.
#   cargo build --release && ./proved.sh [jobs=4]
# Takes a few minutes; the nearly round polygons are the slow ones.
set -e
cd "$(dirname "$0")"
E=target/release/exact
grep -v '^#' data/polygons.txt | grep '|' | while IFS='|' read -r name poly; do
  slug=$(printf '%s' "$name" | tr -c 'A-Za-z0-9._-' '_')
  printf '%s\t%s\n' "$slug" "$poly"
done | xargs -P "${1:-4}" -d '\n' -n 1 sh -c '
  slug=$(printf "%s" "$1" | cut -f1); poly=$(printf "%s" "$1" | cut -f2)
  # two polygons with a very large range of sizes are enclosed to 1 % instead of 0.1 % / 0.01 %
  case "$slug" in
    quasi_prod_K2best_best|quasi_prod_comb_best) tol="--keps 1/100 --eps 1/100" ;;
    *) tol="--keps 1/1000 --eps 1/10000" ;;
  esac
  '"$E"' "$poly" --turning $tol > results/proved/$slug.txt 2>&1
' _
# the long-arm polygon of Remark 2: squares, diameter and K only
grep '^quasi_prod_K2best_best|' data/polygons.txt | cut -d'|' -f2 | xargs -d '\n' $E --no-doorways --keps 1/100 > results/proved/quasi_prod_K2best_best.diam.txt
echo "wrote $(ls results/proved | wc -l) reports to results/proved/"
