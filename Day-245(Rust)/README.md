# Result and Error Handling

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Result<T, E> | Ok(value) or Err(error) |
| 2 | match on Result | Handling success and failure |
| 3 | The ? operator | Passing errors to the caller |
| 4 | Custom errors | Your own error enum |

## Key Learnings

- `Result` is used for operations that can fail.
- `?` returns the error early and keeps code flat.
- Custom error enums make failure cases explicit.
- `unwrap` panics on error, so it is avoided in real programs.
