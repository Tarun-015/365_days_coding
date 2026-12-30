// A small module to test: order pricing rules
class PricingError extends Error {}

function lineTotal(price, qty) {
    if (!Number.isFinite(price) || price < 0) throw new PricingError("price must be a non-negative number");
    if (!Number.isInteger(qty) || qty <= 0) throw new PricingError("quantity must be a positive integer");
    return price * qty;
}

function applyDiscount(amount, code) {
    const codes = { SAVE10: 0.1, FESTIVE25: 0.25 };
    if (code === undefined) return amount;
    if (!(code in codes)) throw new PricingError(`unknown discount code ${code}`);
    return Math.round(amount * (1 - codes[code]) * 100) / 100;
}

function shipping(amount) {
    return amount >= 999 ? 0 : 49;
}

function orderTotal(items, code) {
    const subtotal = items.reduce((sum, { price, qty }) => sum + lineTotal(price, qty), 0);
    const discounted = applyDiscount(subtotal, code);
    return { subtotal, discounted, shipping: shipping(discounted), total: discounted + shipping(discounted) };
}

async function fetchExchangeRate(currency, fetcher) {
    const rate = await fetcher(currency);
    if (typeof rate !== "number" || rate <= 0) throw new PricingError(`bad rate for ${currency}`);
    return rate;
}

module.exports = { lineTotal, applyDiscount, shipping, orderTotal, fetchExchangeRate, PricingError };
