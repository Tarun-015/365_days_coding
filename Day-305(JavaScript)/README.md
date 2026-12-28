# Classes and Object-Oriented JavaScript

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Classes | constructor, methods and this |
| 2 | Getters, setters and static | Computed properties and class-level helpers |
| 3 | Inheritance | extends, super and method overriding |
| 4 | Private fields | #fields for real encapsulation |

## How to run

Install [Node.js](https://nodejs.org) (version 18 or newer), then:

```bash
node eg1.js
```

## Key Learnings

- A `class` bundles data (set in the `constructor`) with methods that use `this`.
- Getters and setters look like properties but run code; `static` members belong to the class, not to instances.
- `extends` and `super` let subclasses reuse and override behaviour, so different shapes can share one `describe()`.
- `#private` fields and methods are truly hidden, which protects rules like "balance never goes negative".
