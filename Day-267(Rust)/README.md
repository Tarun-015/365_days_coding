# Threads and Channels

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | thread::spawn | Running code in parallel |
| 2 | join | Waiting for threads to finish |
| 3 | move closures | Giving data to a thread |
| 4 | mpsc channels | Sending messages between threads |

## Key Learnings

- `thread::spawn` runs a closure on a new OS thread and returns a handle.
- `join` waits for a thread and returns its result.
- `move` gives the thread ownership, so no data is shared by accident.
- Channels pass ownership of messages between threads; the receiver loop ends when all senders are dropped.
