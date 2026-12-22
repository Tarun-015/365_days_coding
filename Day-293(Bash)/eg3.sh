#!/usr/bin/env bash

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

echo "Training log (shown and saved):"
for epoch in 1 2 3; do
    echo "epoch $epoch loss=$(awk -v e="$epoch" 'BEGIN { printf "%.3f", 1 / (e + 1) }')"
done | tee "$dir/train.log"

echo
echo "Saved $(wc -l < "$dir/train.log") lines to the log file"

echo "appended line" | tee -a "$dir/train.log" > /dev/null
echo "Now $(wc -l < "$dir/train.log") lines"
