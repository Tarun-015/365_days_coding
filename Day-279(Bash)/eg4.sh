#!/usr/bin/env bash

# Default values: use $1 if given, otherwise a fallback
name="${1:-Guest}"
city="${CITY:-Bengaluru}"

echo "Name: $name"
echo "City: $city"

text="data_science_with_bash"
echo "Length: ${#text}"
echo "Upper case: ${text^^}"
echo "Replace _ with space: ${text//_/ }"
echo "First 4 chars: ${text:0:4}"
