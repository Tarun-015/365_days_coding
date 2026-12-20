#!/usr/bin/env bash

nums=(42 7 19 3 88 15)

echo "Slice [1..3]: ${nums[*]:1:3}"
echo "Indices: ${!nums[*]}"

sum=0
max=${nums[0]}
for n in "${nums[@]}"; do
    sum=$((sum + n))
    (( n > max )) && max=$n
done
echo "Sum: $sum, Max: $max"

mapfile -t sorted < <(printf "%s\n" "${nums[@]}" | sort -n)
echo "Sorted: ${sorted[*]}"
