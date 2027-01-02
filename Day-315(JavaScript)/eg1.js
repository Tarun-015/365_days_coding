const { EventEmitter } = require("node:events");

class OrderService extends EventEmitter {
    place(order) {
        // ... save the order ...
        this.emit("placed", order);              // listeners run synchronously, in order, right here
        return order.id;
    }
}

const orders = new OrderService();
orders.on("placed", (o) => console.log(`  email: confirmation for order ${o.id} to ${o.email}`));
orders.on("placed", (o) => console.log(`  stock: reserve ${o.qty} x ${o.item}`));
orders.once("placed", (o) => console.log(`  analytics: first order of the day is ${o.id}`));
orders.prependListener("placed", (o) => console.log(`  audit: order ${o.id} received`));

console.log("Placing order 101:");
orders.place({ id: 101, item: "laptop", qty: 1, email: "a@x.com" });
console.log("Placing order 102 (the once-listener is gone):");
orders.place({ id: 102, item: "mouse", qty: 2, email: "b@x.com" });

// Removing a listener needs a reference to the same function
const sms = (o) => console.log(`  sms: order ${o.id}`);
orders.on("placed", sms);
console.log("Listeners for 'placed':", orders.listenerCount("placed"));
orders.off("placed", sms);
console.log("After off():", orders.listenerCount("placed"));
console.log("Event names:", orders.eventNames());

// emit returns whether anyone was listening
console.log("emit('cancelled') had listeners?", orders.emit("cancelled", { id: 1 }));
