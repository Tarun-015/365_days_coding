#!/usr/bin/env bash

unset region
mode=""

echo "1. \${region:-north}  -> ${region:-north}   (region still unset: '${region-}')"
echo "2. \${region:=south}  -> ${region:=south}   (region is now: '$region')"
echo "3. \${mode:+verbose}  -> '${mode:+verbose}'      (empty because mode is empty)"
mode="on"
echo "4. \${mode:+verbose}  -> '${mode:+verbose}'"

check() {
    local file=${1:?"usage: check FILE"}
    echo "5. Checking $file"
}
check data.csv
( check ) 2>&1 | sed 's/^/6. Error caught: /'
