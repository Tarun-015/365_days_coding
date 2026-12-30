const d = new Date("2026-12-30T17:19:00+05:30");

console.log("ISO (UTC):      ", d.toISOString());
console.log("Date only:      ", d.toISOString().slice(0, 10));
console.log("India format:   ", d.toLocaleString("en-IN", { timeZone: "Asia/Kolkata", dateStyle: "medium", timeStyle: "short" }));
console.log("US format:      ", d.toLocaleString("en-US", { timeZone: "America/New_York", dateStyle: "full" }));

const DAY = 24 * 60 * 60 * 1000;
const addDays = (date, n) => new Date(date.getTime() + n * DAY);
const daysBetween = (a, b) => Math.round((b - a) / DAY);

console.log("In 30 days:     ", addDays(d, 30).toISOString().slice(0, 10));
console.log("Days to 2027-02-20:", daysBetween(new Date("2026-12-30"), new Date("2027-02-20")));

// Months are 0-based in the Date constructor, a classic trap
console.log("new Date(2026, 0, 31) is", new Date(2026, 0, 31).toDateString(), "(January, not February)");

// Impossible dates do not throw an error
const bad = new Date("2026-02-30T00:00:00Z");
console.log("2026-02-30 becomes", Number.isNaN(bad.getTime()) ? "Invalid Date" : bad.toISOString().slice(0, 10),
    "(Node's V8 rolls it into March; some engines return Invalid Date, so validate dates yourself)");
console.log("Garbage date valid?", !Number.isNaN(new Date("not a date").getTime()));

const fmt = new Intl.NumberFormat("en-IN", { style: "currency", currency: "INR" });
console.log("Indian currency format:", fmt.format(1234567.5));
