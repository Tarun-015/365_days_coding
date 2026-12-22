#!/usr/bin/env bash

check() {
    local label=$1 pattern=$2; shift 2
    for value in "$@"; do
        if [[ $value =~ $pattern ]]; then
            printf "%-6s %-22s valid\n" "$label" "$value"
        else
            printf "%-6s %-22s INVALID\n" "$label" "$value"
        fi
    done
}

check "email" '^[[:alnum:]._%+-]+@[[:alnum:].-]+\.[[:alpha:]]{2,}$' "tarun@example.com" "bad@email" "a.b@site.co.in"
check "phone" '^[6-9][0-9]{9}$' "9876543210" "12345" "5876543210"
check "date"  '^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$' "2026-12-22" "2026-13-01" "2026-02-30"
echo "(Note: the date pattern checks the format only; 2026-02-30 still passes.)"
