fn simple_interest(
    principal: f64,
    rate: f64,
    time: f64
) -> f64 {
    (principal * rate * time) / 100.0
}

fn main() {
    let result = simple_interest(10000.0, 5.0, 2.0);

    println!("Simple Interest: {:.2}", result);
}