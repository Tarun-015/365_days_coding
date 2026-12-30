const stock = new Map();
stock.set("laptop", 12).set("mouse", 140).set("monitor", 30);

console.log("Size:", stock.size);
console.log("Has 'mouse'?", stock.has("mouse"), "| keyboard:", stock.get("keyboard") ?? "not stocked");

stock.set("mouse", stock.get("mouse") - 25);          // update
stock.delete("monitor");

for (const [item, qty] of stock) console.log(`  ${item.padEnd(8)} ${qty}`);

// Unlike plain objects, Map keys can be any value, including objects
const visits = new Map();
const userA = { id: 1 }, userB = { id: 2 };
visits.set(userA, 3).set(userB, 7);
console.log("Visits for userB:", visits.get(userB));

// Convert between Map, object and array
console.log("As object:", Object.fromEntries(stock));
console.log("Sorted by quantity:", [...stock].sort((a, b) => b[1] - a[1]));
