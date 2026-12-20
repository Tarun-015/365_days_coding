#!/usr/bin/env bash

file="my report.txt"

echo 'Single quotes keep everything literal: $file'
echo "Double quotes expand variables: $file"

# Without quotes the space splits the value into two words
# shellcheck disable=SC2086
printf '[%s]\n' $file
printf '[%s]\n' "$file"
