class BankAccount {
    #balance = 0;                         // private: not reachable from outside
    #history = [];
    static #count = 0;

    constructor(owner) {
        this.owner = owner;
        BankAccount.#count++;
    }

    deposit(amount) {
        this.#validate(amount);
        this.#balance += amount;
        this.#history.push(`+${amount}`);
    }

    withdraw(amount) {
        this.#validate(amount);
        if (amount > this.#balance) throw new Error(`insufficient funds: balance is ${this.#balance}`);
        this.#balance -= amount;
        this.#history.push(`-${amount}`);
    }

    #validate(amount) {                   // private method
        if (!Number.isFinite(amount) || amount <= 0) throw new Error(`invalid amount: ${amount}`);
    }

    get balance() {
        return this.#balance;
    }

    get history() {
        return [...this.#history];        // a copy, so callers cannot edit it
    }

    static get count() {
        return BankAccount.#count;
    }
}

const acc = new BankAccount("Tarun");
acc.deposit(5000);
acc.withdraw(1200);
for (const bad of [() => acc.withdraw(10000), () => acc.deposit(-5)]) {
    try { bad(); } catch (err) { console.log("Rejected:", err.message); }
}

console.log(`${acc.owner} has ${acc.balance}; history ${acc.history.join(" ")}`);
acc.balance = 1e9;                        // no setter, so this does nothing (throws in strict mode)
console.log("After trying to set balance directly:", acc.balance);
console.log("Private field visible from outside?", Object.keys(acc));
console.log("Accounts created:", BankAccount.count);
