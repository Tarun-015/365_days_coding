#!/usr/bin/env bash

sales="region,product,qty,price
North,Laptop,3,55000
South,Mouse,25,450
North,Monitor,4,9500
South,Laptop,2,54000
West,Keyboard,10,1200"

echo "$sales" | awk -F, '
NR > 1 {
    revenue = $3 * $4
    by_region[$1] += revenue
    total += revenue
}
END {
    for (r in by_region)
        printf "%-6s %10d  (%.1f%%)\n", r, by_region[r], 100 * by_region[r] / total
    printf "TOTAL  %10d\n", total
}' | sort -k2 -rn
