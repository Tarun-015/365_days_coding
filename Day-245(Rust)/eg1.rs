fn main() {
    let inputs = ["25", "abc"];

    for s in inputs.iter() {
        match s.parse::<i32>() {
            Ok(n) => println!("Parsed: {}", n),
            Err(e) => println!("Error parsing '{}': {}", s, e),
        }
    }
}
