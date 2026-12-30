const sales = [
    { region: "North", product: "Laptop", amount: 55000 },
    { region: "South", product: "Mouse", amount: 450 },
    { region: "North", product: "Monitor", amount: 9500 },
    { region: "South", product: "Laptop", amount: 54000 },
    { region: "West", product: "Keyboard", amount: 1200 },
    { region: "North", product: "Mouse", amount: 499 },
];

// Node 21+ (and modern browsers) have Object.groupBy
if (typeof Object.groupBy === "function") {
    const byRegion = Object.groupBy(sales, (s) => s.region);
    console.log("Groups:", Object.keys(byRegion));
}

// Works everywhere: group and aggregate with reduce
const summary = sales.reduce((acc, { region, amount }) => {
    acc[region] ??= { orders: 0, revenue: 0 };
    acc[region].orders += 1;
    acc[region].revenue += amount;
    return acc;
}, {});

const table = Object.entries(summary)
    .map(([region, s]) => ({ region, ...s, avg: Math.round(s.revenue / s.orders) }))
    .sort((a, b) => b.revenue - a.revenue);
console.table(table);

const total = sales.reduce((t, s) => t + s.amount, 0);
for (const row of table) {
    console.log(`${row.region.padEnd(6)} ${((100 * row.revenue) / total).toFixed(1).padStart(5)}% of revenue`);
}
