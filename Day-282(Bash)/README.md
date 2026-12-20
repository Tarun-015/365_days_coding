# Mini Project: Log File Analyzer

A Bash script that analyses a web server access log and prints a summary report: traffic, status codes, top endpoints, top IPs and slow requests.

## Features

- Generates a sample access log if no file is given.
- Counts total requests and unique visitors.
- Breaks down HTTP status codes and the error rate.
- Lists the top endpoints and top IP addresses.
- Finds requests slower than a threshold and reports the average response time.
- Validates arguments and prints usage help.

## How to run

```bash
bash mini_proj.sh                 # analyse a generated sample log
bash mini_proj.sh access.log 500  # your own log, slow threshold 500 ms
bash mini_proj.sh --help
```

## Functions Implemented

| Function | Responsibility |
|---|---|
| `usage()` | Prints help text |
| `make_sample_log()` | Creates a realistic demo log |
| `section()` | Prints a section header |
| `analyze()` | Runs every report on the log file |
| `main()` | Parses arguments and controls the flow |

## Key Learnings

- Small Unix tools (`awk`, `sort`, `uniq`, `head`) combine into powerful pipelines.
- `awk` handles column-based text and arithmetic in one pass.
- `mktemp` and `trap` keep temporary files safe and cleaned up.
- A `main` function plus argument checks makes a script behave like a real tool.
