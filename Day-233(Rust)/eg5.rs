fn calculate(a: i32, b: i32) -> (i32, i32, i32) {
    let sum = a + b;
    let difference = a - b;
    let product = a * b;

    (sum, difference, product)
}

fn main() {
    let (sum, difference, product) = calculate(20, 10);

    println!("Sum: {}", sum);
    println!("Difference: {}", difference);
    println!("Product: {}", product);
}