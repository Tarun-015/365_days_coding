# Mini Project: REST API with Node's http Module

A small REST API for a book catalogue built with only Node's built-in `http` module (no Express). It supports create, read, update and delete (CRUD), filtering, validation and proper HTTP status codes, and ships with a demo client and a test suite that make real HTTP requests.

## Features

- GET /books (with ?author= and ?maxPrice= filters), GET /books/:id
- POST /books, PUT /books/:id and DELETE /books/:id with JSON bodies
- Validates input and returns 400 with a clear error message
- Returns 404 for unknown books or routes and 405 for unsupported methods
- Limits request body size and handles invalid JSON
- Demo and tests start the server on a free port, call it with fetch(), then shut it down

## How to run

```bash
node mini_proj.js              # demo: start, call every endpoint, stop
node mini_proj.js test         # run the 8 tests
node mini_proj.js serve 3000   # run the API

# then, in another terminal:
curl http://127.0.0.1:3000/books
curl -X POST http://127.0.0.1:3000/books -H "Content-Type: application/json" \
     -d '{"title": "Deep Learning", "author": "Ian Goodfellow", "price": 1200, "year": 2016}'
```

## Functions Implemented

| Function | Responsibility |
|---|---|
| `createServer()` | Builds the HTTP server around an in-memory store |
| `route()` | Matches method and path to a handler |
| `readJson()` | Reads and parses the request body safely |
| `validateBook()` | Checks title, author, price and year |
| `send()` | Writes a JSON response with a status code |
| `runTests()` | Starts the server and checks every endpoint |

## Key Learnings

- An HTTP API is just a function from (method, path, body) to (status code, JSON).
- Status codes carry meaning: 200 OK, 201 Created, 204 No Content, 400 Bad Request, 404 Not Found, 405 Method Not Allowed.
- Listening on port 0 lets the operating system pick a free port, which makes tests reliable.
- Building on the raw `http` module first makes frameworks like Express easy to understand later.
