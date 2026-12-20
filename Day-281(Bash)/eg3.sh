#!/usr/bin/env bash

# A function "returns" data by printing it, and success/failure via its exit status
square() {
    echo $(( $1 * $1 ))
}

is_even() {
    (( $1 % 2 == 0 ))
}

result=$(square 12)
echo "12 squared is $result"

for n in 7 10; do
    if is_even "$n"; then
        echo "$n is even"
    else
        echo "$n is odd"
    fi
done
