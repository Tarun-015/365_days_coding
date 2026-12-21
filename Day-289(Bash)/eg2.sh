#!/usr/bin/env bash

today=$(date +%Y-%m-%d)
echo "Today:          $today"
echo "Yesterday:      $(date -d "$today -1 day" +%Y-%m-%d)"
echo "In 30 days:     $(date -d "$today +30 days" +%Y-%m-%d)"
echo "Day of week:    $(date -d "$today" +%A)"

start="2026-01-01"
end="2026-12-31"
days=$(( ( $(date -d "$end" +%s) - $(date -d "$start" +%s) ) / 86400 ))
echo "Days from $start to $end: $days"

echo "Last 3 days (for file names):"
for i in 2 1 0; do
    echo "  sales_$(date -d "$today -$i day" +%Y%m%d).csv"
done
