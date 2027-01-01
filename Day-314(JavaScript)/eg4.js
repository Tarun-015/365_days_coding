// A resilient client: retries with backoff, pagination and a concurrency limit
const { startServer } = require("./server");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function fetchWithRetry(url, { retries = 3, baseDelayMs = 100, timeoutMs = 1000 } = {}) {
    for (let attempt = 0; ; attempt++) {
        try {
            const res = await fetch(url, { signal: AbortSignal.timeout(timeoutMs) });
            // Retry only what can succeed later: 429 and 5xx. A 404 will never fix itself.
            if (res.status === 429 || res.status >= 500) throw Object.assign(new Error(`HTTP ${res.status}`), { retryable: true });
            if (!res.ok) throw Object.assign(new Error(`HTTP ${res.status}`), { retryable: false });
            return await res.json();
        } catch (err) {
            const retryable = err.retryable ?? true;           // network errors and timeouts are retryable
            if (!retryable || attempt >= retries) throw err;
            const delay = baseDelayMs * 2 ** attempt * (0.5 + Math.random() / 2);   // exponential backoff + jitter
            console.log(`  attempt ${attempt + 1} failed (${err.message}); retrying in ${Math.round(delay)} ms`);
            await sleep(delay);
        }
    }
}

async function* paginate(base) {
    for (let page = 1; page !== null;) {
        const { items, next } = await fetchWithRetry(`${base}/users?page=${page}`);
        yield* items;
        page = next;
    }
}

async function mapLimit(items, limit, fn) {
    const results = new Array(items.length);
    let next = 0, active = 0, peak = 0;
    async function worker() {
        while (next < items.length) {
            const i = next++;
            active++; peak = Math.max(peak, active);
            try { results[i] = await fn(items[i]); } finally { active--; }
        }
    }
    await Promise.all(Array.from({ length: Math.min(limit, items.length) }, worker));
    return { results, peak };
}

async function main() {
    const { server, base } = await startServer();
    try {
        console.log("Flaky endpoint:");
        console.log("  result:", await fetchWithRetry(`${base}/flaky`));

        console.log("A 404 is not retried:");
        await fetchWithRetry(`${base}/users/999`).catch((err) => console.log("  gave up at once:", err.message));

        const all = [];
        for await (const u of paginate(base)) all.push(u);
        console.log(`Paginated: ${all.length} users across pages`);

        const ids = all.map((u) => u.id);
        const t0 = Date.now();
        const { results, peak } = await mapLimit(ids, 3, (id) => fetchWithRetry(`${base}/users/${id}`));
        console.log(`Fetched ${results.length} users one by one with at most ${peak} requests in flight (${Date.now() - t0} ms)`);
        console.log("Cities:", [...new Set(results.map((u) => u.city))]);
    } finally {
        server.close();
    }
}
main();
