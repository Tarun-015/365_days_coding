#!/usr/bin/env bash

text="Contact tarun@example.com or support@shop.in. Orders #1001, #1042 and #1100 were refunded.
Visit https://example.com/docs and http://test.org for details. Call 9876543210."

echo "-- Emails:"
grep -oE "[[:alnum:]._-]+@[[:alnum:].-]+\.[a-z]{2,}" <<< "$text"
echo "-- Order numbers:"
grep -oE "#[0-9]+" <<< "$text" | tr -d '#'
echo "-- URLs:"
grep -oE "https?://[^ ]+" <<< "$text"
echo "-- Count of order numbers: $(grep -oE '#[0-9]+' <<< "$text" | wc -l)"
