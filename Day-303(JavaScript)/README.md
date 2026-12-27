# Control Flow, Strings and Error Handling

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Conditionals | if / else, switch and the ternary operator |
| 2 | Loops | for, for...of, for...in, while, break and continue |
| 3 | String methods | split, trim, includes, slice, replaceAll, padStart, regex |
| 4 | Errors | try / catch / finally, throw and custom error classes |

## How to run

Install [Node.js](https://nodejs.org) (version 18 or newer), then:

```bash
node eg1.js
```

## Key Learnings

- `switch` with grouped `case` labels is cleaner than long `if/else` chains for fixed values.
- `for...of` loops over values and `for...in` over object keys; don't use `for...in` on arrays.
- Strings are immutable: methods like `trim`, `slice` and `replaceAll` return new strings; regex `match` and `test` handle patterns.
- Throw specific errors (custom classes like `ValidationError`), catch the ones you expect, and re-throw the rest.
