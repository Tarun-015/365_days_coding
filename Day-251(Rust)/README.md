# Generics in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Generic functions | One function for many types |
| 2 | Trait bounds | Restricting generic types |
| 3 | Generic structs | Structs that hold any type |
| 4 | Generic impl blocks | Methods on generic structs |

## Key Learnings

- Generics remove duplicate code for different types.
- Trait bounds say what a generic type must be able to do.
- `where` clauses keep long bounds readable.
- Rust compiles generics into type-specific code (monomorphization), so there is no runtime cost.
