# Shared State: Arc and Mutex

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Arc<T> | Thread-safe reference counting |
| 2 | Mutex<T> | One thread at a time |
| 3 | Arc<Mutex<T>> | Shared, mutable state across threads |
| 4 | RwLock<T> | Many readers or one writer |

## Key Learnings

- `Rc` is not thread-safe; `Arc` is its atomic, thread-safe version.
- A `Mutex` guarantees only one thread changes the data at a time.
- The lock is released when the guard goes out of scope.
- `RwLock` allows many simultaneous readers, which suits read-heavy data like caches.
