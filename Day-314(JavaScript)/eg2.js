// POST JSON and handle validation errors
const { startServer } = require("./server");

async function createUser(base, data) {
    const res = await fetch(`${base}/users`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(data),
    });
    const body = await res.json();
    if (!res.ok) return { ok: false, status: res.status, error: body.error };
    return { ok: true, status: res.status, user: body };
}

async function main() {
    const { server, base } = await startServer();
    try {
        console.log(await createUser(base, { name: "Tarun", city: "Noida" }));
        console.log(await createUser(base, { name: "   " }));

        // Sending something that is not JSON
        const bad = await fetch(`${base}/users`, { method: "POST", headers: { "Content-Type": "application/json" }, body: "{oops" });
        console.log("Malformed body:", bad.status, await bad.json());

        // Query strings: let URLSearchParams do the encoding
        const url = new URL("/users", base);
        url.search = new URLSearchParams({ page: "2", note: "a&b c" });
        console.log("Built URL:", url.pathname + url.search);
        console.log("Page 2 ids:", (await (await fetch(url)).json()).items.map((u) => u.id));
    } finally {
        server.close();
    }
}
main();
