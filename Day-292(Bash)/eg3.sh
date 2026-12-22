#!/usr/bin/env bash

log_line='2026-12-22 09:47:13 ERROR [payments] Timeout after 3021 ms (user=482)'
pattern='^([0-9-]+) ([0-9:]+) ([A-Z]+) \[([a-z]+)\] .* ([0-9]+) ms \(user=([0-9]+)\)$'

if [[ $log_line =~ $pattern ]]; then
    echo "Date:    ${BASH_REMATCH[1]}"
    echo "Time:    ${BASH_REMATCH[2]}"
    echo "Level:   ${BASH_REMATCH[3]}"
    echo "Service: ${BASH_REMATCH[4]}"
    echo "Latency: ${BASH_REMATCH[5]} ms"
    echo "User:    ${BASH_REMATCH[6]}"
fi
