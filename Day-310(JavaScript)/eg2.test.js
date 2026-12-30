// Grouping with describe/it, setup hooks and deep equality
const { describe, it, beforeEach } = require("node:test");
const assert = require("node:assert/strict");
const { orderTotal } = require("./pricing");

describe("orderTotal", () => {
    let cart;

    beforeEach(() => {
        cart = [{ price: 450, qty: 1 }, { price: 300, qty: 2 }];   // fresh data for every test
    });

    it("adds shipping below Rs 999", () => {
        assert.deepEqual(orderTotal([{ price: 450, qty: 1 }]), { subtotal: 450, discounted: 450, shipping: 49, total: 499 });
    });

    it("gives free shipping from Rs 999", () => {
        assert.equal(orderTotal(cart).shipping, 0);
        assert.equal(orderTotal(cart).total, 1050);
    });

    it("checks shipping AFTER the discount", () => {
        const r = orderTotal(cart, "FESTIVE25");      // 1050 -> 787.5, now below 999
        assert.equal(r.discounted, 787.5);
        assert.equal(r.shipping, 49);
    });

    it("does not change the input cart", () => {
        const copy = structuredClone(cart);
        orderTotal(cart, "SAVE10");
        assert.deepEqual(cart, copy);
    });
});
