// fetch is built into Node 18+. It only rejects on network failure, NOT on 404 or 500.
const { startServer } = require("./server");

async function main() {
    const { server, base } = await startServer();
    try {
        const res = await fetch(`${base}/users/3`);
        console.log("Status:", res.status, res.statusText, "| ok:", res.ok);
        console.log("Content-Type:", res.headers.get("content-type"));
        console.log("Body:", await res.json());

        const missing = await fetch(`${base}/users/999`);
        console.log("\n404 did not throw. ok =", missing.ok, "| body:", await missing.json());

        // So always check res.ok yourself
        async function getJson(url) {
            const r = await fetch(url);
            if (!r.ok) throw new Error(`GET ${url} failed: ${r.status} ${(await r.json()).error ?? ""}`.trim());
            return r.json();
        }
        console.log("\nPage 1 names:", (await getJson(`${base}/users?page=1`)).items.map((u) => u.name));
        await getJson(`${base}/users/999`).catch((err) => console.log("Caught:", err.message));

        // A network failure (nothing listening on the port) does reject
        const { server: tmp, base: closedBase } = await startServer();
        await new Promise((resolve) => tmp.close(resolve));       // free the port, so nothing answers there
        await fetch(closedBase).catch((err) =>
            console.log("Network failure rejects:", err.message, "-", err.cause?.code ?? err.cause?.message ?? "no details"));
    } finally {
        server.close();
    }
}
main();
