fn display_name(name: String) {
    println!("Name: {}", name);
}

fn main() {
    let name = String::from("Tarun");

    display_name(name);

    // println!("{}", name); // Error!
}