const marks = [78, 91, 45, 66, 88, 39, 72];

const passed = marks.filter((m) => m >= 50);
const curved = marks.map((m) => Math.min(m + 5, 100));
const total = marks.reduce((sum, m) => sum + m, 0);
const firstFail = marks.find((m) => m < 50);

console.log("Passed:", passed);
console.log("Curved:", curved);
console.log("Average:", (total / marks.length).toFixed(2));
console.log("First failing mark:", firstFail);
console.log("Any above 90?", marks.some((m) => m > 90), " All above 30?", marks.every((m) => m > 30));

console.log("\nDefault sort compares as strings:", [10, 9, 1, 100].sort());
console.log("Numeric sort needs a compare function:", [10, 9, 1, 100].sort((a, b) => a - b));
