#!/usr/bin/env bash

words="banana apple cherry apple date"

tr ' ' '\n' <<< "$words" | sort | uniq -c

read -r first second rest <<< "$words"
echo "first=$first second=$second rest=$rest"

if grep -q "cherry" <<< "$words"; then
    echo "cherry is in the list"
fi
