fn main() {
    let mut name = String::from("Tarun");

    let ref1 = &mut name;

    ref1.push_str(" Chaudhary");

    println!("{}", ref1);
}