#!/usr/bin/env bash

task() {
    local name=$1 seconds=$2
    sleep "$seconds"
    echo "$name finished after ${seconds}s"
}

start=$SECONDS
task "download" 1 &
task "preprocess" 1 &
task "train" 1 &
wait
echo "All three ran in parallel in about $((SECONDS - start))s (not 3s)"
