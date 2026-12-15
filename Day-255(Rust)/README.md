# Iterators in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | The Iterator trait | next() and lazy evaluation |
| 2 | Adapters | map, filter, enumerate, zip |
| 3 | Consumers | sum, count, collect, fold |
| 4 | Custom iterators | Implementing Iterator for a struct |

## Key Learnings

- Iterators are lazy: adapters do nothing until a consumer runs them.
- `iter()` borrows, `iter_mut()` borrows mutably and `into_iter()` takes ownership.
- Chaining adapters is as fast as a hand-written loop (zero-cost abstraction).
- Any struct can become an iterator by implementing `next()`.
