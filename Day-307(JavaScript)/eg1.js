// CommonJS: require() loads a module; module.exports defines what it shares
const { mean, median, std } = require("./stats_utils");
const os = require("node:os");          // built-in modules use the node: prefix

const sales = [120, 340, 90, 410, 275, 600, 150];
console.log(`mean ${mean(sales).toFixed(1)}, median ${median(sales)}, sd ${std(sales).toFixed(1)}`);

console.log(`Running on ${os.platform()} with ${os.cpus().length} CPU core(s), Node ${process.version}`);
console.log("This file's folder:", __dirname.split(/[\\/]/).slice(-1)[0]);
