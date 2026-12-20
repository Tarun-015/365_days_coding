#!/usr/bin/env bash
set -euo pipefail

workdir=$(mktemp -d)
cleanup() {
    rm -rf "$workdir"
    echo "Cleanup: removed $workdir"
}
trap cleanup EXIT

echo "Working in $workdir"
echo "temporary data" > "$workdir/data.txt"
wc -c < "$workdir/data.txt"
echo "Script finished; the trap will clean up now"
