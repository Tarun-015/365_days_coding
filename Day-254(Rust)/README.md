# Mini Project: Student Grade Analyzer

A command-line program that analyzes student marks using generics, closures and lifetimes.

## Features

- Stores students and their marks.
- Computes average, highest and lowest marks.
- Assigns grades with a closure-based rule.
- Filters students with any custom condition.
- Finds the top student and returns a reference to it.

## Functions Implemented

| Function | Responsibility |
|---|---|
| `average()` | Generic average for any numeric slice |
| `grade()` | Converts marks into a letter grade |
| `filter_students()` | Returns students matching a closure |
| `top_student()` | Returns a reference to the best student |
| `main()` | Runs the report |

## Key Learnings

- Generic functions work across number types.
- Closures let the caller decide the filtering rule.
- Lifetimes let `top_student` return a reference instead of a copy.
- Combining these features keeps the code short and reusable.
