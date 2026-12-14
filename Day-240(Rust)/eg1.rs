struct Student {
    name: String,
    age: u32,
    marks: f64,
}

fn main() {
    let s1 = Student {
        name: String::from("Tarun"),
        age: 21,
        marks: 88.5,
    };

    println!("{} is {} years old and scored {}", s1.name, s1.age, s1.marks);
}
