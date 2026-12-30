// Async tests and mocks: test code that depends on slow or external services
const { test, mock } = require("node:test");
const assert = require("node:assert/strict");
const { fetchExchangeRate, PricingError } = require("./pricing");

test("uses the rate returned by the fetcher", async () => {
    const fakeFetcher = mock.fn(async (currency) => (currency === "USD" ? 83.5 : 90.1));

    assert.equal(await fetchExchangeRate("USD", fakeFetcher), 83.5);
    assert.equal(fakeFetcher.mock.callCount(), 1);
    assert.deepEqual(fakeFetcher.mock.calls[0].arguments, ["USD"]);
});

test("rejects a bad rate from the service", async () => {
    const broken = mock.fn(async () => -1);
    await assert.rejects(fetchExchangeRate("EUR", broken), PricingError);
});

test("passes through network errors", async () => {
    const offline = mock.fn(async () => { throw new Error("ECONNREFUSED"); });
    await assert.rejects(fetchExchangeRate("GBP", offline), /ECONNREFUSED/);
});

test("mock timers make time-based code instant", (t) => {
    t.mock.timers.enable({ apis: ["setTimeout"] });
    let fired = false;
    setTimeout(() => { fired = true; }, 60_000);
    t.mock.timers.tick(60_000);                      // no real waiting
    assert.equal(fired, true);
});
