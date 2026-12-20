#!/usr/bin/env bash

tmp=$(mktemp -d)
touch "$tmp/data.csv"

for path in "$tmp/data.csv" "$tmp" "$tmp/missing.txt"; do
    if [[ -f $path ]]; then
        echo "$path is a file"
    elif [[ -d $path ]]; then
        echo "$path is a directory"
    else
        echo "$path does not exist"
    fi
done

email="tarun@example.com"
if [[ $email =~ ^[^@]+@[^@]+\.[a-z]+$ ]]; then
    echo "$email looks like a valid email"
fi

empty=""
[[ -z $empty ]] && echo "The variable 'empty' is empty"

rm -r "$tmp"
