function area(width, height = width) {
    return width * height;
}

const perimeter = (w, h) => 2 * (w + h);

const describe = (shape, ...dims) => `${shape} with sides ${dims.join(" x ")}`;

console.log("area(4, 5) =", area(4, 5));
console.log("area(4) =", area(4), "(height defaults to width)");
console.log("perimeter(4, 5) =", perimeter(4, 5));
console.log(describe("box", 2, 3, 4));

const makeCounter = () => {
    let count = 0;
    return () => ++count;          // a closure remembers count
};
const next = makeCounter();
console.log("counter:", next(), next(), next());
