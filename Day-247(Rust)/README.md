# Vectors in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Creating vectors | Vec::new() and vec![] |
| 2 | Adding and removing | push, pop, remove |
| 3 | Reading elements | Indexing vs get() |
| 4 | Iterating | for loops, iter, iter_mut |

## Key Learnings

- A vector is a growable list stored on the heap.
- Indexing panics when out of range; `get` returns an Option.
- `iter_mut` allows changing elements in place.
- Iterator methods like `filter`, `map` and `collect` replace manual loops.
