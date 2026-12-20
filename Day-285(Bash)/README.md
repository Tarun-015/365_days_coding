# Writing Robust Scripts

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | set -euo pipefail | Stopping on errors and unset variables |
| 2 | Exit codes | $? and returning meaningful status |
| 3 | trap | Cleaning up on exit or error |
| 4 | Defensive checks | Validating input and required commands |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- Start serious scripts with `set -euo pipefail` so errors do not pass silently.
- Every command has an exit code; 0 means success, anything else is failure.
- `trap cleanup EXIT` guarantees temporary files are removed, even after an error.
- Write errors to stderr (`>&2`), check inputs early, and exit with a non-zero code on failure.
