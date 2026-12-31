// Streams process a file piece by piece, so memory stays flat however big the file is
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const readline = require("node:readline");
const { pipeline } = require("node:stream/promises");
const { Transform } = require("node:stream");
const zlib = require("node:zlib");

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "streams-"));
const csv = path.join(dir, "sales.csv");

async function main() {
    // 1. Write 100,000 rows through a write stream
    const out = fs.createWriteStream(csv);
    out.write("id,region,amount\n");
    const regions = ["North", "South", "East", "West"];
    for (let i = 1; i <= 100_000; i++) {
        const ok = out.write(`${i},${regions[i % 4]},${(i * 37) % 1000}\n`);
        if (!ok) await new Promise((resolve) => out.once("drain", resolve));   // respect backpressure
    }
    await new Promise((resolve) => out.end(resolve));
    console.log(`Wrote ${(fs.statSync(csv).size / 1024 / 1024).toFixed(2)} MB`);

    // 2. Read it line by line with readline (an async iterable)
    const totals = {};
    let rows = 0;
    const rl = readline.createInterface({ input: fs.createReadStream(csv), crlfDelay: Infinity });
    let header = true;
    for await (const line of rl) {
        if (header) { header = false; continue; }
        const [, region, amount] = line.split(",");
        totals[region] = (totals[region] ?? 0) + Number(amount);
        rows++;
    }
    console.log(`Read ${rows} rows. Totals:`, totals);

    // 3. A pipeline: read -> transform (keep North rows) -> gzip -> write
    const northOnly = new Transform({
        transform(chunk, _enc, done) {
            this.buffer = (this.buffer ?? "") + chunk;
            const lines = this.buffer.split("\n");
            this.buffer = lines.pop();                 // keep a partial last line for the next chunk
            done(null, lines.filter((l) => l.includes(",North,")).map((l) => l + "\n").join(""));
        },
        flush(done) {
            done(null, this.buffer && this.buffer.includes(",North,") ? this.buffer + "\n" : "");
        },
    });
    const gz = path.join(dir, "north.csv.gz");
    await pipeline(fs.createReadStream(csv), northOnly, zlib.createGzip(), fs.createWriteStream(gz));
    const northRows = zlib.gunzipSync(fs.readFileSync(gz)).toString().trim().split("\n").length;
    console.log(`Pipeline wrote ${northRows} North rows, compressed to ${(fs.statSync(gz).size / 1024).toFixed(1)} KB`);
}

main()
    .catch((err) => { console.error(err); process.exitCode = 1; })
    .finally(() => fs.rmSync(dir, { recursive: true, force: true }));
