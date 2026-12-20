# Text Processing: grep, sed, awk, cut, sort and uniq

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | grep | Finding lines that match a pattern |
| 2 | cut and sort | Selecting columns and ordering rows |
| 3 | sed | Search-and-replace in streams |
| 4 | awk | Column maths and grouped summaries |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- `grep` filters lines (`-i` ignore case, `-v` invert, `-c` count, `-n` line numbers).
- `cut`, `sort` and `uniq -c` together answer most "how many per group" questions.
- `sed` edits text in a stream: substitute, delete and transform lines.
- `awk` splits lines into fields and can sum, group and format in one pass.
