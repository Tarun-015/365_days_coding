#!/usr/bin/env bash

skills=("Python" "SQL" "Machine Learning" "Bash")

echo "First skill: ${skills[0]}"
echo "Number of skills: ${#skills[@]}"

skills+=("Rust")
echo "After adding: ${skills[*]}"

for s in "${skills[@]}"; do
    echo "- $s"
done
