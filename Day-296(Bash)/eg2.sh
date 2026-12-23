#!/usr/bin/env bash

export PS4='+ line ${LINENO}: '

total=0
set -x
for n in 3 5; do
    total=$((total + n))
done
set +x

echo "total = $total (the trace above shows every step)"
