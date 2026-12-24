# Processing JSON with jq

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Reading fields | ., .key, .[0], .[] |
| 2 | Filtering and selecting | select(), map(), comparisons |
| 3 | Reshaping | Building new objects and arrays |
| 4 | JSON to CSV and back | @csv, @tsv and safe JSON creation |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- `jq '.key'` reads fields; `-r` prints raw strings without quotes.
- `.[] | select(...)` filters arrays; `map()` and `group_by()` reshape them.
- `@csv` and `@tsv` convert JSON to formats that `awk`, `cut` and spreadsheets understand.
- Build JSON with `jq -n --arg` instead of string concatenation, so quotes and special characters stay valid.
