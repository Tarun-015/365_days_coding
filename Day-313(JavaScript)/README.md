# Regular Expressions in JavaScript

| No. | Topic | What you'll learn |
|---|---|---|
| 1 | Regex basics | Literals, character classes, quantifiers, anchors and flags |
| 2 | Groups and captures | Capture groups, named groups, matchAll and replace with functions |
| 3 | Validation and extraction | Validating input and pulling structured data out of text |
| 4 | Pitfalls | Greedy vs lazy, the lastIndex trap, escaping user input and catastrophic backtracking |

## How to run

Install [Node.js](https://nodejs.org) (version 18 or newer), then:

```bash
node eg1.js
```

## Key Learnings

- Anchor validation patterns with ^ and $, or they match any substring
- Named groups and matchAll make extraction code readable and robust
- replace() accepts $<name> references and callback functions
- Lookaheads express several conditions at once, such as password rules
- A regex with the g flag keeps lastIndex between calls, so don't use it for repeated test() checks
- Escape user input before putting it in new RegExp()
- Nested quantifiers like (a+)+ can backtrack exponentially: a denial-of-service risk (ReDoS)
