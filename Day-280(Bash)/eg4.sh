#!/usr/bin/env bash

for file in report.csv notes.txt model.pkl script.sh photo.png; do
    case "$file" in
        *.csv|*.tsv) kind="data" ;;
        *.txt|*.md)  kind="text" ;;
        *.pkl|*.pt)  kind="model" ;;
        *.sh)        kind="script" ;;
        *)           kind="other" ;;
    esac
    echo "$file -> $kind"
done
