// Capture groups pull pieces out of a match
const dateRe = /(\d{4})-(\d{2})-(\d{2})/;
const [, year, month, day] = "Released on 2026-12-31.".match(dateRe);
console.log({ year, month, day });

// Named groups are clearer than counting brackets
const logRe = /^(?<level>INFO|WARN|ERROR) \[(?<module>\w+)\] (?<message>.+)$/;
const m = "ERROR [payments] card declined for order 991".match(logRe);
console.log(m.groups);

// matchAll iterates every match with its groups (the regex needs the g flag)
const text = "Call 98765-43210 or 91234-56789; office 0120-4567890.";
const mobileRe = /\b(?<first>\d{5})-(?<second>\d{5})\b/g;
for (const match of text.matchAll(mobileRe)) {
    console.log(`  mobile at index ${match.index}: ${match.groups.first}${match.groups.second}`);
}

// replace with $<name> references or with a function
console.log("Reformat dates:", "2026-12-31 and 2027-01-15".replace(/(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})/g, "$<d>/$<m>/$<y>"));
const prices = "Laptop 55000, mouse 499, monitor 9500";
console.log("Add GST:", prices.replace(/\d+/g, (n) => `${Math.round(Number(n) * 1.18)}`));

// Non-capturing groups (?:...) group without creating a capture
console.log("Protocols:", "http://a.com https://b.org ftp://c.net".match(/\b(?:https?|ftp):\/\/[\w.]+/g));

// Lookahead and lookbehind match a position without consuming text
console.log("Amounts after Rs.:", "Rs.250, $40, Rs.1200".match(/(?<=Rs\.)\d+/g));
console.log("Thousands separators:", "1234567".replace(/\B(?=(\d{3})+(?!\d))/g, ","));
