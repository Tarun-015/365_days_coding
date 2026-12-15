# Closures in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Closure syntax | Anonymous functions with |x| |
| 2 | Capturing variables | Using values from the environment |
| 3 | move closures | Taking ownership of captured values |
| 4 | Fn, FnMut, FnOnce | Passing closures to functions |

## Key Learnings

- Closures are anonymous functions that can capture their environment.
- Rust picks the least restrictive capture: borrow, mutable borrow or move.
- `move` forces ownership, which is needed when a closure outlives its scope, as with threads.
- `Fn`, `FnMut` and `FnOnce` describe how a closure uses what it captured.
