# Mini Project: Command-Line Task Manager

A to-do manager for the terminal with subcommands (add, list, done, delete, stats) that stores tasks in a plain tab-separated file.

## Features

- Adds tasks with a priority (high, medium, low) and an optional due date.
- Lists pending tasks sorted by priority and due date, and flags overdue ones.
- Marks tasks done and deletes tasks by ID.
- Shows statistics: totals, completion rate and tasks per priority.
- Stores data in a simple TSV file (TODO_FILE, default ~/.todo.tsv).
- Runs a self-contained demo when called with no arguments.

## How to run

```bash
bash mini_proj.sh                                   # demo
bash mini_proj.sh add "Finish report" -p high -d 2026-12-31
bash mini_proj.sh list
bash mini_proj.sh done 1
bash mini_proj.sh stats
TODO_FILE=work.tsv bash mini_proj.sh list           # use a different task file
```

## Functions Implemented

| Function | Responsibility |
|---|---|
| `cmd_add()` | Validates input and appends a task |
| `cmd_list()` | Sorts and prints pending (or all) tasks |
| `cmd_done() / cmd_delete()` | Updates or removes a task by ID |
| `cmd_stats()` | Summary counts with awk |
| `next_id()` | Finds the next free task ID |
| `main()` | Dispatches subcommands |

## Key Learnings

- Subcommands (`todo.sh add ...`) make one script feel like a real CLI tool.
- A tab-separated file is easy to read, edit and process with `awk` and `sort`.
- Rewriting through a temp file and `mv` keeps the data file safe if something fails mid-write.
- Validating dates with `date -d` catches typos before they reach the data.
