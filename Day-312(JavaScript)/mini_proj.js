#!/usr/bin/env node
// Log Analyzer CLI: streams an access log and reports traffic, errors and latency.
// Log format: 2026-12-30T10:15:02Z GET /api/users 200 123ms
"use strict";
const fs = require("node:fs");
const path = require("node:path");
const readline = require("node:readline");
const { parseArgs: nodeParseArgs } = require("node:util");

const LINE_RE = /^(\S+)\s+(GET|POST|PUT|PATCH|DELETE)\s+(\S+)\s+(\d{3})\s+(\d+)ms$/;

function parseArgs(argv) {
    const { values, positionals } = nodeParseArgs({
        args: argv,
        allowPositionals: true,
        options: {
            status: { type: "string" },
            path: { type: "string" },
            since: { type: "string" },
            top: { type: "string", default: "5" },
            json: { type: "boolean", default: false },
            demo: { type: "boolean", default: false },
            "max-error-rate": { type: "string" },
            help: { type: "boolean", short: "h", default: false },
        },
    });
    const top = Number(values.top);
    if (!Number.isInteger(top) || top < 1) throw new Error("--top must be a positive integer");
    let since = null;
    if (values.since) {
        since = new Date(values.since);
        if (Number.isNaN(since.getTime())) throw new Error(`--since is not a valid date: ${values.since}`);
    }
    let maxErrorRate = null;
    if (values["max-error-rate"] !== undefined) {
        maxErrorRate = Number(values["max-error-rate"]);
        if (!(maxErrorRate >= 0 && maxErrorRate <= 100)) throw new Error("--max-error-rate must be between 0 and 100");
    }
    return { file: positionals[0], status: values.status ?? null, pathPrefix: values.path ?? null,
             since, top, json: values.json, demo: values.demo, maxErrorRate, help: values.help };
}

function parseLine(line) {
    const m = LINE_RE.exec(line.trim());
    if (!m) return null;
    const time = new Date(m[1]);
    if (Number.isNaN(time.getTime())) return null;
    return { time, method: m[2], path: m[3].split("?")[0], status: Number(m[4]), ms: Number(m[5]) };
}

function percentile(sorted, p) {
    if (sorted.length === 0) return null;
    const rank = Math.ceil((p / 100) * sorted.length);
    return sorted[Math.min(sorted.length, Math.max(1, rank)) - 1];
}

function matches(entry, opts) {
    if (opts.since && entry.time < opts.since) return false;
    if (opts.pathPrefix && !entry.path.startsWith(opts.pathPrefix)) return false;
    if (opts.status) {
        const s = String(entry.status);
        if (/^[1-5]xx$/.test(opts.status) ? s[0] !== opts.status[0] : s !== opts.status) return false;
    }
    return true;
}

async function analyze(file, opts) {
    const stats = { lines: 0, malformed: 0, requests: 0, errors: 0, classes: {}, paths: new Map(),
                    hours: new Map(), latencies: [], first: null, last: null };
    const rl = readline.createInterface({ input: fs.createReadStream(file), crlfDelay: Infinity });
    for await (const line of rl) {
        if (!line.trim()) continue;
        stats.lines++;
        const e = parseLine(line);
        if (!e) { stats.malformed++; continue; }
        if (!matches(e, opts)) continue;

        stats.requests++;
        if (e.status >= 500) stats.errors++;
        const cls = `${String(e.status)[0]}xx`;
        stats.classes[cls] = (stats.classes[cls] ?? 0) + 1;
        const key = `${e.method} ${e.path}`;
        const p = stats.paths.get(key) ?? { count: 0, totalMs: 0, maxMs: 0 };
        p.count++; p.totalMs += e.ms; p.maxMs = Math.max(p.maxMs, e.ms);
        stats.paths.set(key, p);
        const hour = e.time.toISOString().slice(0, 13) + ":00";
        stats.hours.set(hour, (stats.hours.get(hour) ?? 0) + 1);
        stats.latencies.push(e.ms);
        if (!stats.first || e.time < stats.first) stats.first = e.time;
        if (!stats.last || e.time > stats.last) stats.last = e.time;
    }

    const sorted = stats.latencies.sort((a, b) => a - b);
    const byCount = [...stats.paths].sort((a, b) => b[1].count - a[1].count);
    const byAvg = [...stats.paths].filter(([, v]) => v.count >= 3)
        .sort((a, b) => b[1].totalMs / b[1].count - a[1].totalMs / a[1].count);
    return {
        file: path.basename(file),
        linesRead: stats.lines,
        malformedLines: stats.malformed,
        requests: stats.requests,
        errorRatePct: stats.requests ? +(100 * stats.errors / stats.requests).toFixed(2) : 0,
        statusClasses: stats.classes,
        latencyMs: { p50: percentile(sorted, 50), p95: percentile(sorted, 95), p99: percentile(sorted, 99), max: sorted.at(-1) ?? null },
        topPaths: byCount.slice(0, opts.top).map(([k, v]) => ({ endpoint: k, requests: v.count })),
        slowestPaths: byAvg.slice(0, opts.top).map(([k, v]) => ({ endpoint: k, avgMs: Math.round(v.totalMs / v.count), maxMs: v.maxMs })),
        perHour: Object.fromEntries([...stats.hours].sort()),
        range: stats.first ? { from: stats.first.toISOString(), to: stats.last.toISOString() } : null,
    };
}

function formatReport(r) {
    const out = [];
    const line = (s = "") => out.push(s);
    line(`Log report: ${r.file}`);
    line("=".repeat(50));
    line(`Lines read: ${r.linesRead}   Malformed: ${r.malformedLines}   Matching requests: ${r.requests}`);
    if (r.range) line(`Time range: ${r.range.from} to ${r.range.to}`);
    if (r.requests === 0) { line("No requests matched the filters."); return out.join("\n"); }
    line(`Server error rate (5xx): ${r.errorRatePct}%`);
    line(`Status classes: ${Object.entries(r.statusClasses).sort().map(([k, v]) => `${k}=${v}`).join("  ")}`);
    const l = r.latencyMs;
    line(`Latency: p50 ${l.p50} ms | p95 ${l.p95} ms | p99 ${l.p99} ms | max ${l.max} ms`);
    line();
    line("Top endpoints:");
    for (const t of r.topPaths) line(`  ${t.endpoint.padEnd(28)} ${String(t.requests).padStart(6)}`);
    line();
    line("Slowest endpoints (average, at least 3 requests):");
    for (const t of r.slowestPaths) line(`  ${t.endpoint.padEnd(28)} avg ${String(t.avgMs).padStart(5)} ms   max ${t.maxMs} ms`);
    line();
    line("Requests per hour:");
    const peak = Math.max(...Object.values(r.perHour));
    for (const [h, n] of Object.entries(r.perHour)) line(`  ${h.slice(11)}  ${"#".repeat(Math.max(1, Math.round((n / peak) * 30)))} ${n}`);
    return out.join("\n");
}

function writeDemoLog(file, n = 5000) {
    let seed = 42;
    const rand = () => (seed = (seed * 1664525 + 1013904223) % 4294967296) / 4294967296;
    const endpoints = [["GET", "/api/products", 40], ["GET", "/api/users", 25], ["POST", "/api/orders", 120],
                       ["GET", "/api/orders", 60], ["GET", "/health", 2], ["POST", "/api/login", 80], ["GET", "/api/reports", 600]];
    const weights = [30, 20, 10, 15, 15, 8, 2];
    const total = weights.reduce((a, b) => a + b, 0);
    const start = Date.parse("2026-12-30T08:00:00Z");
    const hourWeights = [3, 6, 9, 10, 7, 9, 6, 3];            // traffic peaks late morning, dips at lunch
    const hourTotal = hourWeights.reduce((a, b) => a + b, 0);
    const entries = [];
    for (let i = 0; i < n; i++) {
        let r = rand() * total, k = 0;
        while ((r -= weights[k]) > 0) k++;
        const [method, p, base] = endpoints[k];
        let h = rand() * hourTotal, hour = 0;
        while ((h -= hourWeights[hour]) > 0) hour++;
        const t = new Date(start + hour * 3600_000 + Math.floor(rand() * 3600_000));
        const roll = rand();
        const status = roll < 0.02 ? 500 : roll < 0.03 ? 503 : roll < 0.08 ? 404 : method === "POST" ? 201 : 200;
        const ms = Math.round(base * (0.5 + rand()) * (rand() < 0.02 ? 10 : 1));
        entries.push([t, `${t.toISOString().replace(/\.\d{3}Z$/, "Z")} ${method} ${p} ${status} ${ms}ms`]);
    }
    entries.sort((a, b) => a[0] - b[0]);
    const lines = [];
    entries.forEach(([, text], i) => {
        lines.push(text);
        if (i % 1000 === 999) lines.push("garbled line from a crashed worker");
    });
    fs.writeFileSync(file, lines.join("\n") + "\n");
    return lines.length;
}

const USAGE = `Usage: node mini_proj.js <logfile> [--status 5xx|404] [--path /api] [--since ISO-date]
                           [--top N] [--json] [--max-error-rate PCT]
       node mini_proj.js --demo          generate access.log and analyse it`;

async function main() {
    let opts;
    try { opts = parseArgs(process.argv.slice(2)); }
    catch (err) { console.error(`Error: ${err.message}\n${USAGE}`); return 2; }
    if (opts.help) { console.log(USAGE); return 0; }
    if (opts.demo) {
        opts.file = opts.file ?? "access.log";
        const n = writeDemoLog(opts.file);
        if (!opts.json) console.log(`Generated ${opts.file} with ${n} lines\n`);
    }
    if (!opts.file) { console.error(USAGE); return 2; }
    if (!fs.existsSync(opts.file)) { console.error(`Error: file not found: ${opts.file}`); return 2; }

    const report = await analyze(opts.file, opts);
    console.log(opts.json ? JSON.stringify(report, null, 2) : formatReport(report));
    if (opts.maxErrorRate !== null && report.errorRatePct > opts.maxErrorRate) {
        console.error(`\nFAIL: error rate ${report.errorRatePct}% exceeds ${opts.maxErrorRate}%`);
        return 1;
    }
    return 0;
}

if (require.main === module) {
    main().then((code) => { process.exitCode = code; })
          .catch((err) => { console.error(`Unexpected error: ${err.message}`); process.exitCode = 1; });
}

module.exports = { parseLine, percentile, analyze, matches };
