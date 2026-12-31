# Mini Project: Log Analyzer CLI

A command-line tool that streams a web-server access log line by line and reports traffic, errors and latency. It works on files of any size because it never loads the whole file into memory. Run it with `--demo` to generate a sample log first.

## Features

- Streams the log with `readline`, so memory use does not grow with file size
- Parses each line with a regular expression and counts malformed lines instead of crashing
- Reports requests, error rate, status-code classes, top paths and slowest endpoints
- Latency percentiles (p50, p95, p99) and requests per hour
- Filters by `--status`, `--path` and `--since`
- `--json` output for scripts, and a non-zero exit code when the error rate passes `--max-error-rate`

## How to run

```bash
node mini_proj.js --demo
node mini_proj.js access.log --status 5xx
node mini_proj.js access.log --path /api/orders --json
node mini_proj.js access.log --max-error-rate 2   # exits 1 if the 5xx rate is above 2%
```

## Functions Implemented

| Function | Responsibility |
|---|---|
| `parseArgs` | Reads command-line options with node:util's parseArgs |
| `parseLine` | Turns one log line into an object, or null if malformed |
| `percentile` | Nearest-rank percentile of a sorted array |
| `analyze` | Streams the file and builds all the statistics |
| `formatReport` | Prints the human-readable report |
| `writeDemoLog` | Generates a realistic sample log |

## Key Learnings

- Streaming with readline keeps memory flat on large files
- Validating each line and counting bad ones is more robust than throwing on the first error
- Percentiles show what averages hide: a few slow requests dominate p99
- Exit codes let a CLI act as a check in scripts and CI pipelines
- node:util parseArgs gives typed options without a dependency
