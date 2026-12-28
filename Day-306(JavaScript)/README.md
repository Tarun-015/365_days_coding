# Asynchronous JavaScript: Promises and async/await

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | The event loop | Why setTimeout(fn, 0) runs later |
| 2 | Promises | resolve, reject, then and catch |
| 3 | async / await | Writing asynchronous code that reads top to bottom |
| 4 | Running tasks together | Promise.all, allSettled, race and timeouts |

## How to run

Install [Node.js](https://nodejs.org) (version 18 or newer), then:

```bash
node eg1.js
```

## Key Learnings

- JavaScript runs one thing at a time; asynchronous callbacks wait in queues, and promise callbacks run before timers.
- A Promise represents a future value: `.then` handles success, `.catch` handles errors, `.finally` always runs.
- `async`/`await` makes asynchronous code read like normal code, and `try/catch` works with it.
- `await` in sequence is slow for independent tasks; `Promise.all` runs them together, `allSettled` keeps going after failures, and `race` builds timeouts.
