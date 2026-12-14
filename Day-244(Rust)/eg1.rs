fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    match divide(10.0, 2.0) {
        Some(v) => println!("Result: {}", v),
        None => println!("Cannot divide by zero"),
    }

    match divide(5.0, 0.0) {
        Some(v) => println!("Result: {}", v),
        None => println!("Cannot divide by zero"),
    }
}
