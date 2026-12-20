#!/usr/bin/env bash

tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
cat > "$tmp" <<'EOF'
2026-12-18 INFO  training started
2026-12-18 WARN  learning rate is high
2026-12-18 ERROR out of memory on batch 32
2026-12-19 INFO  training resumed
2026-12-19 ERROR NaN loss at epoch 4
2026-12-20 INFO  model saved
EOF

echo "-- Lines with ERROR:"
grep "ERROR" "$tmp"
echo "-- Count of ERROR lines: $(grep -c "ERROR" "$tmp")"
echo "-- Case-insensitive search for 'training', with line numbers:"
grep -in "training" "$tmp"
echo "-- Lines that are NOT INFO:"
grep -v "INFO" "$tmp"
