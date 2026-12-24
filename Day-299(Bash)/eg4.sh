#!/usr/bin/env bash
set -euo pipefail
command -v jq > /dev/null || { echo "jq is not installed" >&2; exit 1; }

users='[{"name": "Tarun", "age": 21, "city": "Bengaluru"},
        {"name": "Aman, Jr.", "age": 22, "city": "Pune"}]'

echo "-- JSON to CSV (commas inside values are quoted correctly):"
jq -r '(.[0] | keys_unsorted | @csv), (.[] | [.name, .age, .city] | @csv)' <<< "$users"

echo "-- JSON to TSV for awk/cut:"
jq -r '.[] | [.name, .age] | @tsv' <<< "$users"

echo "-- Building JSON safely from shell variables (handles quotes):"
name='Riya "RJ" Sharma'
score=91
jq -n --arg name "$name" --argjson score "$score" '{name: $name, score: $score, passed: ($score >= 40)}'

echo "-- Reading a JSON config value into a variable:"
config='{"db": {"host": "localhost", "port": 5432}}'
port=$(jq -r '.db.port' <<< "$config")
echo "Connecting on port $port"
