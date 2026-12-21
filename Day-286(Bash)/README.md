# Mini Project: Automated Backup Script

A Bash backup tool that archives a folder into timestamped .tar.gz files, verifies each archive, keeps only the newest N backups and logs every run.

## Features

- Creates timestamped compressed archives with tar.
- Verifies each archive after writing it.
- Rotates old backups, keeping only the newest N.
- Supports a dry-run mode that shows what would happen.
- Logs every action with a timestamp.
- Runs a self-contained demo when called with --demo.

## How to run

```bash
bash mini_proj.sh                              # no arguments: self-contained demo
bash mini_proj.sh -k 5 ~/projects ~/backups     # keep the newest 5 backups
bash mini_proj.sh -n ~/projects ~/backups       # dry run
```

## Functions Implemented

| Function | Responsibility |
|---|---|
| `log()` | Writes timestamped messages to the screen and a log file |
| `make_backup()` | Creates and verifies one archive |
| `rotate()` | Deletes all but the newest N archives |
| `demo()` | Builds sample folders and runs several backups |
| `main()` | Parses options and runs the backup |

## Key Learnings

- `tar -czf` packs and compresses a folder in one step; `tar -tzf` verifies it.
- Fixed-width timestamps in file names (`date +%Y%m%d_%H%M%S_%N`) make name order match creation order, which rotation depends on.
- Sorting by name and deleting from the old end is a simple rotation policy.
- A dry-run flag makes destructive scripts safe to test.
