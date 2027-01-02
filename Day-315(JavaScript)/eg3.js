const { EventEmitter, once, on } = require("node:events");

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

class Job extends EventEmitter {
    async run(steps) {
        for (let i = 1; i <= steps; i++) {
            await sleep(30);
            this.emit("progress", Math.round((i / steps) * 100));
        }
        this.emit("done", { steps });
    }
}

async function main() {
    // emit is synchronous: this prints between "before" and "after"
    const e = new EventEmitter();
    e.on("ping", () => console.log("  2. listener"));
    console.log("  1. before emit"); e.emit("ping"); console.log("  3. after emit");

    // events.once turns a single event into a promise
    const job = new Job();
    job.on("progress", (p) => console.log(`  progress ${p}%`));
    job.run(4);
    const [result] = await once(job, "done");
    console.log("Job finished:", result);

    // events.on turns a stream of events into an async iterator
    const sensor = new EventEmitter();
    const ac = new AbortController();
    setTimeout(async () => {
        for (const t of [21.5, 22.1, 35.0, 22.4]) { await sleep(20); sensor.emit("reading", t); }
        ac.abort();
    }, 0);
    try {
        for await (const [temp] of on(sensor, "reading", { signal: ac.signal })) {
            console.log(`  reading ${temp}°C${temp > 30 ? "  <- too hot" : ""}`);
        }
    } catch (err) {
        if (err.name !== "AbortError") throw err;
        console.log("Stopped listening to the sensor");
    }

    // once() also rejects if 'error' fires first
    const failing = new EventEmitter();
    setTimeout(() => failing.emit("error", new Error("connection lost")), 10);
    await once(failing, "ready").catch((err) => console.log("once() rejected:", err.message));
}

main();
