# Finding Files: find and xargs

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | find basics | Searching by name, type and depth |
| 2 | Filtering | By size, modification time and permissions |
| 3 | Acting on results | -exec and -delete |
| 4 | xargs safely | -print0 / -0 for names with spaces |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- `find PATH -name PATTERN -type f` is the starting point for almost every file search.
- `-size`, `-mtime` and `-empty` filter by size, age and content.
- `-exec cmd {} +` runs a command on many files at once; `-delete` removes matches (test without it first).
- Always pair `find -print0` with `xargs -0` so file names with spaces work.
