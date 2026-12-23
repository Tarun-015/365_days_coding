#!/usr/bin/env bash

path="/home/tarun/projects/sales/data/2026_sales.backup.csv"

echo "Full path:              $path"
echo "File name (##*/):       ${path##*/}"
echo "Directory (%/*):        ${path%/*}"
file=${path##*/}
echo "Without last ext (%.*): ${file%.*}"
echo "Without all ext (%%.*): ${file%%.*}"
echo "Last extension (##*.):  ${file##*.}"
echo "All extensions (#*.):   ${file#*.}"
