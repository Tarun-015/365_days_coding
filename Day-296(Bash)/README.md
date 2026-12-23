# Debugging Bash Scripts

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | bash -n and shellcheck | Catching errors before running |
| 2 | set -x and PS4 | Tracing each command with line numbers |
| 3 | trap ERR | Reporting where a script failed |
| 4 | Debug flags | Turning tracing on only when needed |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- `bash -n` checks syntax without running; `shellcheck` finds bugs like unquoted variables.
- `set -x` prints each command before running it; a custom `PS4` adds line numbers and function names.
- `trap '...' ERR` with `set -E` reports the failing line and command, but Bash does not fire it for commands inside `if`, `while`, `&&` or `||` conditions.
- An environment flag like `DEBUG=1` turns tracing on only when you need it.
