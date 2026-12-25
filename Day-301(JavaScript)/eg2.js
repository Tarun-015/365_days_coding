const values = ["text", 42, 3.14, true, null, undefined, 9007199254740993n, { a: 1 }, [1, 2], () => 1];

for (const v of values) {
    const shown = typeof v === "bigint" ? `${v}n` : JSON.stringify(v) ?? String(v);
    console.log(`${String(shown).padEnd(20)} typeof -> ${typeof v}`);
}

console.log("\nArray.isArray([1, 2]):", Array.isArray([1, 2]));
console.log("typeof null is 'object': a famous historical bug in the language");
