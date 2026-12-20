#!/usr/bin/env bash

marks=78

if [[ $marks -ge 90 ]]; then
    grade="A"
elif [[ $marks -ge 75 ]]; then
    grade="B"
elif [[ $marks -ge 60 ]]; then
    grade="C"
else
    grade="F"
fi

echo "Marks: $marks -> Grade: $grade"
