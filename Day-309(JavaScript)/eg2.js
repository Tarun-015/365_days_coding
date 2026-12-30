const orders = ["Pune", "Delhi", "Pune", "Mumbai", "Delhi", "Pune", "Chennai"];

const cities = new Set(orders);
console.log("Unique cities:", [...cities], "| count:", cities.size);
console.log("Ordered from Chennai?", cities.has("Chennai"));

const pythonUsers = new Set(["tarun", "aman", "riya", "kabir"]);
const sqlUsers = new Set(["riya", "kabir", "neha"]);

const both = [...pythonUsers].filter((u) => sqlUsers.has(u));
const either = [...new Set([...pythonUsers, ...sqlUsers])];
const onlyPython = [...pythonUsers].filter((u) => !sqlUsers.has(u));
console.log({ both, either, onlyPython });

// De-duplicate objects by a key
const rows = [{ id: 1, v: "a" }, { id: 2, v: "b" }, { id: 1, v: "a again" }];
const seen = new Set();
const unique = rows.filter((r) => (seen.has(r.id) ? false : seen.add(r.id)));
console.log("De-duplicated by id:", unique);
