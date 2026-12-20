#!/usr/bin/env bash

for lang in Python SQL Rust Bash; do
    echo "I know $lang"
done

for i in {1..5}; do
    printf "%d squared = %d\n" "$i" $((i * i))
done

count=3
while [[ $count -gt 0 ]]; do
    echo "Countdown: $count"
    ((count--))
done

printf "alpha\nbeta\ngamma\n" | while IFS= read -r line; do
    echo "Read line: $line"
done
