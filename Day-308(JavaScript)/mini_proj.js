#!/usr/bin/env node
// REST API with Node's built-in http module
// Usage: node mini_proj.js            demo (starts the server, calls it, stops it)
//        node mini_proj.js serve 3000  run the API on port 3000
//        node mini_proj.js test        run the tests
"use strict";

const http = require("node:http");
const assert = require("node:assert/strict");

const MAX_BODY_BYTES = 10_000;           // larger bodies get 413
const HARD_LIMIT_BYTES = 5_000_000;       // beyond this, drop the connection

class HttpError extends Error {
    constructor(status, message) {
        super(message);
        this.status = status;
    }
}

function seedBooks() {
    return new Map([
        [1, { id: 1, title: "Hands-On Machine Learning", author: "Aurelien Geron", price: 899, year: 2022 }],
        [2, { id: 2, title: "The Rust Programming Language", author: "Steve Klabnik", price: 650, year: 2023 }],
        [3, { id: 3, title: "Python for Data Analysis", author: "Wes McKinney", price: 720, year: 2022 }],
    ]);
}

function validateBook(body, { partial = false } = {}) {
    if (typeof body !== "object" || body === null || Array.isArray(body)) throw new HttpError(400, "body must be a JSON object");
    const allowed = ["title", "author", "price", "year"];
    const unknown = Object.keys(body).filter((k) => !allowed.includes(k));
    if (unknown.length) throw new HttpError(400, `unknown field(s): ${unknown.join(", ")}`);
    const required = partial ? [] : ["title", "author", "price"];
    for (const f of required) if (body[f] === undefined) throw new HttpError(400, `missing field: ${f}`);
    if (body.title !== undefined && (typeof body.title !== "string" || !body.title.trim())) throw new HttpError(400, "title must be a non-empty string");
    if (body.author !== undefined && (typeof body.author !== "string" || !body.author.trim())) throw new HttpError(400, "author must be a non-empty string");
    if (body.price !== undefined && (typeof body.price !== "number" || !(body.price >= 0))) throw new HttpError(400, "price must be a number >= 0");
    const thisYear = new Date().getFullYear();
    if (body.year !== undefined && (!Number.isInteger(body.year) || body.year < 1450 || body.year > thisYear)) {
        throw new HttpError(400, `year must be a whole number between 1450 and ${thisYear}`);
    }
    return body;
}

function readJson(req) {
    return new Promise((resolve, reject) => {
        let size = 0;
        const chunks = [];
        req.on("data", (chunk) => {
            size += chunk.length;
            if (size > HARD_LIMIT_BYTES) {
                req.destroy();                    // abusive upload: stop reading entirely
            } else if (size <= MAX_BODY_BYTES) {
                chunks.push(chunk);               // over MAX_BODY_BYTES: keep reading, but discard
            }
        });
        req.on("end", () => {
            if (size > MAX_BODY_BYTES) return reject(new HttpError(413, `request body too large (limit ${MAX_BODY_BYTES} bytes)`));
            const text = Buffer.concat(chunks).toString("utf8");
            if (!text) return reject(new HttpError(400, "request body is empty"));
            try {
                resolve(JSON.parse(text));
            } catch {
                reject(new HttpError(400, "request body is not valid JSON"));
            }
        });
        req.on("error", reject);
    });
}

function send(res, status, data) {
    if (status === 204) {
        res.writeHead(204);
        return res.end();
    }
    const body = JSON.stringify(data);
    res.writeHead(status, { "Content-Type": "application/json", "Content-Length": Buffer.byteLength(body) });
    res.end(body);
}

function createServer(store = seedBooks()) {
    let nextId = Math.max(0, ...store.keys()) + 1;

    function findBook(idText) {
        const id = Number(idText);
        if (!Number.isInteger(id) || !store.has(id)) throw new HttpError(404, `book ${idText} not found`);
        return store.get(id);
    }

    async function route(req, res) {
        const url = new URL(req.url, "http://localhost");
        const parts = url.pathname.split("/").filter(Boolean);

        if (parts[0] !== "books" || parts.length > 2) throw new HttpError(404, `no route for ${url.pathname}`);

        if (parts.length === 1) {
            if (req.method === "GET") {
                let books = [...store.values()];
                const author = url.searchParams.get("author");
                const maxPrice = url.searchParams.get("maxPrice");
                if (author) books = books.filter((b) => b.author.toLowerCase().includes(author.toLowerCase()));
                if (maxPrice !== null) {
                    const limit = Number(maxPrice);
                    if (Number.isNaN(limit)) throw new HttpError(400, "maxPrice must be a number");
                    books = books.filter((b) => b.price <= limit);
                }
                return send(res, 200, { count: books.length, books });
            }
            if (req.method === "POST") {
                const data = validateBook(await readJson(req));
                const book = { id: nextId++, ...data };
                store.set(book.id, book);
                res.setHeader("Location", `/books/${book.id}`);
                return send(res, 201, book);
            }
            throw new HttpError(405, `${req.method} not allowed on /books`);
        }

        const book = findBook(parts[1]);
        if (req.method === "GET") return send(res, 200, book);
        if (req.method === "PUT") {
            const updated = { ...book, ...validateBook(await readJson(req), { partial: true }), id: book.id };
            store.set(book.id, updated);
            return send(res, 200, updated);
        }
        if (req.method === "DELETE") {
            store.delete(book.id);
            return send(res, 204);
        }
        throw new HttpError(405, `${req.method} not allowed on /books/:id`);
    }

    return http.createServer((req, res) => {
        route(req, res).catch((err) => {
            const status = err instanceof HttpError ? err.status : 500;
            if (status === 500) console.error(err);
            if (!res.headersSent) send(res, status, { error: err.message });
        });
    });
}

function listen(server, port = 0) {
    return new Promise((resolve) => server.listen(port, "127.0.0.1", () => resolve(server.address().port)));
}

async function call(base, method, path, body) {
    const res = await fetch(base + path, {
        method,
        headers: body === undefined ? {} : { "Content-Type": "application/json" },
        body: body === undefined ? undefined : typeof body === "string" ? body : JSON.stringify(body),
    });
    const text = await res.text();
    return { status: res.status, data: text ? JSON.parse(text) : null, location: res.headers.get("location") };
}

async function demo() {
    const server = createServer();
    const base = `http://127.0.0.1:${await listen(server)}`;
    console.log(`API running at ${base} (demo mode)\n`);
    const show = async (method, path, body) => {
        const r = await call(base, method, path, body);
        console.log(`${method} ${path}${body ? " " + (typeof body === "string" ? body : JSON.stringify(body)) : ""}`);
        console.log(`  -> ${r.status}`, r.data === null ? "(no content)" : JSON.stringify(r.data));
        return r;
    };
    try {
        await show("GET", "/books?maxPrice=750");
        const created = await show("POST", "/books", { title: "Storytelling with Data", author: "Cole Knaflic", price: 540, year: 2015 });
        await show("PUT", `/books/${created.data.id}`, { price: 499 });
        await show("GET", "/books?author=mckinney");
        await show("DELETE", "/books/2");
        await show("GET", "/books/2");
        await show("POST", "/books", { title: "No price" , author: "Someone" });
        await show("POST", "/books", "{not json}");
        await show("PATCH", "/books/1", { price: 1 });
        await show("GET", "/authors");
    } finally {
        server.close();
    }
}

async function runTests() {
    const server = createServer();
    const base = `http://127.0.0.1:${await listen(server)}`;
    let passed = 0;
    const test = async (name, fn) => { await fn(); passed++; console.log(`  ok - ${name}`); };
    try {
        await test("lists the seeded books", async () => {
            const r = await call(base, "GET", "/books");
            assert.equal(r.status, 200);
            assert.equal(r.data.count, 3);
        });
        await test("filters by author and price", async () => {
            assert.equal((await call(base, "GET", "/books?author=GERON")).data.count, 1);
            assert.equal((await call(base, "GET", "/books?maxPrice=700")).data.count, 1);
            assert.equal((await call(base, "GET", "/books?maxPrice=abc")).status, 400);
        });
        await test("creates a book with 201 and a Location header", async () => {
            const r = await call(base, "POST", "/books", { title: "T", author: "A", price: 10 });
            assert.equal(r.status, 201);
            assert.equal(r.location, `/books/${r.data.id}`);
        });
        await test("rejects invalid bodies with 400", async () => {
            for (const bad of [{ title: "x", author: "y" }, { title: "x", author: "y", price: -1 }, { title: "x", author: "y", price: 5, year: 3000 },
                { title: "x", author: "y", price: 5, colour: "red" }, "[1,2]", "{broken"]) {
                assert.equal((await call(base, "POST", "/books", bad)).status, 400, JSON.stringify(bad));
            }
        });
        await test("updates only the given fields", async () => {
            const r = await call(base, "PUT", "/books/1", { price: 799 });
            assert.equal(r.status, 200);
            assert.equal(r.data.price, 799);
            assert.equal(r.data.title, "Hands-On Machine Learning");
        });
        await test("deletes with 204, then 404", async () => {
            assert.equal((await call(base, "DELETE", "/books/3")).status, 204);
            assert.equal((await call(base, "GET", "/books/3")).status, 404);
        });
        await test("unknown routes give 404 and wrong methods give 405", async () => {
            assert.equal((await call(base, "GET", "/nothing")).status, 404);
            assert.equal((await call(base, "DELETE", "/books")).status, 405);
        });
        await test("rejects bodies over the size limit with 413", async () => {
            const huge = JSON.stringify({ title: "x".repeat(MAX_BODY_BYTES), author: "a", price: 1 });
            const r = await call(base, "POST", "/books", huge);
            assert.equal(r.status, 413);
            assert.match(r.data.error, /too large/);
        });
        console.log(`${passed} tests passed`);
    } finally {
        server.close();
    }
}

if (require.main === module) {
    const [cmd, portArg] = process.argv.slice(2);
    if (!cmd) {
        demo();
    } else if (cmd === "test") {
        runTests().catch((err) => { console.error("Test failed:", err.message); process.exitCode = 1; });
    } else if (cmd === "serve") {
        const port = Number(portArg ?? 3000);
        const server = createServer();
        listen(server, port).then((p) => console.log(`Book API listening on http://127.0.0.1:${p}  (Ctrl+C to stop)`));
    } else {
        console.error("Usage: node mini_proj.js [serve PORT | test]");
        process.exitCode = 2;
    }
}

module.exports = { createServer, validateBook };
