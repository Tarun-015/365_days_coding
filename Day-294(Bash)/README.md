# Mini Project: System Health Monitor

A Bash monitor that reads CPU, memory, disk and process information straight from /proc and standard tools, checks each value against thresholds, and prints a report or JSON.

## Features

- Measures CPU usage from two /proc/stat samples.
- Reads memory use from /proc/meminfo and disk use from df.
- Lists the top processes by memory.
- Flags each metric as OK, WARN or CRIT against configurable thresholds.
- Outputs a readable report or JSON (-j) for other tools.
- Exits with 0, 1 or 2 so cron or CI can react to problems.

## How to run

```bash
bash mini_proj.sh                 # text report
bash mini_proj.sh -j              # JSON output
bash mini_proj.sh -w 60 -c 85 -m /home
# in cron: */10 * * * * bash monitor.sh -j >> health.jsonl || echo "alert"
```

## Functions Implemented

| Function | Responsibility |
|---|---|
| `cpu_usage()` | CPU % from the change between two /proc/stat readings |
| `mem_usage()` | Memory % from MemTotal and MemAvailable |
| `disk_usage()` | Use % of a mount point |
| `status()` | Turns a value into OK / WARN / CRIT |
| `report_text() / report_json()` | Prints the results |
| `main()` | Parses options, collects metrics and sets the exit code |

## Key Learnings

- Linux exposes system state as text files in /proc, so plain Bash can read it.
- CPU usage needs two samples, because /proc/stat holds counters since boot.
- Exit codes (0 OK, 1 WARN, 2 CRIT) let monitoring tools act on the result.
- Offering JSON output makes a shell script easy to plug into other systems.
