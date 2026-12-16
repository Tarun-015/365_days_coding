# Custom Errors and the From Trait

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Box<dyn Error> | Returning any error type |
| 2 | Custom error enums | Describing every failure case |
| 3 | Display and Error | Making errors readable |
| 4 | From and ? | Converting errors automatically |

## Key Learnings

- `Box<dyn Error>` is a quick way to return any error from a function.
- A custom error enum documents every way a function can fail.
- Implementing `Display` and `Error` makes custom errors work with standard tools.
- `impl From<E>` lets `?` convert errors automatically.
