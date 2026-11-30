#!/bin/sh
# Proved bounds for the Koch-type polygons of data/fractal.txt (up to 256 sides): S exact,
# the inradius enclosed to 0.1 %, K to 1 %.  One report per polygon in results/fractal/.
#   cargo build --release && ./fractal.sh
# About 15 minutes on 16 cores: the square enumeration grows with the fourth power of the
# number of sides and uses every core.
set -e
cd "$(dirname "$0")"
grep -v '^#' data/fractal.txt | grep '|' | while IFS='|' read -r name poly; do
  slug=$(printf '%s' "$name" | tr -c 'A-Za-z0-9._-' '_')
  target/release/exact "$poly" --no-splits --keps 1/100 --eps 1/1000 > results/fractal/$slug.txt 2>&1
done
echo "wrote $(ls results/fractal | wc -l) reports to results/fractal/"
