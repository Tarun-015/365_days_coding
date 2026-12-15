fn main() {
    let b = Box::new(5);
    let big = Box::new([0u8; 1000]);

    println!("Boxed value: {}", b);
    println!("Boxed array length: {}", big.len());
    println!("Dereferenced + 1: {}", *b + 1);
}
