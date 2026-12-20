#!/usr/bin/env bash

text="the model learns patterns from data and the data must be clean and the model must be tested"

declare -A count
for word in $text; do
    count[$word]=$(( ${count[$word]:-0} + 1 ))
done

echo "Top words:"
for w in "${!count[@]}"; do
    echo "${count[$w]} $w"
done | sort -k1,1rn -k2 | head -5
