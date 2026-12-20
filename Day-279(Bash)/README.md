# Bash Basics: Variables, Quoting and Input

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Shebang and running scripts | #!/usr/bin/env bash, chmod +x |
| 2 | Variables | Assigning and using values |
| 3 | Quoting | Single vs double quotes and why quoting matters |
| 4 | Command substitution and arithmetic | $(...) and $(( ... )) |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- Always start scripts with `#!/usr/bin/env bash`.
- No spaces around `=` when assigning: `name="Tarun"`.
- Quote variables (`"$var"`) to avoid word splitting on spaces.
- `$(...)` captures command output; `$(( ... ))` does integer arithmetic; `${var:-default}` gives defaults.
