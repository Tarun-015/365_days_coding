# Operator Overloading and Derive

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Derivable traits | Debug, Clone, PartialEq, PartialOrd, Default |
| 2 | Add and Sub | Overloading + and - |
| 3 | Mul with scalars | Implementing ops between different types |
| 4 | Ordering | Sorting custom structs with Ord |

## Key Learnings

- `#[derive]` generates common trait implementations automatically.
- Operators like `+` and `*` are traits in `std::ops`, so custom types can support them.
- The right-hand side of an operator can be a different type, such as `Money * i64`.
- Derived `Ord` compares fields in order, which gives natural sorting for structs like versions.
