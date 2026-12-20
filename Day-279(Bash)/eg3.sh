#!/usr/bin/env bash

today=$(date +%Y-%m-%d)
files_here=$(find . -maxdepth 1 -type f | wc -l)

a=17
b=5
echo "Today is $today"
echo "Files in this folder: $files_here"
echo "$a + $b = $((a + b))"
echo "$a / $b = $((a / b)) (integer division), remainder $((a % b))"
echo "$a / $b = $(echo "scale=2; $a / $b" | bc 2>/dev/null || awk "BEGIN {printf \"%.2f\", $a / $b}")"
