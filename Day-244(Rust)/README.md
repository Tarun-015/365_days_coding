# Option in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Option<T> | Some(value) or None instead of null |
| 2 | match on Option | Handling both cases |
| 3 | if let | Short form for one case |
| 4 | unwrap_or | Providing a default value |

## Key Learnings

- Rust has no null; `Option<T>` makes a missing value explicit.
- The compiler forces the `None` case to be handled.
- `if let` is useful when only one case matters.
- `map` and `unwrap_or` transform or default an Option without a full match.
