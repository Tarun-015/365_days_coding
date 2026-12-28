class Temperature {
    constructor(celsius) {
        this.celsius = celsius;
    }

    get fahrenheit() {
        return this.celsius * 9 / 5 + 32;
    }

    set fahrenheit(f) {
        this.celsius = (f - 32) * 5 / 9;
    }

    static fromFahrenheit(f) {
        const t = new Temperature(0);
        t.fahrenheit = f;
        return t;
    }

    static compare(a, b) {
        return a.celsius - b.celsius;
    }
}

const t = new Temperature(37);
console.log(`${t.celsius} C = ${t.fahrenheit} F`);   // getter: no parentheses
t.fahrenheit = 212;                                   // setter
console.log(`After setting 212 F: ${t.celsius} C`);

const readings = [new Temperature(30), Temperature.fromFahrenheit(50), new Temperature(-5)];
readings.sort(Temperature.compare);
console.log("Sorted:", readings.map((r) => `${r.celsius.toFixed(1)} C`).join(", "));
