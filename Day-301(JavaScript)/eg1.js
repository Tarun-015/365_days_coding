// let can be reassigned, const cannot, var is function-scoped (avoid it)
const name = "Tarun";
let day = 301;
day = day + 1;

console.log(`Hello, ${name}! Tomorrow is day ${day}.`);

{
    let insideBlock = "only visible here";
    var leaksOut = "visible outside the block";
    console.log(insideBlock);
}
console.log(leaksOut);
console.log(typeof insideBlock); // "undefined": let stays inside its block

try {
    const pi = 3.14;
    pi = 3;                          // throws at run time
    console.log(pi);
} catch (err) {
    console.log("Cannot reassign a const:", err.constructor.name, "-", err.message);
}
