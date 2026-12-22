#!/usr/bin/env bash

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
log="$dir/run.log"

echo "first run" > "$log"
echo "second run" > "$log"
echo "After > twice: $(wc -l < "$log") line(s)"

echo "third run" >> "$log"
echo "After >>: $(wc -l < "$log") line(s)"

{
    echo "header"
    seq 1 3
    echo "footer"
} > "$dir/block.txt"
echo "Grouped output: $(tr '\n' ' ' < "$dir/block.txt")"

wc -l < "$dir/block.txt"
