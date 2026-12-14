# Structs in Rust

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Defining structs | Grouping related data |
| 2 | Instantiation | Creating struct values |
| 3 | Field init shorthand | Shorter syntax when names match |
| 4 | Struct update syntax | Building from an existing instance |
| 5 | Tuple structs | Named tuples like Point(x, y) |

## Key Learnings

- Structs group related values under one named type.
- Each field has its own type and is accessed with dot notation.
- `#[derive(Debug)]` lets a struct be printed with `{:?}`.
- Struct update syntax moves non-Copy fields from the source instance.
