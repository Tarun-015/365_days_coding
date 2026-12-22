#!/usr/bin/env bash
set -euo pipefail

root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
cd "$root"

head -c 2000000 /dev/zero > big_model.bin
head -c 500 /dev/zero > small.txt
touch -d "40 days ago" old_log.log
touch -d "2 days ago" recent_log.log

echo "-- Files larger than 1 MB:"
find . -type f -size +1M
echo "-- Files modified more than 30 days ago:"
find . -type f -mtime +30
echo "-- Files modified in the last 7 days:"
find . -type f -mtime -7 | sort
echo "-- Empty files:"
touch empty.txt
find . -type f -empty
