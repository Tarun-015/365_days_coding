# Mini Project: Task Manager

A command-line task manager that combines modules, iterators, closures and smart pointers.

## Features

- Adds tasks with a priority level.
- Marks tasks as done.
- Lists pending tasks sorted by priority.
- Filters tasks with closures.
- Shares one task list between two users with Rc and RefCell.

## Functions Implemented

| Function | Responsibility |
|---|---|
| `TaskList::add()` | Adds a new task and returns its id |
| `TaskList::complete()` | Marks a task as done or returns an error |
| `TaskList::pending()` | Returns pending tasks sorted by priority |
| `TaskList::filter()` | Returns tasks that match a closure |
| `summary()` | Prints counts using iterators |

## Key Learnings

- Modules separate the data model from the program logic.
- Iterators and closures replace manual loops for sorting and filtering.
- `Rc<RefCell<T>>` gives several owners write access to the same list.
- `Result` reports invalid task ids without crashing.
