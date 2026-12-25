// == converts types before comparing; === does not. Always prefer ===.
const show = (v) => (typeof v === "string" ? JSON.stringify(v) : String(v));
const pairs = [[0, "0"], [0, ""], ["", false], [null, undefined], [1, true], [NaN, NaN]];

for (const [a, b] of pairs) {
    console.log(`${show(a).padEnd(10)} vs ${show(b).padEnd(10)}  == ${String(a == b).padEnd(5)}  === ${a === b}`); // eslint-disable-line eqeqeq
}
console.log("NaN is never equal to itself; use Number.isNaN(NaN):", Number.isNaN(NaN));

console.log("\nFalsy values:");
for (const v of [false, 0, "", null, undefined, NaN]) {
    console.log(`  ${show(v).padEnd(9)} is ${v ? "truthy" : "falsy"}`);
}
console.log("Everything else is truthy, including '0', [] and {}:", Boolean("0"), Boolean([]), Boolean({}));

console.log("\nCoercion surprises:");
console.log(`  "5" + 3 = ${"5" + 3}   (string concatenation)`);
console.log(`  "5" - 3 = ${"5" - 3}     (numeric subtraction)`);
console.log(`  Number("42") + 3 = ${Number("42") + 3}`);

const userInput = "";
console.log(`\n|| gives a default for any falsy value: ${userInput || "default"}`);
console.log(`?? only for null/undefined:            '${userInput ?? "default"}'`);
