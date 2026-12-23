# Automating Git with Bash

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Git from scripts | Creating repos and commits non-interactively |
| 2 | Repository statistics | Commits per day, author and file type |
| 3 | Git hooks | A pre-commit hook that blocks bad commits |
| 4 | Safe automation | Checking for a clean tree before acting |

## How to run

```bash
bash eg1.sh
```

## Key Learnings

- Git is fully scriptable: set `user.name`/`user.email` in the repo, then `add` and `commit` non-interactively.
- `git log --format` plus `sort | uniq -c` turns history into statistics.
- Hooks in `.git/hooks/` run automatically; a `pre-commit` hook can block secrets or huge files.
- Check `git status --porcelain` before automated actions so a script never tags or pushes half-finished work.
