// Basic tests with the built-in runner. Run: node --test
const test = require("node:test");
const assert = require("node:assert/strict");
const { lineTotal, applyDiscount, PricingError } = require("./pricing");

test("lineTotal multiplies price by quantity", () => {
    assert.equal(lineTotal(250, 4), 1000);
});

test("applyDiscount applies a known code", () => {
    assert.equal(applyDiscount(1000, "SAVE10"), 900);
});

test("applyDiscount leaves the amount unchanged without a code", () => {
    assert.equal(applyDiscount(1000), 1000);
});

test("invalid input throws a PricingError", () => {
    assert.throws(() => lineTotal(-5, 1), PricingError);
    assert.throws(() => lineTotal(100, 1.5), /positive integer/);
    assert.throws(() => applyDiscount(100, "FREE"), { message: "unknown discount code FREE" });
});
