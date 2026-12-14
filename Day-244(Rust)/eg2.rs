fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    if let Some(first) = numbers.first() {
        println!("First: {}", first);
    }

    if let Some(x) = numbers.get(10) {
        println!("Found: {}", x);
    } else {
        println!("Index 10 does not exist");
    }
}
