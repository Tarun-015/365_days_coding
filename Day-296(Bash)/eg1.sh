#!/usr/bin/env bash

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

cat > "$dir/broken.sh" <<'EOF'
for i in 1 2 3; do
    echo $i
EOF

echo "-- bash -n finds syntax errors without running the script:"
bash -n "$dir/broken.sh" 2>&1 | sed "s|$dir/||" || true

cat > "$dir/risky.sh" <<'EOF'
file=$1
rm $file
EOF
echo
echo "-- shellcheck finds risky code (here: an unquoted variable passed to rm):"
if command -v shellcheck > /dev/null; then
    shellcheck -s bash "$dir/risky.sh" 2>&1 | grep -E "SC[0-9]+" | sed 's/^ *//' | head -3
else
    echo "(shellcheck not installed: sudo apt install shellcheck)"
fi
