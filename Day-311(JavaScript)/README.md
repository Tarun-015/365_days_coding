# Iterators, Generators and Streams

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | The iteration protocol | Symbol.iterator, next() and making your own objects work with for...of |
| 2 | Generators | function*, yield, lazy sequences and infinite streams |
| 3 | Async iteration | async generators, for await...of and paginated APIs |
| 4 | Node streams | Reading large files line by line with readline and stream pipelines |

## How to run

Install [Node.js](https://nodejs.org) (version 18 or newer), then:

```bash
node eg1.js
```

## Key Learnings

- Anything with [Symbol.iterator]() works with for...of, spread and destructuring
- Generators are lazy: they compute values only when asked, so infinite sequences are fine
- Small generator helpers (take, filter, map) compose into pipelines without building arrays
- Async generators and for await...of fit paginated APIs; break stops further requests
- readline over a read stream processes huge files line by line with flat memory
- Respect backpressure: when write() returns false, wait for 'drain'
- stream/promises pipeline() connects streams and handles errors and cleanup
