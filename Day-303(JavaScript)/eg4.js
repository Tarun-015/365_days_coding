class ValidationError extends Error {
    constructor(field, message) {
        super(`${field}: ${message}`);
        this.name = "ValidationError";
        this.field = field;
    }
}

function parseAge(input) {
    const age = Number(input);
    if (input === "" || Number.isNaN(age)) throw new ValidationError("age", `'${input}' is not a number`);
    if (!Number.isInteger(age)) throw new ValidationError("age", `${age} must be a whole number`);
    if (age < 0 || age > 130) throw new ValidationError("age", `${age} is out of range`);
    return age;
}

for (const input of ["21", "abc", "-5", "", "35.5"]) {
    try {
        console.log(`'${input}' -> ${parseAge(input)}`);
    } catch (err) {
        if (err instanceof ValidationError) {
            console.log(`'${input}' -> ${err.name} (${err.message})`);
        } else {
            throw err;                       // unexpected errors should not be swallowed
        }
    }
}

function readConfig(text) {
    try {
        return JSON.parse(text);
    } catch (err) {
        console.log(`  could not parse config: ${err.message}`);
        return { mode: "default" };
    } finally {
        console.log("  (finally always runs, e.g. to close files)");
    }
}
console.log(readConfig('{"mode": "prod"}'));
console.log(readConfig("{mode: prod}"));
