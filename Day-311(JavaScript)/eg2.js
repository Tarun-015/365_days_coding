// Generators pause at each yield, so values are produced only when asked for
function* naturals(start = 1) {
    for (let n = start; ; n++) yield n;          // infinite, but lazy
}

function* take(iterable, count) {
    if (count <= 0) return;
    for (const x of iterable) {
        yield x;
        if (--count === 0) return;
    }
}

function* filter(iterable, predicate) {
    for (const x of iterable) if (predicate(x)) yield x;
}

function* map(iterable, fn) {
    for (const x of iterable) yield fn(x);
}

const isPrime = (n) => {
    if (n < 2) return false;
    for (let d = 2; d * d <= n; d++) if (n % d === 0) return false;
    return true;
};

const firstPrimesSquared = take(map(filter(naturals(), isPrime), (p) => p * p), 8);
console.log("First 8 primes squared:", [...firstPrimesSquared]);

// Lazy evaluation: only as many numbers are checked as needed
let checked = 0;
const counted = filter(naturals(), (n) => { checked++; return n % 7 === 0; });
console.log("First 3 multiples of 7:", [...take(counted, 3)], "| numbers checked:", checked);

// yield* delegates to another iterable
function* flatten(arr) {
    for (const x of arr) Array.isArray(x) ? yield* flatten(x) : yield x;
}
console.log("Flattened:", [...flatten([1, [2, [3, [4]], 5]])]);

// Values can also be sent into a generator
function* runningAverage() {
    let total = 0, count = 0, avg = 0;
    for (;;) {
        const x = yield avg;
        total += x; count++; avg = total / count;
    }
}
const avg = runningAverage();
avg.next();                                        // start it
console.log("Running average:", [10, 20, 60].map((x) => avg.next(x).value));
