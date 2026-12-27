const raw = "  Tarun Chaudhary, tarun@example.com , Data Science  ";

const [name, email, course] = raw.split(",").map((part) => part.trim());
console.log({ name, email, course });

console.log("Initials:", name.split(" ").map((w) => w[0]).join(""));
console.log("Includes 'Data'?", course.includes("Data"));
console.log("Starts with 'tarun'?", email.startsWith("tarun"));
console.log("Domain:", email.slice(email.indexOf("@") + 1));
console.log("Masked email:", email.replace(/^(.).*(@.*)$/, "$1***$2"));
console.log("Slug:", course.toLowerCase().replaceAll(" ", "-"));
console.log("Padded IDs:", [7, 42, 305].map((id) => `ORD-${String(id).padStart(5, "0")}`).join(" "));

const log = "2026-12-27 ERROR payment timeout after 3021 ms (user 482)";
const match = log.match(/(\d+) ms \(user (\d+)\)/);
console.log(`Latency ${match[1]} ms for user ${match[2]}`);
console.log("Valid Indian mobile?", /^[6-9]\d{9}$/.test("9876543210"), /^[6-9]\d{9}$/.test("12345"));
console.log("Reversed:", [..."stressed"].reverse().join(""));
