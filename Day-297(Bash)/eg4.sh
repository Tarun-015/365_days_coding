#!/usr/bin/env bash
set -euo pipefail

repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo"
git init -q
git config user.name "Demo User"
git config user.email "demo@example.com"
git config commit.gpgsign false
echo "v1" > app.py && git add app.py && git commit -q -m "init"

require_clean_tree() {
    if [[ -n $(git status --porcelain) ]]; then
        echo "Refusing to continue: uncommitted changes:" >&2
        git status --short >&2
        return 1
    fi
    echo "Working tree is clean"
}

release() {
    require_clean_tree || return 1
    local version=$1
    git tag -a "$version" -m "Release $version"
    echo "Tagged $version at $(git rev-parse --short HEAD)"
}

release v1.0
echo "v2 draft" >> app.py
release v1.1 || echo "(release v1.1 was refused, as it should be)"
echo "Tags: $(git tag | tr '\n' ' ')"
