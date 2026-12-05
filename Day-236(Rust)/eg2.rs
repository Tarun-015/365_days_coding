fn display_name(name: &String) {
    println!("Student name: {}", name);
}

fn main() {
    let name = String::from("Tarun");

    display_name(&name);

    println!("Original name: {}", name);
}