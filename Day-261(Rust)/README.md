# File I/O in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Writing files | fs::write and File::create |
| 2 | Reading files | fs::read_to_string |
| 3 | Buffered reading | BufReader and lines() |
| 4 | Appending | OpenOptions for append mode |

## Key Learnings

- `fs::write` and `fs::read_to_string` handle simple whole-file work.
- `BufReader` reads large files line by line without loading everything into memory.
- `OpenOptions` controls append, create and truncate behaviour.
- Every I/O call returns a `Result`, so missing files and permission errors must be handled.
