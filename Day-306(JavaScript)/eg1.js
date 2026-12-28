console.log("1. start");

setTimeout(() => console.log("4. timeout callback (macrotask queue)"), 0);

Promise.resolve().then(() => console.log("3. promise callback (microtask queue, runs first)"));

console.log("2. end of the synchronous code");

// Output order: 1, 2, 3, 4.
// Synchronous code finishes first, then all microtasks (promises), then timers.
