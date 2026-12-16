# Unit Testing in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | #[test] functions | Writing tests next to the code |
| 2 | assert! macros | assert!, assert_eq!, assert_ne! |
| 3 | #[should_panic] | Testing that code fails correctly |
| 4 | Testing Result | Tests that return Result |

## Key Learnings

- Tests live in a `#[cfg(test)]` module and only compile when testing.
- `assert_eq!` shows both values when a test fails, which makes debugging faster.
- `#[should_panic]` checks that invalid input fails loudly.
- Tests can return `Result`, so `?` works inside them. With Cargo, run them all with `cargo test`.
