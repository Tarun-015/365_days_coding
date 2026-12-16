# Mini Project: CSV Sales Report Analyzer

A command-line program that reads sales data from a CSV file, skips bad rows with clear errors, and prints a summary report.

## Features

- Writes a sample CSV file and reads it back.
- Parses each row into a struct with error handling.
- Reports invalid rows with the line number and reason.
- Aggregates revenue by region and by product.
- Finds the top product by revenue and the average order value.

## Functions Implemented

| Function | Responsibility |
|---|---|
| `parse_line()` | Turns one CSV line into a Sale or an error |
| `load_sales()` | Reads the file and collects valid rows and errors |
| `revenue_by()` | Groups revenue by any field using a closure |
| `print_report()` | Prints the formatted report |
| `main()` | Creates the sample file and runs the analysis |

## Key Learnings

- Real data has bad rows; the program reports them instead of crashing.
- A custom error enum with `From` keeps parsing code short.
- One generic `revenue_by` function serves both region and product reports.
- This project combines file I/O, errors, closures and HashMap.
