#!/usr/bin/env bash
set -euo pipefail

lock="${TMPDIR:-/tmp}/day289_demo.lock"

job() {
    local name=$1
    (
        if ! flock -n 9; then
            echo "$name: another copy is running, skipping"
            exit 0
        fi
        echo "$name: got the lock, working..."
        sleep 0.5
        echo "$name: done"
    ) 9> "$lock"
}

job "run-1" &
sleep 0.1
job "run-2"
wait
rm -f "$lock"
