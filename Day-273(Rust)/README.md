# Declarative Macros (macro_rules!)

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Basic macros | Pattern -> code expansion |
| 2 | Fragment specifiers | expr, ident, ty and more |
| 3 | Repetition | $( ... ),* for any number of arguments |
| 4 | Generating code | Creating functions and structs |

## Key Learnings

- Macros match patterns of code and expand into new code at compile time.
- Fragment specifiers (`expr`, `ident`, `ty`) control what each argument can be.
- `$( ... ),*` handles any number of arguments, which is how `vec!` works.
- Prefer functions and generics; reach for macros when you need variable arguments or generated code.
