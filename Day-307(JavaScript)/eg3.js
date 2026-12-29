const fs = require("node:fs/promises");
const path = require("node:path");
const os = require("node:os");

async function main() {
    const dir = await fs.mkdtemp(path.join(os.tmpdir(), "day307-"));
    try {
        const file = path.join(dir, "data", "report.json");
        await fs.mkdir(path.dirname(file), { recursive: true });

        const report = { day: 307, topics: ["modules", "fs", "path"], created: new Date().toISOString().slice(0, 10) };
        await fs.writeFile(file, JSON.stringify(report, null, 2));
        await fs.appendFile(path.join(dir, "data", "log.txt"), "report written\n");

        const loaded = JSON.parse(await fs.readFile(file, "utf8"));
        console.log("Read back:", loaded);

        const entries = await fs.readdir(path.join(dir, "data"));
        for (const name of entries) {
            const { size } = await fs.stat(path.join(dir, "data", name));
            console.log(`  ${name.padEnd(12)} ${size} bytes, extension '${path.extname(name)}'`);
        }

        console.log("path.join:", path.join("data", "raw", "..", "clean", "sales.csv"));
        console.log("path.parse:", path.parse("/home/tarun/projects/model.pkl"));

        try {
            await fs.readFile(path.join(dir, "missing.txt"), "utf8");
        } catch (err) {
            console.log("Missing file error code:", err.code);
        }
    } finally {
        await fs.rm(dir, { recursive: true, force: true });
    }
}

main();
