#!/usr/bin/env bash
# Try:  bash eg2.sh one "two words" three

echo "Script: $0"
echo "Number of arguments: $#"

i=1
for arg in "$@"; do
    echo "  arg $i: $arg"
    ((i++))
done

if [[ $# -eq 0 ]]; then
    echo "(No arguments given. Try: bash eg2.sh one \"two words\" three)"
fi
