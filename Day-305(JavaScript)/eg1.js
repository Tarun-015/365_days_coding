class Student {
    constructor(name, marks = []) {
        this.name = name;
        this.marks = marks;
    }

    addMark(mark) {
        this.marks.push(mark);
        return this;                      // returning this allows chaining
    }

    average() {
        if (this.marks.length === 0) return 0;
        return this.marks.reduce((a, b) => a + b, 0) / this.marks.length;
    }

    toString() {
        return `${this.name}: ${this.marks.length} marks, average ${this.average().toFixed(1)}`;
    }
}

const tarun = new Student("Tarun", [88, 92]);
tarun.addMark(95).addMark(81);
console.log(String(tarun));
console.log("instanceof Student:", tarun instanceof Student);
console.log("typeof a class:", typeof Student, "(classes are special functions)");
