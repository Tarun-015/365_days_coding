// A regex describes a pattern; test() asks "does it match anywhere?"
const hasDigit = /\d/;
console.log("'abc1' has a digit:", hasDigit.test("abc1"), "| 'abc':", hasDigit.test("abc"));

// Anchors ^ and $ make the whole string match, not just part of it
const pin = /^\d{6}$/;                                   // Indian PIN code: exactly 6 digits
for (const s of ["110001", "11000", "1100012", "11O001"]) console.log(`  PIN ${s.padEnd(8)} ${pin.test(s)}`);

// Character classes and quantifiers
const examples = [
    [/colou?r/, "color and colour", "? = optional"],
    [/\b\w+ing\b/g, "coding and testing while eating", "\\b word boundary, + one or more, g = all"],
    [/[aeiou]{2,}/gi, "Queue cooperative BOOK", "{2,} two or more, i = ignore case"],
    [/\s+/g, "too    many   spaces", "\\s whitespace"],
];
for (const [re, text, note] of examples) console.log(`${String(re).padEnd(16)} ${JSON.stringify(text.match(re))}  (${note})`);

// split and replace accept regexes
console.log("Split on commas or semicolons:", "a, b;c ;  d".split(/\s*[,;]\s*/));
console.log("Collapse spaces:", JSON.stringify("too    many   spaces".replace(/\s+/g, " ")));

// search() returns the index of the first match, or -1
console.log("First digit at index:", "order-A17".search(/\d/));
