# Command-Line Arguments and Environment

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | env::args | Reading command-line arguments |
| 2 | Parsing into a config | Turning arguments into a struct |
| 3 | Environment variables | env::var with defaults |
| 4 | Exit codes | process::exit and errors to stderr |

## Key Learnings

- `env::args()` gives the program name first, then each argument as a `String`.
- Parsing arguments into a `Config` struct keeps `main` small and testable.
- `env::var` returns a `Result`, so missing variables need a default.
- Errors go to stderr with `eprintln!`, and a non-zero exit code tells scripts the run failed.
