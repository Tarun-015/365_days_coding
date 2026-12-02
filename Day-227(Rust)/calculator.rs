use std::io;

fn main() {
    let mut choice = String::new();
    let mut num1 = String::new();
    let mut num2 = String::new();

    println!("===== CALCULATOR =====");
    println!("1. Addition");
    println!("2. Subtraction");
    println!("3. Multiplication");
    println!("4. Division");

    println!("\nEnter your choice:");
    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to read choice");

    println!("Enter first number:");
    io::stdin()
        .read_line(&mut num1)
        .expect("Failed to read number");

    println!("Enter second number:");
    io::stdin()
        .read_line(&mut num2)
        .expect("Failed to read number");

    let choice: u32 = choice.trim().parse().expect("Invalid choice");
    let a: f64 = num1.trim().parse().expect("Invalid number");
    let b: f64 = num2.trim().parse().expect("Invalid number");

    println!("\n===== RESULT =====");

    match choice {
        1 => println!("Addition: {}", a + b),
        2 => println!("Subtraction: {}", a - b),
        3 => println!("Multiplication: {}", a * b),
        4 => {
            if b != 0.0 {
                println!("Division: {}", a / b);
            } else {
                println!("Error: Cannot divide by zero!");
            }
        }
        _ => println!("Invalid choice! Please select 1 to 4."),
    }
}