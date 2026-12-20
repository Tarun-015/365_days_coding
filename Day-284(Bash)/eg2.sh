#!/usr/bin/env bash

csv="name,dept,salary
Tarun,Data,120000
Aman,Web,85000
Riya,Data,110000
Kabir,Ops,70000
Neha,Web,95000"

echo "-- Names only (column 1):"
echo "$csv" | tail -n +2 | cut -d, -f1

echo "-- Sorted by salary, highest first:"
echo "$csv" | tail -n +2 | sort -t, -k3,3nr

echo "-- Employees per department:"
echo "$csv" | tail -n +2 | cut -d, -f2 | sort | uniq -c
