# Mini Project: 365-Day Challenge Progress Tracker

Day 300 milestone. A Bash tool that scans this repository's Day-N folders and reports progress toward 365 days: completion, a progress bar, missing or duplicate day numbers, the languages used in each stretch, and the longest streak of language-tagged days.

## Features

- Finds every Day-N folder and reads the topic from its name.
- Calculates days completed, days remaining and percentage, with a text progress bar.
- Detects missing day numbers and duplicate folders.
- Groups consecutive days by topic into a timeline (e.g. Rust 224-278).
- Counts the file types used across the whole challenge.
- Outputs plain text or JSON (-j).

## How to run

```bash
bash mini_proj.sh                # scan this repository
bash mini_proj.sh -j             # JSON summary
bash mini_proj.sh ~/other-repo   # scan another folder of Day-N folders
```

## Functions Implemented

| Function | Responsibility |
|---|---|
| `scan()` | Lists day numbers and topics from folder names |
| `progress_bar()` | Draws the bar for a given percentage |
| `find_gaps()` | Missing and duplicate day numbers |
| `timeline()` | Groups consecutive days that share a topic |
| `file_types()` | Counts files by extension |
| `main()` | Parses options and prints the report |

## Key Learnings

- Folder names are data: a regex turns `Day-224(Rust)` into a number and a topic.
- `comm` and `seq` find missing numbers in a sequence in one line.
- `awk` can group consecutive rows (run-length grouping) in a single pass.
- A small tool pointed at your own repo is a good way to check your own records.
