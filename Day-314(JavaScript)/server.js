// A small local API so the examples run without internet access.
// GET /users?page=N, GET /users/:id, POST /users, GET /flaky (fails twice, then works), GET /slow
const http = require("node:http");

const USERS = Array.from({ length: 12 }, (_, i) => ({ id: i + 1, name: `User ${i + 1}`, city: ["Pune", "Delhi", "Noida"][i % 3] }));

function startServer() {
    let flakyCalls = 0;
    const server = http.createServer(async (req, res) => {
        const url = new URL(req.url, "http://localhost");
        const send = (status, body, headers = {}) => {
            res.writeHead(status, { "Content-Type": "application/json", ...headers });
            res.end(JSON.stringify(body));
        };
        if (req.method === "GET" && url.pathname === "/users") {
            const page = Number(url.searchParams.get("page") ?? 1), size = 5;
            const items = USERS.slice((page - 1) * size, page * size);
            return send(200, { items, next: page * size < USERS.length ? page + 1 : null });
        }
        const one = url.pathname.match(/^\/users\/(\d+)$/);
        if (req.method === "GET" && one) {
            const user = USERS.find((u) => u.id === Number(one[1]));
            return user ? send(200, user) : send(404, { error: "user not found" });
        }
        if (req.method === "POST" && url.pathname === "/users") {
            let raw = "";
            for await (const chunk of req) raw += chunk;
            let body;
            try { body = JSON.parse(raw); } catch { return send(400, { error: "invalid JSON" }); }
            if (typeof body.name !== "string" || !body.name.trim()) return send(422, { error: "name is required" });
            return send(201, { id: USERS.length + 1, ...body });
        }
        if (url.pathname === "/flaky") {
            flakyCalls++;
            return flakyCalls <= 2 ? send(503, { error: "temporarily unavailable" }, { "Retry-After": "0" }) : send(200, { ok: true, attempts: flakyCalls });
        }
        if (url.pathname === "/slow") {
            const timer = setTimeout(() => send(200, { ok: true }), 2000);
            req.on("close", () => clearTimeout(timer));
            return undefined;
        }
        return send(404, { error: "not found" });
    });
    return new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve({ server, base: `http://127.0.0.1:${server.address().port}` })));
}

module.exports = { startServer };
