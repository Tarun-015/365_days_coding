#!/usr/bin/env bash
set -euo pipefail

die() {
    echo "Error: $*" >&2
    exit 1
}

require() {
    command -v "$1" >/dev/null 2>&1 || die "required command '$1' is not installed"
}

process() {
    local file=$1
    [[ -f $file ]] || die "file '$file' not found"
    [[ -s $file ]] || die "file '$file' is empty"
    echo "Processing $file: $(wc -l < "$file") lines"
}

require awk
require sort

tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
printf "a\nb\nc\n" > "$tmp"

process "$tmp"
( process "/no/such/file" ) || echo "(the call above failed with exit code $?, as expected)"
