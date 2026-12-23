#!/usr/bin/env bash

name="tarun chaudhary"
echo "Upper: ${name^^}"
echo "Lower: ${name,,}"
echo "Capitalise first letter: ${name^}"

# shellcheck disable=SC2034  # read indirectly through ${!var} below
env_dev="dev.example.com"
# shellcheck disable=SC2034
env_prod="prod.example.com"
for stage in dev prod; do
    var="env_$stage"
    echo "Host for $stage: ${!var}"      # indirect expansion
done

arr=(alpha beta gamma delta)
echo "Array upper-cased: ${arr[*]^^}"
echo "Strip trailing 'a' from each: ${arr[*]%a}"
