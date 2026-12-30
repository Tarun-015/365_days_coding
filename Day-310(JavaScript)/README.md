# Testing JavaScript with node:test

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | The built-in test runner | test(), assert and running node --test |
| 2 | describe / it and hooks | Grouping tests and fresh setup with beforeEach |
| 3 | Async tests and mocks | mock.fn, rejected promises and mock timers |
| 4 | Table-driven tests | Boundary cases, todo and skip |

`pricing.js` is the module under test; each `egN.test.js` file tests it in a different style.

## How to run

Install [Node.js](https://nodejs.org) (version 20 or newer), then, inside this folder:

```bash
node --test                        # runs every *.test.js file
node --test eg2.test.js            # one file
node --test --experimental-test-coverage   # with a coverage report
```

## Key Learnings

- Node has a test runner built in (`node:test`), so small projects need no extra packages.
- `assert.equal`, `deepEqual`, `throws` and `rejects` cover most checks; `beforeEach` gives every test fresh data.
- Mocks (`mock.fn`, `mock.timers`) replace slow or external dependencies, so tests are fast and repeatable.
- Table-driven tests make it cheap to cover boundary values (999 vs 998.99), which is where most bugs hide.
