fn main() {
    let sorted = vec![2, 5, 8, 12, 16, 23, 38, 56, 72, 91];

    for target in [23, 40].iter() {
        match sorted.binary_search(target) {
            Ok(i) => println!("{} found at index {}", target, i),
            Err(i) => println!("{} not found; it would be inserted at index {}", target, i),
        }
    }

    let first_big = sorted.partition_point(|&x| x < 50);
    println!("First value >= 50 is at index {} ({})", first_big, sorted[first_big]);
}
