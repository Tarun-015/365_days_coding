# Regular Expressions in Bash

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | grep -E | Extended regular expressions |
| 2 | Character classes and anchors | [0-9], [[:alpha:]], ^ and $ |
| 3 | [[ =~ ]] and BASH_REMATCH | Matching and capturing inside Bash |
| 4 | Extracting with grep -o | Pulling out only the matching parts |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- `grep -E` enables extended regex: `+`, `?`, `{n,m}`, `|` and groups without backslashes.
- Anchors (`^`, `$`) and classes (`[0-9]`, `[[:alpha:]]`) make patterns precise.
- `[[ $s =~ $re ]]` matches inside Bash; capture groups land in `BASH_REMATCH`. Keep the pattern in a variable to avoid quoting problems.
- `grep -o` prints only the matched text, which is ideal for extracting emails, IDs or URLs.
