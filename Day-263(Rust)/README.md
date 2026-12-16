# Trait Objects and Dynamic Dispatch

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | dyn Trait | Values of different types behind one trait |
| 2 | Vec<Box<dyn Trait>> | Storing mixed types together |
| 3 | Static vs dynamic dispatch | impl Trait vs dyn Trait |
| 4 | Returning trait objects | Choosing a type at runtime |

## Key Learnings

- `dyn Trait` lets one variable or collection hold different concrete types.
- Trait objects live behind a pointer such as `Box`, `&` or `Rc`.
- `impl Trait` is resolved at compile time; `dyn Trait` uses a vtable at runtime.
- Use trait objects when the concrete type is only known at runtime.
