# Mini Project: CSV Data Cleaning Pipeline

A Bash pipeline that validates, cleans and summarises a messy CSV file using awk, sort and getopts, then writes a clean file plus a data-quality report.

## Features

- Checks the header and the column count of every row.
- Trims spaces, normalises text case and standardises dates to YYYY-MM-DD.
- Rejects rows with missing or non-numeric amounts, with the reason and line number.
- Removes exact duplicate rows.
- Writes the clean CSV, a rejects file and a summary by city.
- Runs on a built-in messy sample when no file is given.

## How to run

```bash
bash mini_proj.sh                          # run on the built-in messy sample
bash mini_proj.sh -o cleaned/ orders.csv   # clean your own file into cleaned/
```

## Functions Implemented

| Function | Responsibility |
|---|---|
| `make_sample()` | Creates a messy demo CSV |
| `validate_header()` | Checks the expected columns |
| `clean()` | awk pass: trim, normalise, validate, split into clean and rejected rows |
| `dedupe()` | Removes duplicate rows, keeping the header |
| `report()` | Prints row counts, rejection reasons and revenue by city |
| `main()` | Parses options and runs the pipeline |

## Key Learnings

- `awk` can validate, transform and route rows to different files in a single pass.
- Keeping rejected rows with a reason makes data cleaning auditable.
- `sort -u` after the header removes duplicates cheaply.
- The same steps as a pandas cleaning notebook, written as a reusable command-line tool.
