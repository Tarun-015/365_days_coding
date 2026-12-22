#!/usr/bin/env bash

lines="order 1001 shipped to Pune
ORDER 1002 pending
refund 77 issued
order 1003 shipped to Delhi"

echo "-- Lines starting with 'order' (any case):"
grep -iE "^order" <<< "$lines"
echo "-- Lines containing a 4-digit number:"
grep -E "[0-9]{4}" <<< "$lines"
echo "-- Lines ending in a capitalised word:"
grep -E "[A-Z][a-z]+$" <<< "$lines"
echo "-- Shipped OR pending:"
grep -E "shipped|pending" <<< "$lines"
