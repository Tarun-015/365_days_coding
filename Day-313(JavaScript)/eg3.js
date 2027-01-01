// Validation: anchor the whole pattern and keep it readable
const rules = {
    // Simple practical check; full RFC 5322 email validation is not worth doing with a regex
    email: /^[^\s@]+@[^\s@]+\.[a-z]{2,}$/i,
    mobileIN: /^(?:\+91[- ]?)?[6-9]\d{9}$/,
    // At least 8 characters, one lowercase, one uppercase and one digit (lookaheads)
    password: /^(?=.*[a-z])(?=.*[A-Z])(?=.*\d).{8,}$/,
    gstin: /^\d{2}[A-Z]{5}\d{4}[A-Z][1-9A-Z]Z[0-9A-Z]$/,
};

const inputs = {
    email: ["tarun@example.com", "tarun@example", "a b@x.io"],
    mobileIN: ["9876543210", "+91 9876543210", "5876543210", "98765"],
    password: ["Secret123", "secret123", "Sh0rt"],
    gstin: ["27AAPFU0939F1ZV", "27AAPFU0939F1V"],
};
for (const [rule, values] of Object.entries(inputs)) {
    console.log(`${rule}:`);
    for (const v of values) console.log(`  ${v.padEnd(18)} ${rules[rule].test(v) ? "valid" : "invalid"}`);
}

// Extraction: turn semi-structured text into records
const receipt = `
  Milk 2 x 28.00
  Bread 1 x 45.50
  Eggs (12) 1 x 84.00
  Discount -10.00
`;
const itemRe = /^\s*(?<name>.+?)\s+(?<qty>\d+)\s*x\s*(?<price>\d+\.\d{2})\s*$/gm;   // m: ^ and $ per line
const items = [...receipt.matchAll(itemRe)].map(({ groups: g }) => ({ name: g.name, qty: +g.qty, price: +g.price }));
console.table(items);
console.log("Total:", items.reduce((s, i) => s + i.qty * i.price, 0).toFixed(2), "(the discount line does not match and is skipped)");
