#!/usr/bin/env bash
set -euo pipefail

repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo"
git init -q
git config user.name "Demo User"
git config user.email "demo@example.com"
git config commit.gpgsign false

cat > .git/hooks/pre-commit <<'EOF'
#!/usr/bin/env bash
# Block commits that contain likely secrets or very large files
status=0
while IFS= read -r f; do
    [[ -f $f ]] || continue
    if grep -nE '(api_key|password|secret)[[:space:]]*=' "$f" > /dev/null; then
        echo "pre-commit: possible secret in $f" >&2
        status=1
    fi
    if (( $(wc -c < "$f") > 1000000 )); then
        echo "pre-commit: $f is larger than 1 MB" >&2
        status=1
    fi
done < <(git diff --cached --name-only)
exit $status
EOF
chmod +x .git/hooks/pre-commit

echo "x = 1" > clean.py
git add clean.py
git commit -q -m "Add clean file" && echo "Commit 1 accepted"

echo 'api_key = "sk-123"' > config.py
git add config.py
git commit -q -m "Add config" 2>&1 || echo "Commit 2 was blocked by the hook"

echo "Commits in history: $(git rev-list --count HEAD)"
