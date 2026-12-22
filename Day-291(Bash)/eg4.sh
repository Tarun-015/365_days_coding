#!/usr/bin/env bash
set -euo pipefail

root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
cd "$root"
echo "alpha" > "report final.txt"
echo "beta gamma" > "notes.txt"
echo "delta" > "my data.txt"

echo "-- Unsafe: plain xargs splits names on spaces"
# shellcheck disable=SC2038  # deliberately unsafe, to show the problem
find . -name "*.txt" | xargs wc -w 2>&1 | head -4 || true

echo "-- Safe: -print0 with xargs -0"
find . -name "*.txt" -print0 | xargs -0 wc -w

echo "-- Parallel gzip, 2 at a time:"
find . -name "*.txt" -print0 | xargs -0 -P 2 -n 1 gzip
ls
