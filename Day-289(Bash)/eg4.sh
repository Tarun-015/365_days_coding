#!/usr/bin/env bash
set -euo pipefail

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

ensure_line() {
    local line=$1 file=$2
    grep -qxF "$line" "$file" 2>/dev/null || echo "$line" >> "$file"
}

setup() {
    mkdir -p "$dir/data/raw" "$dir/data/clean"
    ensure_line "export PROJECT=sales" "$dir/env.sh"
    ensure_line "export MODE=prod" "$dir/env.sh"
}

setup
setup
setup

echo "Ran setup 3 times. env.sh still has $(wc -l < "$dir/env.sh") lines:"
cat "$dir/env.sh"
