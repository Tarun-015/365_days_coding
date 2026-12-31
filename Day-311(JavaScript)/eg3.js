// Async generators: produce values over time, consumed with for await...of
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

// A fake paginated API: 23 users, 10 per page
const USERS = Array.from({ length: 23 }, (_, i) => ({ id: i + 1, name: `user${i + 1}` }));
async function fetchPage(page, size = 10) {
    await sleep(20);
    const items = USERS.slice((page - 1) * size, page * size);
    return { items, nextPage: page * size < USERS.length ? page + 1 : null };
}

async function* allUsers() {
    let page = 1;
    while (page !== null) {
        const { items, nextPage } = await fetchPage(page);
        console.log(`  fetched page ${page} (${items.length} users)`);
        yield* items;
        page = nextPage;
    }
}

async function main() {
    let count = 0;
    for await (const user of allUsers()) {
        count++;
        if (user.id === 15) {
            console.log("Found user 15; stopping early, so page 3 is never fetched");
            break;                                 // break runs the generator's cleanup
        }
    }
    console.log("Users read:", count);

    // An async generator that yields on a timer
    async function* ticker(n, ms) {
        for (let i = 1; i <= n; i++) { await sleep(ms); yield i; }
    }
    const start = Date.now();
    for await (const t of ticker(3, 50)) console.log(`  tick ${t} at ~${Math.round((Date.now() - start) / 50) * 50} ms`);
}

main().catch((err) => { console.error(err); process.exitCode = 1; });
