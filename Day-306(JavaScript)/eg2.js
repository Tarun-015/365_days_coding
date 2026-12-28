function fetchUser(id) {
    return new Promise((resolve, reject) => {
        setTimeout(() => {
            if (id <= 0) reject(new Error(`no user with id ${id}`));
            else resolve({ id, name: ["Tarun", "Aman", "Riya"][id % 3] });
        }, 100);
    });
}

function fetchOrders(user) {
    return new Promise((resolve) => setTimeout(() => resolve({ user: user.name, orders: user.id * 2 }), 100));
}

fetchUser(4)
    .then((user) => {
        console.log("Got user:", user.name);
        return fetchOrders(user);        // returning a promise chains it
    })
    .then((result) => console.log("Got orders:", result))
    .then(() => fetchUser(-1))
    .catch((err) => console.log("Caught:", err.message))
    .finally(() => console.log("Done (finally always runs)"));
