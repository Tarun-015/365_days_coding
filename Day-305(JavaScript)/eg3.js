class Shape {
    constructor(name) {
        this.name = name;
    }
    area() {
        throw new Error(`${this.constructor.name} must implement area()`);
    }
    describe() {
        return `${this.name} with area ${this.area().toFixed(2)}`;
    }
}

class Circle extends Shape {
    constructor(r) {
        super("Circle");                  // must call super before using this
        this.r = r;
    }
    area() {
        return Math.PI * this.r ** 2;
    }
}

class Rectangle extends Shape {
    constructor(w, h) {
        super("Rectangle");
        this.w = w;
        this.h = h;
    }
    area() {
        return this.w * this.h;
    }
}

class Square extends Rectangle {
    constructor(side) {
        super(side, side);
        this.name = "Square";
    }
}

const shapes = [new Circle(1.5), new Rectangle(3, 4), new Square(2.5)];
for (const s of shapes) console.log(s.describe());   // polymorphism

console.log("Square is a Rectangle?", shapes[2] instanceof Rectangle, "| a Shape?", shapes[2] instanceof Shape);
try {
    new Shape("Blob").describe();
} catch (err) {
    console.log("Base class error:", err.message);
}
