# Methods and impl Blocks

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | impl blocks | Attaching behaviour to a struct |
| 2 | &self methods | Reading data |
| 3 | &mut self methods | Modifying data |
| 4 | Associated functions | Constructors like new() |

## Key Learnings

- Methods are functions defined inside an `impl` block.
- The first parameter `self` decides whether the method reads, mutates or consumes the value.
- Associated functions have no `self` and are called with `Type::name()`.
- A struct can have multiple `impl` blocks.
