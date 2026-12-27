# Mini Project: Expense Tracker CLI

A Node.js command-line expense tracker. It stores expenses in a JSON file, validates every input, summarises spending by category and month, warns when a budget is exceeded, exports CSV, and includes its own test suite.

## Features

- Adds expenses with amount, category, note and date (defaults to today).
- Lists expenses, optionally filtered by month or category.
- Summarises totals by category with percentages and a text bar chart.
- Checks monthly spending against per-category budgets.
- Exports to CSV with proper quoting.
- Writes data safely (temp file + rename) and validates input with a custom error class.
- Runs a self-contained demo with no arguments, and tests with `node mini_proj.js test`.

## How to run

```bash
node mini_proj.js                                    # demo with a temporary file
node mini_proj.js add 450 food --note "Groceries"
node mini_proj.js summary --month 2026-12
node mini_proj.js budget food 5000
node mini_proj.js budget --month 2026-12
node mini_proj.js export > expenses.csv
node mini_proj.js test                               # run the built-in tests
```

## Functions Implemented

| Function | Responsibility |
|---|---|
| `validateExpense()` | Checks amount, category and date; throws ValidationError |
| `load() / save()` | Reads and atomically writes the JSON data file |
| `addExpense()` | Validates and stores a new expense |
| `summarise()` | Totals by category for an optional month |
| `checkBudgets()` | Compares spending with budgets |
| `toCSV()` | Exports with CSV quoting |
| `runTests()` | Assertions with node:assert |

## Key Learnings

- `process.argv` gives command-line arguments, so a Node script can work like a real CLI tool.
- Writing to a temporary file and renaming it means a crash never leaves a half-written data file.
- Storing money in paise (integers) avoids floating-point rounding errors.
- Small built-in tests (`node:assert`) catch regressions without installing anything.
