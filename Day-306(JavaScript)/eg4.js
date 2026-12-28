const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function task(name, ms, fail = false) {
    await sleep(ms);
    if (fail) throw new Error(`${name} failed`);
    return `${name} (${ms} ms)`;
}

function withTimeout(promise, ms) {
    const timeout = new Promise((_, reject) => setTimeout(() => reject(new Error(`timed out after ${ms} ms`)), ms));
    return Promise.race([promise, timeout]);
}

async function main() {
    let t = Date.now();
    const all = await Promise.all([task("load", 150), task("clean", 100), task("train", 200)]);
    console.log("Promise.all:", all, `- ${Date.now() - t} ms total (they ran at the same time)`);

    try {
        await Promise.all([task("a", 50), task("b", 80, true), task("c", 120)]);
    } catch (err) {
        console.log("Promise.all rejects as soon as one fails:", err.message);
    }

    const settled = await Promise.allSettled([task("x", 50), task("y", 60, true)]);
    console.log("Promise.allSettled:", settled.map((r) => (r.status === "fulfilled" ? r.value : `rejected: ${r.reason.message}`)));

    const winner = await Promise.race([task("slow mirror", 300), task("fast mirror", 80)]);
    console.log("Promise.race winner:", winner);

    t = Date.now();
    try {
        await withTimeout(task("slow API", 500), 200);
    } catch (err) {
        console.log(`Timeout pattern: gave up on the slow API (${err.message}); elapsed ${Date.now() - t} ms`);
    }
}

main();
