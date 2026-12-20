# Arrays and Associative Arrays

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Indexed arrays | Lists of values |
| 2 | Looping and slicing | ${arr[@]}, ${#arr[@]}, ${arr[@]:1:2} |
| 3 | Associative arrays | Key-value maps with declare -A |
| 4 | mapfile | Reading lines into an array |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- Indexed arrays use `arr=(a b c)` and `"${arr[@]}"` to expand every element safely.
- `${#arr[@]}` is the length; `arr+=(x)` appends.
- `declare -A` creates an associative array (a map) in Bash 4+.
- `mapfile -t arr < <(command)` reads command output into an array line by line.
