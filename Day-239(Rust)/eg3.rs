fn main() {
    let marks = [78, 85, 92, 64, 88];

    let first_three = &marks[0..3];

    println!("First three: {:?}", first_three);
    println!("Length: {}", first_three.len());
}
