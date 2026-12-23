# Advanced Parameter Expansion

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Defaults and errors | ${var:-x}, ${var:=x}, ${var:?msg}, ${var:+x} |
| 2 | Trimming patterns | ${var#..}, ${var##..}, ${var%..}, ${var%%..} |
| 3 | Search and replace | ${var/old/new}, ${var//old/new} |
| 4 | Case and indirection | ${var^^}, ${var,,}, ${!name} |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- `${var:-x}` gives a default, `${var:=x}` also assigns it, `${var:?msg}` stops with an error, `${var:+x}` substitutes only when set.
- `#` and `%` remove the shortest match from the start or end; `##` and `%%` remove the longest.
- `${var//old/new}` replaces every match, which is handy for renaming files without `sed`.
- `${!name}` reads the variable whose name is stored in `name`.
