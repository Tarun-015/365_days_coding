# Lifetimes in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Why lifetimes | Preventing dangling references |
| 2 | Lifetime annotations | 'a in function signatures |
| 3 | Lifetimes in structs | Structs that hold references |
| 4 | Elision rules | When Rust infers lifetimes |

## Key Learnings

- Lifetimes describe how long references are valid; they do not change how long data lives.
- `'a` links the lifetime of the output to the inputs.
- A struct holding a reference needs a lifetime parameter.
- Elision rules let Rust infer lifetimes in most simple functions.
