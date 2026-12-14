fn main() {
    let v = vec![1, 2, 3, 4, 5];

    let third = v[2];
    println!("Third: {}", third);

    match v.get(10) {
        Some(x) => println!("Found {}", x),
        None => println!("No element at index 10"),
    }
}
