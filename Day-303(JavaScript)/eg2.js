const scores = { Tarun: 91, Aman: 74, Riya: 82 };
const marks = [55, -1, 72, 101, 88, 0, 64];

for (let i = 0; i < 3; i++) {
    console.log(`classic for: i = ${i}`);
}

for (const value of [10, 20, 30]) {            // for...of: values of an array
    console.log(`for...of value: ${value}`);
}

for (const name in scores) {                    // for...in: keys of an object
    console.log(`for...in key: ${name} = ${scores[name]}`);
}

let valid = 0;
for (const m of marks) {
    if (m < 0 || m > 100) {
        console.log(`  skipping invalid mark ${m}`);
        continue;
    }
    if (m === 0) {
        console.log("  found a zero, stopping early");
        break;
    }
    valid++;
}
console.log(`valid marks before the stop: ${valid}`);

let n = 27, steps = 0;
while (n !== 1) {
    n = n % 2 === 0 ? n / 2 : 3 * n + 1;
    steps++;
}
console.log(`Collatz sequence from 27 reaches 1 in ${steps} steps`);
