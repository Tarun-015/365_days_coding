# JavaScript Basics: Variables, Types and Operators

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | let, const and var | Declaring variables and block scope |
| 2 | Primitive types | string, number, boolean, null, undefined, bigint |
| 3 | Template literals | Building strings with ${...} |
| 4 | == vs === | Equality, type coercion and its pitfalls |

## How to run

Install [Node.js](https://nodejs.org) (version 18 or newer), then:

```bash
node eg1.js
```

## Key Learnings

- Use `const` by default, `let` when the value must change, and avoid `var`.
- `typeof` reveals a value's type; `typeof null` is "object" for historical reasons, so check arrays with `Array.isArray`.
- Template literals (`` `${x}` ``) are the clean way to build strings.
- Always use `===`; `==` coerces types and gives surprising results. Use `??` for defaults when 0 or "" are valid values.
