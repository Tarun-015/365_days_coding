#!/usr/bin/env bash

title="data science with bash and data tools"

echo "Replace first 'data':  ${title/data/DATA}"
echo "Replace every 'data':  ${title//data/DATA}"
echo "Replace at start:      ${title/#data/big data}"
echo "Replace at end:        ${title/%tools/utilities}"
echo "Delete every space:    ${title// /}"

for f in report.txt notes.txt summary.txt; do
    echo "  $f -> ${f%.txt}.md"
done
