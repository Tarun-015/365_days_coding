fn main() {
    let name = String::from("Tarun");

    let ref1 = &name;
    let ref2 = &name;
    let ref3 = &name;

    println!("{} {} {}", ref1, ref2, ref3);
}