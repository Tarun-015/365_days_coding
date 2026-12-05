fn calculate_length(text: &String) -> usize {
    text.len()
}

fn main() {
    let message = String::from("Hello Rust");

    let length = calculate_length(&message);

    println!("Message: {}", message);
    println!("Length: {}", length);
}