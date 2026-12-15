# Smart Pointers: Box and Rc

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Box<T> | Storing data on the heap |
| 2 | Recursive types | Building a linked list with Box |
| 3 | Rc<T> | Shared ownership with reference counting |
| 4 | RefCell<T> | Interior mutability checked at runtime |

## Key Learnings

- `Box<T>` puts a value on the heap and has a known size, which makes recursive types possible.
- `Rc<T>` allows several owners of the same data in a single thread.
- `Rc::strong_count` shows how many owners exist; the data is freed when it reaches zero.
- `RefCell<T>` moves borrow checking to runtime so shared data can be changed.
