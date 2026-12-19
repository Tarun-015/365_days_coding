# Strings and UTF-8 in Depth

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | String vs &str | Owned vs borrowed text |
| 2 | Bytes vs chars | Why s.len() is not the character count |
| 3 | Safe slicing | char_indices and is_char_boundary |
| 4 | Text processing | Building, replacing and formatting strings |

## Key Learnings

- `String` owns its text; `&str` borrows a view of it.
- Rust strings are UTF-8, so `len()` counts bytes, not characters.
- Slicing in the middle of a multi-byte character panics; `char_indices` and `get` slice safely.
- Iterator methods like `split`, `map` and `collect` handle most text cleaning.
