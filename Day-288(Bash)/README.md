# Option Parsing with getopts and Here-Documents

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | getopts | Parsing -a -b value style options |
| 2 | Option errors | Handling missing values and unknown flags |
| 3 | Here-documents | Multi-line text with <<EOF |
| 4 | Here-strings | Feeding a string to a command with <<< |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- `getopts ":vn:o:"` parses short options; a colon after a letter means it takes a value.
- A leading colon lets the script handle errors itself (`:` for a missing value, `?` for an unknown option).
- `shift $((OPTIND - 1))` removes parsed options, leaving the positional arguments.
- Here-documents generate multi-line text and files; quote the delimiter (`<<'EOF'`) to stop expansion.
