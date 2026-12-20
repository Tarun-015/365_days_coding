# Functions and Script Arguments

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Defining functions | Reusable blocks of code |
| 2 | Arguments | $1, $2, $@ and $# |
| 3 | Return values | Exit status vs printed output |
| 4 | local variables | Keeping variables inside functions |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- Functions take arguments the same way scripts do: `$1`, `$2`, `$@`, `$#`.
- Always loop over `"$@"` (quoted) so arguments with spaces stay intact.
- Functions return data by printing it (`result=$(fn)`) and success or failure through their exit status.
- Use `local` inside functions so they do not overwrite outer variables by accident.
