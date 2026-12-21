#!/usr/bin/env bash

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

project="sales_model"
lr=0.01

cat > "$tmp/config.yaml" <<EOF
project: $project
training:
  learning_rate: $lr
  epochs: 20
created: $(date +%Y-%m-%d)
EOF

echo "Generated config:"
cat "$tmp/config.yaml"
