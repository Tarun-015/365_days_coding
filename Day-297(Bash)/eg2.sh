#!/usr/bin/env bash
set -euo pipefail

repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo"
git init -q
git config user.name "Demo User"
git config user.email "demo@example.com"
git config commit.gpgsign false

files=(app.py utils.py query.sql notes.md test_app.py etl.sh)
for i in $(seq 1 12); do
    f=${files[i % ${#files[@]}]}
    echo "change $i" >> "$f"
    git add "$f"
    GIT_AUTHOR_DATE="2026-12-$((10 + i / 3))T10:00:00" GIT_COMMITTER_DATE="2026-12-$((10 + i / 3))T10:00:00" \
        git commit -q -m "Update $f"
done

echo "-- Commits per day:"
git log --format='%ad' --date=short | sort | uniq -c
echo "-- Files changed most often:"
git log --name-only --format='' | sort | uniq -c | sort -rn | head -3
echo "-- Changes by file type:"
git log --name-only --format='' | sed -n 's/.*\.//p' | sort | uniq -c | sort -rn
