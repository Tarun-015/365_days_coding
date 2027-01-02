# Events and EventEmitter

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | EventEmitter basics | on, once, off, emit, listener order and arguments |
| 2 | Errors and memory | The special 'error' event and the max-listeners leak warning |
| 3 | Async events | events.once, events.on, and how emit stays synchronous |
| 4 | Designing with events | An observable store, a typed event bus and when not to use events |

## How to run

Install [Node.js](https://nodejs.org) (version 18 or newer), then:

```bash
node eg1.js
```

## Key Learnings

- EventEmitter listeners run synchronously, in the order they were added, inside emit()
- once() listeners remove themselves; off() needs the same function reference
- An 'error' event with no listener throws, so always handle 'error' on emitters you own
- A listener that throws stops the rest: keep listeners small and catch inside them
- The max-listeners warning usually means a leak: listeners added per request and never removed
- events.once and events.on bridge events to promises and async iteration
- Events decouple code, but overusing them hides control flow: prefer direct calls when there is one caller
