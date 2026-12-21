# Scheduling, Dates and Lock Files

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Cron syntax | Reading and writing crontab schedules |
| 2 | Date arithmetic | Computing dates with GNU date |
| 3 | Lock files with flock | Stopping two copies running at once |
| 4 | Idempotent scripts | Safe to run more than once |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- A crontab line has five time fields (minute, hour, day, month, weekday) followed by the command.
- GNU `date -d` does date arithmetic; `+%s` gives seconds since 1970 for differences.
- `flock -n` stops a second copy of a scheduled job running while the first is still busy.
- Idempotent scripts (`mkdir -p`, "add the line only if missing") are safe to run repeatedly, which matters for cron.
