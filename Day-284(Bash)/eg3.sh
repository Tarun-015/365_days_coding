#!/usr/bin/env bash

config="learning_rate = 0.01
epochs = 10
# batch_size = 16
batch_size = 32"

echo "-- Change epochs to 50:"
echo "$config" | sed 's/^epochs = .*/epochs = 50/'

echo "-- Remove comment lines:"
echo "$config" | sed '/^#/d'

echo "-- Turn 'key = value' into 'KEY=value':"
echo "$config" | sed '/^#/d' | sed -E 's/^([a-z_]+) = (.*)$/\U\1\E=\2/'
