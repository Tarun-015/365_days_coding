# Slices in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | String slices | Borrowing part of a String with &str |
| 2 | Range syntax | [a..b], [..b], [a..] |
| 3 | Array slices | &[T] views into arrays |
| 4 | Slices in functions | Writing functions that accept &str and &[T] |

## Key Learnings

- A slice is a reference to a contiguous part of a collection.
- Slices do not own data, so they follow borrowing rules.
- `&str` is a string slice; prefer it over `&String` in function parameters.
- Slicing out of bounds causes a panic at runtime.
