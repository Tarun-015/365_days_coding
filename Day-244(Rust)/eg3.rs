fn find_student(id: u32) -> Option<String> {
    match id {
        1 => Some(String::from("Tarun")),
        2 => Some(String::from("Aman")),
        _ => None,
    }
}

fn main() {
    let a = find_student(1).unwrap_or(String::from("Unknown"));
    let b = find_student(9).unwrap_or(String::from("Unknown"));

    println!("{} | {}", a, b);
}
