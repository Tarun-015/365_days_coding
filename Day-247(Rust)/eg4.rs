fn main() {
    let nums = vec![3, 8, 1, 9, 4, 6];

    let evens: Vec<i32> = nums.iter().filter(|n| *n % 2 == 0).cloned().collect();
    let squares: Vec<i32> = nums.iter().map(|n| n * n).collect();
    let max = nums.iter().max();

    println!("Evens: {:?}", evens);
    println!("Squares: {:?}", squares);
    println!("Max: {:?}", max);
}
