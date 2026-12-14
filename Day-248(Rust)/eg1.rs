use std::collections::HashMap;

fn main() {
    let mut marks: HashMap<String, u32> = HashMap::new();

    marks.insert(String::from("Tarun"), 88);
    marks.insert(String::from("Aman"), 75);

    match marks.get("Tarun") {
        Some(m) => println!("Tarun: {}", m),
        None => println!("Not found"),
    }

    println!("Total students: {}", marks.len());
}
