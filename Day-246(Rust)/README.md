# Mini Project: Library Management System

A command-line program that manages books using structs, enums, Option and Result.

## Features

- Stores books with an availability status.
- Searches books by ID and returns Option.
- Issues and returns books with Result-based errors.
- Lists all books with their status.

## Functions Implemented

| Function | Responsibility |
|---|---|
| `Library::new()` | Creates an empty library |
| `add_book()` | Adds a book |
| `find_book()` | Finds a book by ID |
| `issue_book()` | Issues a book or returns an error |
| `return_book()` | Returns an issued book |
| `list_books()` | Prints all books |

## Key Learnings

- Enums model the state of each book.
- `Option` handles books that may not exist.
- `Result` with a custom error enum reports why an action failed.
- Structs and methods keep the library logic organised.
