// Table-driven tests: one test body, many cases
const { describe, it } = require("node:test");
const assert = require("node:assert/strict");
const { shipping, applyDiscount } = require("./pricing");

describe("shipping boundaries", () => {
    const cases = [
        [0, 49],
        [998.99, 49],
        [999, 0],          // the boundary itself
        [5000, 0],
    ];
    for (const [amount, expected] of cases) {
        it(`shipping(${amount}) is ${expected}`, () => {
            assert.equal(shipping(amount), expected);
        });
    }
});

describe("discount rounding", () => {
    const cases = [
        { amount: 99.99, code: "SAVE10", expected: 89.99 },
        { amount: 333.33, code: "FESTIVE25", expected: 250 },
        { amount: 0.1 + 0.2, code: "SAVE10", expected: 0.27 },
    ];
    for (const { amount, code, expected } of cases) {
        it(`${amount} with ${code} is ${expected}`, () => {
            assert.equal(applyDiscount(amount, code), expected);
        });
    }
});

describe("planned features", () => {
    it.todo("supports a minimum order value for discount codes");
    it.skip("calculates GST per item (not implemented yet)", () => {});
});
