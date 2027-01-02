const { EventEmitter } = require("node:events");

// 1. An 'error' event with no listener crashes the process
const uploader = new EventEmitter();
try {
    uploader.emit("error", new Error("disk full"));
} catch (err) {
    console.log("Unhandled 'error' event threw:", err.message);
}
uploader.on("error", (err) => console.log("Handled 'error' event:", err.message));
uploader.emit("error", new Error("disk full again"));

// 2. A listener that throws stops the listeners after it
const bus = new EventEmitter();
bus.on("tick", () => console.log("  listener 1 ran"));
bus.on("tick", () => { throw new Error("listener 2 broke"); });
bus.on("tick", () => console.log("  listener 3 ran"));
try { bus.emit("tick"); } catch (err) { console.log("  emit threw:", err.message, "(listener 3 never ran)"); }

// 3. Leaks: adding a listener on every request without removing it
// Node prints a MaxListenersExceededWarning to stderr when the 11th listener is added
const socket = new EventEmitter();
for (let request = 1; request <= 11; request++) {
    socket.on("data", () => {});                  // bug: a new listener per request, never removed
}
setImmediate(() => {
    console.log("Listeners piled up:", socket.listenerCount("data"));
    socket.removeAllListeners("data");
    console.log("After removeAllListeners:", socket.listenerCount("data"));
});
