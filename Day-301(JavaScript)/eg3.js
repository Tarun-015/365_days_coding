const item = "Laptop";
const price = 55000;
const qty = 2;

console.log(`${qty} x ${item} = Rs ${price * qty}`);
console.log(`Total with 18% GST: Rs ${(price * qty * 1.18).toFixed(2)}`);
console.log(`Formatted: ${(price * qty).toLocaleString("en-IN", { style: "currency", currency: "INR" })}`);

const report = `
Order summary
  item:  ${item}
  units: ${qty}
  paid:  ${qty > 1 ? "in full" : "partially"}
`;
console.log(report);

console.log("Number methods:", Math.round(4.6), Math.floor(4.6), Math.max(3, 9, 1), (7 / 3).toFixed(3));
console.log("Floating point:", 0.1 + 0.2, "=== 0.3 ?", 0.1 + 0.2 === 0.3);
console.log("Safe comparison:", Math.abs(0.1 + 0.2 - 0.3) < Number.EPSILON);
