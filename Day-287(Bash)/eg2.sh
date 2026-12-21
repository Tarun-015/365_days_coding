#!/usr/bin/env bash

echo "This script's process ID: $$"

sleep 0.2 &
pid=$!
echo "Started a background job with PID $pid"

( sleep 0.1; exit 3 ) &
failing=$!

wait "$pid"
echo "Job $pid exited with status $?"

wait "$failing" || echo "Job $failing exited with status $?"
