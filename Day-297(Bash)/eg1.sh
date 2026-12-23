#!/usr/bin/env bash
set -euo pipefail

repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo"

git init -q
git config user.name "Demo User"
git config user.email "demo@example.com"
git config commit.gpgsign false

for day in 1 2 3; do
    mkdir "Day-$day"
    echo "print('day $day')" > "Day-$day/main.py"
    git add "Day-$day"
    git commit -q -m "Day $day: practice"
done

echo "Commits:"
git log --oneline
echo
echo "Files tracked: $(git ls-files | wc -l)"
