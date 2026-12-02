use std::io;

fn main() {
    let mut input = String::new();

    println!("Enter an integer:");

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let number: i32 = input.trim().parse().expect("Invalid integer");

    if number % 2 == 0 {
        println!("{} is an Even number", number);
    } else {
        println!("{} is an Odd number", number);
    }
}