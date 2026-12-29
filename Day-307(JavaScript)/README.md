# Node.js Modules and Core APIs

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | CommonJS modules | require and module.exports |
| 2 | ES modules | import / export in .mjs files |
| 3 | File system and paths | fs/promises, path and os |
| 4 | Events and the process | EventEmitter, process.argv, env and exit codes |

## How to run

Install [Node.js](https://nodejs.org) (version 18 or newer), then:

```bash
node eg1.js
node eg2.mjs   # ES module example
```

## Key Learnings

- `require`/`module.exports` (CommonJS) and `import`/`export` (ES modules, `.mjs`) split code into reusable files.
- Built-in modules like `node:fs/promises`, `node:path` and `node:os` handle files and paths portably across operating systems.
- `path.join` and `path.parse` build and split paths safely instead of gluing strings.
- `EventEmitter` lets objects announce events that others listen to; `process` exposes arguments, environment variables and exit codes.
