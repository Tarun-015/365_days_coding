use std::io;

fn main() {
    let mut num1 = String::new();
    let mut num2 = String::new();

    println!("Enter first number:");
    io::stdin()
        .read_line(&mut num1)
        .expect("Failed to read input");

    println!("Enter second number:");
    io::stdin()
        .read_line(&mut num2)
        .expect("Failed to read input");

    let a: f64 = num1.trim().parse().expect("Invalid number");
    let b: f64 = num2.trim().parse().expect("Invalid number");

    println!("\n===== CALCULATOR =====");

    println!("Addition: {}", a + b);
    println!("Subtraction: {}", a - b);
    println!("Multiplication: {}", a * b);

    if b != 0.0 {
        println!("Division: {}", a / b);
    } else {
        println!("Division: Cannot divide by zero");
    }
}