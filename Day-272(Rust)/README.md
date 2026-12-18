# Returning Closures and Function Pointers

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | fn pointers | Passing named functions as values |
| 2 | impl Fn return | Returning a closure |
| 3 | Box<dyn Fn> | Storing different closures together |
| 4 | Function factories | Building configurable behaviour |

## Key Learnings

- Named functions can be passed as `fn` pointers.
- `impl Fn` returns one concrete closure type with no heap allocation.
- `Box<dyn Fn>` is needed when different closures are returned or stored together.
- Closures that capture state, like counters, act as lightweight objects.
