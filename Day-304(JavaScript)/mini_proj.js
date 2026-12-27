#!/usr/bin/env node
// Expense Tracker CLI
// Usage: node mini_proj.js <add|list|summary|budget|export|test|help> [options]
"use strict";

const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const assert = require("node:assert/strict");

const CATEGORIES = ["food", "travel", "rent", "shopping", "bills", "health", "education", "other"];
let DATA_FILE = process.env.EXPENSES_FILE || path.join(os.homedir(), ".expenses.json");

class ValidationError extends Error {
    constructor(message) {
        super(message);
        this.name = "ValidationError";
    }
}

const today = () => new Date().toISOString().slice(0, 10);
const rupees = (paise) => `Rs ${(paise / 100).toLocaleString("en-IN", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;

function isValidDate(s) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(s)) return false;
    const d = new Date(`${s}T00:00:00Z`);
    return !Number.isNaN(d.getTime()) && d.toISOString().slice(0, 10) === s;   // rejects 2026-02-30
}

function validateExpense({ amount, category, note = "", date = today() }) {
    const value = Number(amount);
    if (!Number.isFinite(value) || value <= 0) throw new ValidationError(`amount must be a positive number, got '${amount}'`);
    if (Math.round(value * 100) !== Math.round(value * 100 * 1e6) / 1e6) throw new ValidationError("amount can have at most 2 decimal places");
    const cat = String(category || "").toLowerCase();
    if (!CATEGORIES.includes(cat)) throw new ValidationError(`category must be one of: ${CATEGORIES.join(", ")}`);
    if (!isValidDate(date)) throw new ValidationError(`invalid date '${date}' (use YYYY-MM-DD)`);
    return { paise: Math.round(value * 100), category: cat, note: String(note).trim(), date };
}

function load() {
    if (!fs.existsSync(DATA_FILE)) return { nextId: 1, expenses: [], budgets: {} };
    try {
        return JSON.parse(fs.readFileSync(DATA_FILE, "utf8"));
    } catch (err) {
        throw new Error(`could not read ${DATA_FILE}: ${err.message}`);
    }
}

function save(data) {
    const tmp = `${DATA_FILE}.tmp`;
    fs.writeFileSync(tmp, JSON.stringify(data, null, 2));
    fs.renameSync(tmp, DATA_FILE);               // atomic replace
}

function addExpense(data, input) {
    const exp = { id: data.nextId++, ...validateExpense(input) };
    data.expenses.push(exp);
    return exp;
}

function filterExpenses(expenses, { month, category } = {}) {
    return expenses.filter((e) => (!month || e.date.startsWith(month)) && (!category || e.category === category));
}

function summarise(expenses, month) {
    const rows = filterExpenses(expenses, { month });
    const total = rows.reduce((s, e) => s + e.paise, 0);
    const byCat = {};
    for (const e of rows) byCat[e.category] = (byCat[e.category] || 0) + e.paise;
    const categories = Object.entries(byCat)
        .map(([category, paise]) => ({ category, paise, share: total ? paise / total : 0 }))
        .sort((a, b) => b.paise - a.paise);
    return { total, count: rows.length, categories };
}

function checkBudgets(data, month) {
    const { categories } = summarise(data.expenses, month);
    const spent = Object.fromEntries(categories.map((c) => [c.category, c.paise]));
    return Object.entries(data.budgets).map(([category, limit]) => {
        const used = spent[category] || 0;
        const ratio = used / limit;
        const status = ratio > 1 ? "OVER" : ratio >= 0.8 ? "NEAR" : "OK";
        return { category, used, limit, ratio, status };
    });
}

function toCSV(expenses) {
    const quote = (v) => (/[",\n]/.test(String(v)) ? `"${String(v).replaceAll('"', '""')}"` : String(v));
    const lines = ["id,date,category,amount,note"];
    for (const e of expenses) lines.push([e.id, e.date, e.category, (e.paise / 100).toFixed(2), quote(e.note)].join(","));
    return lines.join("\n");
}

function parseOptions(args) {
    const opts = {};
    const positional = [];
    for (let i = 0; i < args.length; i++) {
        if (args[i].startsWith("--")) {
            const key = args[i].slice(2);
            const value = args[i + 1];
            if (value === undefined || value.startsWith("--")) throw new ValidationError(`--${key} needs a value`);
            opts[key] = value;
            i++;
        } else {
            positional.push(args[i]);
        }
    }
    return { opts, positional };
}

function printSummary(data, month) {
    const s = summarise(data.expenses, month);
    console.log(`Spending${month ? ` in ${month}` : ""}: ${rupees(s.total)} across ${s.count} expense(s)`);
    for (const c of s.categories) {
        const bar = "#".repeat(Math.round(c.share * 30));
        console.log(`  ${c.category.padEnd(10)} ${rupees(c.paise).padStart(14)}  ${(c.share * 100).toFixed(1).padStart(5)}%  ${bar}`);
    }
}

function usage() {
    console.log(`Usage: node mini_proj.js COMMAND [options]

  add AMOUNT CATEGORY [--note TEXT] [--date YYYY-MM-DD]
  list [--month YYYY-MM] [--category NAME]
  summary [--month YYYY-MM]
  budget CATEGORY AMOUNT        set a monthly budget
  budget --month YYYY-MM        check budgets for a month
  export                        print CSV
  test                          run the built-in tests

Categories: ${CATEGORIES.join(", ")}
Data file: ${DATA_FILE} (set EXPENSES_FILE to change it)`);
}

function run(argv) {
    const [cmd, ...rest] = argv;
    const { opts, positional } = parseOptions(rest);
    const data = load();

    switch (cmd) {
        case "add": {
            const exp = addExpense(data, { amount: positional[0], category: positional[1], note: opts.note, date: opts.date });
            save(data);
            console.log(`Added #${exp.id}: ${rupees(exp.paise)} on ${exp.category} (${exp.date})`);
            break;
        }
        case "list": {
            const rows = filterExpenses(data.expenses, { month: opts.month, category: opts.category });
            if (rows.length === 0) console.log("No expenses found.");
            for (const e of rows) console.log(`#${String(e.id).padStart(3)}  ${e.date}  ${e.category.padEnd(10)} ${rupees(e.paise).padStart(14)}  ${e.note}`);
            break;
        }
        case "summary":
            printSummary(data, opts.month);
            break;
        case "budget": {
            if (positional.length === 2) {
                const { paise, category } = validateExpense({ amount: positional[1], category: positional[0] });
                data.budgets[category] = paise;
                save(data);
                console.log(`Budget for ${category}: ${rupees(paise)} per month`);
            } else {
                const month = opts.month || today().slice(0, 7);
                const rows = checkBudgets(data, month);
                if (rows.length === 0) console.log("No budgets set.");
                for (const b of rows) {
                    console.log(`  ${b.status.padEnd(4)} ${b.category.padEnd(10)} ${rupees(b.used)} of ${rupees(b.limit)} (${(b.ratio * 100).toFixed(0)}%)`);
                }
            }
            break;
        }
        case "export":
            console.log(toCSV(data.expenses));
            break;
        case "test":
            runTests();
            break;
        case "help":
        case "--help":
            usage();
            break;
        default:
            usage();
            process.exitCode = 2;
    }
}

function runTests() {
    let passed = 0;
    const test = (name, fn) => { fn(); passed++; console.log(`  ok - ${name}`); };

    test("valid expense is converted to paise", () => {
        assert.deepEqual(validateExpense({ amount: "249.50", category: "Food", date: "2026-12-01" }),
            { paise: 24950, category: "food", note: "", date: "2026-12-01" });
    });
    test("rejects negative amounts, unknown categories and impossible dates", () => {
        assert.throws(() => validateExpense({ amount: -5, category: "food" }), ValidationError);
        assert.throws(() => validateExpense({ amount: 5, category: "casino" }), ValidationError);
        assert.throws(() => validateExpense({ amount: 5, category: "food", date: "2026-02-30" }), ValidationError);
        assert.throws(() => validateExpense({ amount: "1.999", category: "food" }), ValidationError);
    });
    test("summary totals and shares are correct", () => {
        const data = { nextId: 1, expenses: [], budgets: {} };
        addExpense(data, { amount: 300, category: "food", date: "2026-12-01" });
        addExpense(data, { amount: 100, category: "travel", date: "2026-12-02" });
        addExpense(data, { amount: 999, category: "rent", date: "2026-11-30" });
        const s = summarise(data.expenses, "2026-12");
        assert.equal(s.total, 40000);
        assert.equal(s.categories[0].category, "food");
        assert.equal(s.categories[0].share, 0.75);
    });
    test("budget status flags OVER and NEAR", () => {
        const data = { nextId: 1, expenses: [], budgets: { food: 10000, travel: 10000 } };
        addExpense(data, { amount: 120, category: "food", date: "2026-12-01" });
        addExpense(data, { amount: 85, category: "travel", date: "2026-12-01" });
        const status = Object.fromEntries(checkBudgets(data, "2026-12").map((b) => [b.category, b.status]));
        assert.deepEqual(status, { food: "OVER", travel: "NEAR" });
    });
    test("CSV export quotes commas and quotes", () => {
        const csv = toCSV([{ id: 1, date: "2026-12-01", category: "food", paise: 5000, note: 'pizza, "large"' }]);
        assert.equal(csv.split("\n")[1], '1,2026-12-01,food,50.00,"pizza, ""large"""');
    });
    console.log(`${passed} tests passed`);
}

function demo() {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), "expenses-"));
    DATA_FILE = path.join(dir, "expenses.json");
    const month = today().slice(0, 7);
    const step = (args) => {
        const shown = args.map((a) => (/[\s,]/.test(a) ? `"${a}"` : a)).join(" ");
        console.log(`\n$ node mini_proj.js ${shown}`);
        try {
            run(args);
        } catch (err) {
            if (!(err instanceof ValidationError)) throw err;
            console.log(`Error: ${err.message}`);
        }
    };
    try {
        console.log("(Demo with a temporary data file)");
        step(["add", "450", "food", "--note", "Groceries"]);
        step(["add", "1200", "travel", "--note", "Train to Pune"]);
        step(["add", "18000", "rent"]);
        step(["add", "899.50", "shopping", "--note", "Headphones, wired"]);
        step(["add", "2600", "food", "--note", "Dinner with team"]);
        step(["add", "50", "casino"]);
        step(["add", "100", "food", "--date", "2026-02-30"]);
        step(["budget", "food", "2500"]);
        step(["budget", "travel", "1500"]);
        step(["list"]);
        step(["summary", "--month", month]);
        step(["budget", "--month", month]);
        step(["export"]);
    } finally {
        fs.rmSync(dir, { recursive: true, force: true });
    }
}

if (require.main === module) {
    const args = process.argv.slice(2);
    if (args.length === 0) {
        demo();
    } else {
        try {
            run(args);
        } catch (err) {
            console.error(`Error: ${err.message}`);
            process.exitCode = err instanceof ValidationError ? 2 : 1;
        }
    }
}

module.exports = { validateExpense, summarise, checkBudgets, toCSV, ValidationError };
