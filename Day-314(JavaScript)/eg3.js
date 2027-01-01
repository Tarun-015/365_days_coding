// Without a timeout, a slow server can hang your program forever
const { startServer } = require("./server");

async function main() {
    const { server, base } = await startServer();
    try {
        // AbortSignal.timeout: the simplest way to set a deadline
        let t0 = Date.now();
        try {
            await fetch(`${base}/slow`, { signal: AbortSignal.timeout(300) });
        } catch (err) {
            console.log(`Timed out after ~${Math.round((Date.now() - t0) / 100) * 100} ms: ${err.name}`);
        }

        // AbortController: cancel on your own condition, e.g. the user navigated away
        const controller = new AbortController();
        setTimeout(() => controller.abort(new Error("user cancelled")), 150);
        t0 = Date.now();
        try {
            await fetch(`${base}/slow`, { signal: controller.signal });
        } catch (err) {
            console.log(`Cancelled after ~${Math.round((Date.now() - t0) / 50) * 50} ms: ${err.message}`);
        }

        // Combine both: whichever happens first wins
        const userStop = new AbortController();
        const signal = AbortSignal.any([userStop.signal, AbortSignal.timeout(200)]);
        await fetch(`${base}/slow`, { signal }).catch((err) => console.log("Combined signal stopped it:", err.name));
    } finally {
        server.closeAllConnections();
        server.close();
    }
}
main();
