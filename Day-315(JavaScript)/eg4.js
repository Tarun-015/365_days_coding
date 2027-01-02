const { EventEmitter } = require("node:events");

// An observable store: state changes notify subscribers, and subscribe() returns an unsubscribe function
function createStore(initial) {
    let state = initial;
    const events = new EventEmitter();
    return {
        get: () => state,
        set(patch) {
            const prev = state;
            state = { ...state, ...patch };
            for (const key of Object.keys(patch)) {
                if (prev[key] !== state[key]) events.emit(`change:${key}`, state[key], prev[key]);
            }
            events.emit("change", state, prev);
        },
        subscribe(event, fn) {
            events.on(event, fn);
            return () => events.off(event, fn);
        },
    };
}

const cart = createStore({ items: 0, total: 0, coupon: null });
const stopBadge = cart.subscribe("change:items", (now, before) => console.log(`  badge: ${before} -> ${now} items`));
cart.subscribe("change:total", (now) => now >= 1000 && console.log(`  free delivery unlocked at Rs.${now}`));
cart.subscribe("change", (s) => console.log("  saved:", JSON.stringify(s)));

cart.set({ items: 1, total: 499 });
cart.set({ items: 3, total: 1297 });
cart.set({ coupon: null });                          // nothing actually changed, so only 'change' fires
stopBadge();
cart.set({ items: 4, total: 1796 });                 // the badge listener is gone

// A tiny typed event bus: reject events that are not declared, a common source of silent bugs
class TypedBus extends EventEmitter {
    constructor(allowed) { super(); this.allowed = new Set(allowed); }
    emit(name, ...args) {
        if (!this.allowed.has(name) && name !== "error") throw new Error(`Unknown event '${name}'`);
        return super.emit(name, ...args);
    }
}
const bus = new TypedBus(["user:signup", "user:login"]);
bus.on("user:signup", (u) => console.log("\nWelcome mail to", u));
bus.emit("user:signup", "riya@example.com");
try { bus.emit("user:singup", "typo@example.com"); } catch (err) { console.log("Caught typo:", err.message); }
