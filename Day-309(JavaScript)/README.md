# Working with Data: Map, Set, Grouping and Dates

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Map | Key-value storage with any key type and a reliable size |
| 2 | Set | Unique values, de-duplication and set operations |
| 3 | Grouping and aggregation | Object.groupBy, Map.groupBy and reduce |
| 4 | Dates | Date, ISO strings, date arithmetic and Intl formatting |

## How to run

Install [Node.js](https://nodejs.org) (version 18 or newer), then:

```bash
node eg1.js
```

## Key Learnings

- `Map` is the right tool for key-value data that changes often: any key type, insertion order and a `size`.
- `Set` keeps unique values, which makes de-duplication and set operations one-liners.
- `Object.groupBy` (Node 21+) groups arrays; `reduce` with `??=` groups and aggregates anywhere.
- Dates are tricky: months are 0-based, invalid dates roll over instead of failing, and `Intl` handles time zones and currency formatting.
