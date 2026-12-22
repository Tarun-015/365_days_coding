#!/usr/bin/env bash

old="alice
bob
carol
dave"
new="bob
carol
erin
alice"

echo "-- Users in both lists:"
comm -12 <(sort <<< "$old") <(sort <<< "$new")
echo "-- Only in the old list:"
comm -23 <(sort <<< "$old") <(sort <<< "$new")
echo "-- Only in the new list:"
comm -13 <(sort <<< "$old") <(sort <<< "$new")

echo "-- diff of the sorted lists:"
diff <(sort <<< "$old") <(sort <<< "$new") || true

count=0
while read -r _; do
    ((count++))
done < <(printf "a\nb\nc\n")
echo "Lines counted in the current shell: $count"
