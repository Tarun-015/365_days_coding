# Processes, Background Jobs and Parallelism

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Background jobs | Running commands with & and waiting with wait |
| 2 | Process info | $$, $!, exit status of background jobs |
| 3 | Parallel work | xargs -P to run tasks concurrently |
| 4 | timeout | Stopping commands that take too long |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- `command &` runs in the background; `$!` holds its PID and `wait` waits for it.
- `wait PID` returns that job's exit status, so background failures can still be caught.
- `xargs -P N` runs up to N tasks at once, an easy way to parallelise work over files.
- `timeout` stops commands that hang and returns status 124 when it had to stop one.
