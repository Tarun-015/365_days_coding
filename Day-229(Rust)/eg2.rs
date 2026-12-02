fn main() {
    let number = 5;

    match number {
        1 | 2 | 3 => println!("Small number"),
        4 | 5 | 6 => println!("Medium number"),
        7 | 8 | 9 => println!("Large number"),
        _ => println!("Out of range"),
    }
}