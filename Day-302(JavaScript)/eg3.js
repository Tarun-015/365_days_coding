const student = {
    name: "Tarun",
    course: "BS Data Science",
    marks: { maths: 88, stats: 92, python: 95 },
    average() {
        const vals = Object.values(this.marks);
        return vals.reduce((a, b) => a + b, 0) / vals.length;
    },
};

console.log(student.name, "studies", student.course);
console.log("Stats mark:", student.marks.stats, " Also via brackets:", student["marks"]["maths"]);
console.log("Average:", student.average().toFixed(1));

student.city = "Bengaluru";
console.log("Keys:", Object.keys(student));

for (const [subject, mark] of Object.entries(student.marks)) {
    console.log(`  ${subject.padEnd(7)} ${mark}`);
}

const json = JSON.stringify(student.marks);
console.log("As JSON:", json);
console.log("Parsed back:", JSON.parse(json).python);
console.log("Optional chaining for missing data:", student.address?.pincode ?? "no address");
