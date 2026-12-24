#!/usr/bin/env bash
set -euo pipefail
command -v jq > /dev/null || { echo "jq is not installed" >&2; exit 1; }

orders='[
  {"id": 1, "city": "Pune",   "amount": 1200},
  {"id": 2, "city": "Mumbai", "amount": 450},
  {"id": 3, "city": "Pune",   "amount": 3100},
  {"id": 4, "city": "Delhi",  "amount": 990},
  {"id": 5, "city": "Mumbai", "amount": 2200}
]'

echo "-- Revenue and order count by city:"
jq 'group_by(.city)
    | map({city: .[0].city, orders: length, revenue: (map(.amount) | add)})
    | sort_by(-.revenue)' <<< "$orders"

echo "-- Add a tax field to every order (18%):"
jq -c 'map(. + {with_tax: (.amount * 1.18 | round)})' <<< "$orders"
