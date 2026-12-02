use std::io;

fn main() {
    let mut celsius = String::new();

    println!("Enter temperature in Celsius:");

    io::stdin()
        .read_line(&mut celsius)
        .expect("Failed to read input");

    let c: f64 = celsius.trim().parse().expect("Invalid temperature");

    let fahrenheit = (c * 9.0 / 5.0) + 32.0;

    println!("\n===== TEMPERATURE CONVERTER =====");
    println!("Celsius: {:.2} °C", c);
    println!("Fahrenheit: {:.2} °F", fahrenheit);
}