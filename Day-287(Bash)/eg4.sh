#!/usr/bin/env bash

if timeout 1 sleep 0.2; then
    echo "Fast command finished in time"
fi

timeout 1 sleep 5
status=$?
if [[ $status -eq 124 ]]; then
    echo "Slow command was stopped by timeout (exit status 124)"
fi

for attempt in 1 2 3; do
    if (( RANDOM % 2 == 0 )) || [[ $attempt -eq 3 ]]; then
        echo "Attempt $attempt succeeded"
        break
    fi
    echo "Attempt $attempt failed, retrying..."
    sleep 0.1
done
