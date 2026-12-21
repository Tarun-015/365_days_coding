#!/usr/bin/env bash

process_file() {
    local n=$1
    sleep 0.3
    echo "processed file_$n (worker PID $$)"
}
export -f process_file

start=$(date +%s.%N)
seq 1 8 | xargs -P 4 -I{} bash -c 'process_file {}'
end=$(date +%s.%N)

awk -v s="$start" -v e="$end" 'BEGIN { printf "8 files, 4 at a time: %.1fs (sequential would be about 2.4s)\n", e - s }'
