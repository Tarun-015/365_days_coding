#!/usr/bin/env bash
set -euo pipefail
command -v jq > /dev/null || { echo "jq is not installed" >&2; exit 1; }

orders='[
  {"id": 1, "city": "Pune",      "amount": 1200, "status": "delivered"},
  {"id": 2, "city": "Mumbai",    "amount": 450,  "status": "cancelled"},
  {"id": 3, "city": "Pune",      "amount": 3100, "status": "delivered"},
  {"id": 4, "city": "Delhi",     "amount": 990,  "status": "delivered"},
  {"id": 5, "city": "Mumbai",    "amount": 2200, "status": "pending"}
]'

echo "-- Delivered orders over 1000:"
jq -c '.[] | select(.status == "delivered" and .amount > 1000)' <<< "$orders"

echo "-- Just the IDs of Mumbai orders:"
jq -c '[.[] | select(.city == "Mumbai") | .id]' <<< "$orders"

echo "-- Total delivered revenue:"
jq '[.[] | select(.status == "delivered") | .amount] | add' <<< "$orders"

echo "-- Sorted by amount, highest first:"
jq -r 'sort_by(-.amount) | .[] | "\(.id)  \(.city)  \(.amount)"' <<< "$orders"
