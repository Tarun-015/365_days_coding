#[derive(Debug)]
struct Student {
    name: &'static str,
    marks: f64,
    age: u32,
}

fn main() {
    let mut students = vec![
        Student { name: "Tarun", marks: 91.5, age: 21 },
        Student { name: "Aman", marks: 74.0, age: 22 },
        Student { name: "Riya", marks: 91.5, age: 20 },
        Student { name: "Kabir", marks: 66.0, age: 21 },
    ];

    // f64 has no total order, so use partial_cmp (or total_cmp)
    students.sort_by(|a, b| b.marks.total_cmp(&a.marks).then(a.age.cmp(&b.age)));

    for s in &students {
        println!("{:<6} {:>5}  age {}", s.name, s.marks, s.age);
    }
}
