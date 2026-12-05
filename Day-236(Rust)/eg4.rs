fn update_name(name: &mut String) {
    name.push_str(" Chaudhary");
}

fn main() {
    let mut name = String::from("Tarun");

    update_name(&mut name);

    println!("Updated name: {}", name);
}