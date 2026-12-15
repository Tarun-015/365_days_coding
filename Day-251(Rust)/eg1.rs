fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut max = items[0];
    for &item in items {
        if item > max {
            max = item;
        }
    }
    max
}

fn main() {
    println!("Largest int: {}", largest(&[3, 9, 2, 7]));
    println!("Largest float: {}", largest(&[1.5, 0.2, 8.9]));
    println!("Largest char: {}", largest(&['r', 'u', 's', 't']));
}
