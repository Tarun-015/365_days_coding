#!/usr/bin/env bash

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

emit() {
    echo "normal output"
    echo "an error message" >&2
}

emit > "$dir/out.txt" 2> "$dir/err.txt"
echo "stdout file: $(cat "$dir/out.txt")"
echo "stderr file: $(cat "$dir/err.txt")"

emit > "$dir/both.txt" 2>&1
echo "both together: $(tr '\n' '|' < "$dir/both.txt")"

emit 2> /dev/null
echo "(the error above was discarded)"
