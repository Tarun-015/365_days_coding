#!/usr/bin/env bash
set -euo pipefail

root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
cd "$root"
for i in 1 2 3; do seq 1 $((i * 100)) > "part_$i.csv"; done
touch cache.tmp other.tmp

echo "-- Line counts with -exec ... {} +"
find . -name "*.csv" -exec wc -l {} + | sort -k2

echo "-- Deleting *.tmp files:"
find . -name "*.tmp" -print -delete
echo "Remaining files: $(find . -type f | wc -l)"
