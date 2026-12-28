const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function fetchPrice(symbol) {
    await sleep(50 + Math.floor(Math.random() * 50));
    if (symbol === "XXX") throw new Error(`unknown symbol ${symbol}`);
    return { symbol, price: Number((100 + symbol.length * 37.5).toFixed(2)) };
}

async function main() {
    const start = Date.now();
    const a = await fetchPrice("INFY");
    const b = await fetchPrice("TCS");
    console.log("Sequential:", a, b, `(${Date.now() - start} ms, one after another)`);

    try {
        await fetchPrice("XXX");
    } catch (err) {
        console.log("try/catch works with await:", err.message);
    }

    for (const s of ["HDFC", "WIPRO"]) {
        const { price } = await fetchPrice(s);
        console.log(`  ${s}: ${price}`);
    }
}

main().then(() => console.log("main() finished"));
