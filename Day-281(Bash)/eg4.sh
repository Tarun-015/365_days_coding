#!/usr/bin/env bash

total=0

add_to_total() {
    local value=$1          # local: only visible inside this function
    total=$((total + value)) # global: changes the outer variable
}

mean() {
    local sum=0 n=0
    for x in "$@"; do
        sum=$((sum + x))
        n=$((n + 1))
    done
    awk -v s="$sum" -v n="$n" 'BEGIN { printf "%.2f\n", s / n }'
}

for v in 10 20 30; do
    add_to_total "$v"
done
echo "Total: $total"
echo "Mean of 4 8 15 16 23 42: $(mean 4 8 15 16 23 42)"
echo "Is 'value' visible outside the function? '${value:-no}'"
