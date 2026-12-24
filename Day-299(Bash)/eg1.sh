#!/usr/bin/env bash
# Requires jq:  sudo apt install jq   (macOS: brew install jq)
set -euo pipefail
command -v jq > /dev/null || { echo "jq is not installed" >&2; exit 1; }

json='{"model": "random_forest", "version": 3,
       "metrics": {"accuracy": 0.874, "f1": 0.812},
       "features": ["age", "income", "tenure", "plan"]}'

echo "Pretty print:"
jq . <<< "$json"
echo "Model name:      $(jq -r '.model' <<< "$json")"
echo "Accuracy:        $(jq '.metrics.accuracy' <<< "$json")"
echo "First feature:   $(jq -r '.features[0]' <<< "$json")"
echo "Feature count:   $(jq '.features | length' <<< "$json")"
echo "All features:    $(jq -r '.features | join(", ")' <<< "$json")"
