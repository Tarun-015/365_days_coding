# Redirection, Pipes and Process Substitution

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | stdout and stderr | File descriptors 1 and 2 |
| 2 | Redirection | > >> 2> 2>&1 and /dev/null |
| 3 | tee | Saving output while still seeing it |
| 4 | Process substitution | <(cmd) to treat output as a file |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- Every process has stdin (0), stdout (1) and stderr (2); errors belong on stderr.
- `>` overwrites, `>>` appends, `2>&1` merges stderr into stdout, and `/dev/null` discards.
- `tee` writes to a file and the screen at the same time, which is handy for logs.
- `<(cmd)` lets tools that expect files (`diff`, `comm`) read command output; `done < <(cmd)` keeps loop variables in the current shell.
