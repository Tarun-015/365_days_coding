#!/usr/bin/env bash

declare -A marks=(
    [Tarun]=91
    [Aman]=74
    [Riya]=82
)
marks[Kabir]=38

echo "Riya scored ${marks[Riya]}"
echo "Students: ${#marks[@]}"

for name in $(printf "%s\n" "${!marks[@]}" | sort); do
    printf "%-6s %3d\n" "$name" "${marks[$name]}"
done

if [[ -v marks[Neha] ]]; then
    echo "Neha found"
else
    echo "Neha is not in the list"
fi
