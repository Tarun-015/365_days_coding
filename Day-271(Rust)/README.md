# Associated Types and Generic Traits

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Associated types | A type chosen by each implementation |
| 2 | Generic traits | Traits with type parameters |
| 3 | Default type parameters | Rhs = Self in std::ops |
| 4 | Supertraits | Traits that require other traits |

## Key Learnings

- An associated type fixes one output type per implementation, as `Iterator::Item` does.
- A generic trait like `Convert<T>` can be implemented many times for one type.
- Operator traits use a default type parameter (`Rhs = Self`) that can be overridden.
- A supertrait (`trait Describe: Display`) lets default methods rely on another trait.
