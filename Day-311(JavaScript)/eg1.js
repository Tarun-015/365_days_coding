// Any object with a [Symbol.iterator]() method works with for...of, spread and destructuring
class Range {
    constructor(start, end, step = 1) {
        if (step <= 0) throw new RangeError("step must be positive");
        Object.assign(this, { start, end, step });
    }
    [Symbol.iterator]() {
        let current = this.start;
        const { end, step } = this;
        return {
            next() {
                if (current >= end) return { value: undefined, done: true };
                const value = current;
                current += step;
                return { value, done: false };
            },
        };
    }
}

const r = new Range(0, 10, 3);
console.log("Spread:", [...r]);
const [first, second] = r;
console.log("Destructured:", first, second);
console.log("Iterated twice (a fresh iterator each time):", [...r].length, [...r].length);

// Driving an iterator by hand shows what for...of does internally
const it = new Range(1, 3)[Symbol.iterator]();
console.log(it.next(), it.next(), it.next());

// Built-ins are iterable too
for (const [i, ch] of [..."node"].entries()) console.log(`  char ${i}: ${ch}`);
