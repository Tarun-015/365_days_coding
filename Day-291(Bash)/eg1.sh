#!/usr/bin/env bash
set -euo pipefail

root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
mkdir -p "$root"/{data/raw,data/clean,notebooks,src}
touch "$root"/data/raw/{sales_2025.csv,sales_2026.csv,notes.txt}
touch "$root"/notebooks/{eda.ipynb,model.ipynb} "$root"/src/{train.py,utils.py}

cd "$root"
echo "-- All CSV files:"
find . -name "*.csv"
echo "-- Directories only, at most 2 levels deep:"
find . -maxdepth 2 -type d | sort
echo "-- Python files or notebooks:"
find . \( -name "*.py" -o -name "*.ipynb" \) | sort
