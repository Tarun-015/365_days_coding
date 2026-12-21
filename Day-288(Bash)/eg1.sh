#!/usr/bin/env bash
# Try:  bash eg1.sh -v -n 3 -o report.txt input.csv

verbose=false
count=1
output="out.txt"

parse() {
    local OPTIND opt
    while getopts ":vn:o:" opt; do
        case $opt in
            v) verbose=true ;;
            n) count=$OPTARG ;;
            o) output=$OPTARG ;;
            :) echo "Option -$OPTARG needs a value" >&2; return 2 ;;
            \?) echo "Unknown option -$OPTARG" >&2; return 2 ;;
        esac
    done
    shift $((OPTIND - 1))
    echo "verbose=$verbose count=$count output=$output remaining=[$*]"
}

if [[ $# -gt 0 ]]; then
    parse "$@"
else
    parse -v -n 3 -o report.txt input.csv
    parse -n || echo "(parse returned $?)"
    parse -x file.csv || echo "(parse returned $?)"
fi
