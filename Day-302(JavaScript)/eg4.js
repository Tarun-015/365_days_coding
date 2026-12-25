const order = { id: 1042, customer: "Aman", items: ["mouse", "keyboard"], total: 1650 };

const { id, customer, total: amount } = order;
console.log(`Order ${id} for ${customer}: Rs ${amount}`);

const [firstItem, ...otherItems] = order.items;
console.log("First item:", firstItem, "| others:", otherItems);

const updated = { ...order, total: 1800, status: "paid" };
console.log("Original total:", order.total, "| updated:", updated.total, updated.status);

const moreItems = [...order.items, "monitor"];
console.log("New items array:", moreItems, "| original untouched:", order.items);

const shallow = { ...order };
shallow.items.push("webcam");
console.log("Spread is a SHALLOW copy, so nested arrays are shared:", order.items);

const deep = structuredClone(order);
deep.items.push("headset");
console.log("structuredClone makes a deep copy:", order.items.length, "vs", deep.items.length);

const printOrder = ({ id, customer, total = 0 }) => `#${id} ${customer} Rs ${total}`;
console.log(printOrder(order));
