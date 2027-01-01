# Calling HTTP APIs with fetch

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | fetch basics | GET requests, status codes, headers and parsing JSON |
| 2 | Sending data | POST with a JSON body and handling 4xx validation errors |
| 3 | Timeouts and cancellation | AbortController and AbortSignal.timeout |
| 4 | Resilient clients | Retries with exponential backoff, pagination and concurrency limits |

## How to run

Install [Node.js](https://nodejs.org) version 20 or newer (`fetch` needs 18+, `AbortSignal.any` needs 20.3+). Each example starts its own local test API from `server.js`, so no internet connection is needed:

```bash
node eg1.js
node eg4.js
```

## Key Learnings

- fetch resolves on any HTTP response: check res.ok yourself, or 404s and 500s slip through
- Send JSON with a Content-Type header and JSON.stringify, and build query strings with URL and URLSearchParams
- Always set a timeout: AbortSignal.timeout, AbortController and AbortSignal.any
- Retry only errors that can go away (network failures, timeouts, 429, 5xx), with exponential backoff and jitter
- Async generators make paginated APIs look like a simple loop
- Limit concurrency so you don't overload the server or hit rate limits
