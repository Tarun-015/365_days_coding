# Conditionals and Loops

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | if / elif / else | Making decisions with [[ ]] |
| 2 | File and string tests | -f, -d, -z, ==, =~ |
| 3 | for and while loops | Iterating over lists, ranges and lines |
| 4 | case statements | Matching patterns cleanly |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- Use `[[ ... ]]` for tests in Bash; it is safer than `[ ... ]`.
- Numbers compare with `-eq -ne -lt -le -gt -ge`; strings with `==` and `!=`.
- `while IFS= read -r line` is the correct way to read input line by line.
- `case` is cleaner than long `if/elif` chains for pattern matching.
