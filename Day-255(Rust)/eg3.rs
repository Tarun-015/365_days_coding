fn main() {
    let nums: Vec<i32> = (1..=10).collect();

    let even_sum: i32 = nums.iter().filter(|&&n| n % 2 == 0).sum();
    let count_big = nums.iter().filter(|&&n| n > 6).count();
    let product = nums.iter().take(5).fold(1, |acc, &n| acc * n);
    let any_neg = nums.iter().any(|&n| n < 0);

    println!("Sum of evens: {}", even_sum);
    println!("Count > 6: {}", count_big);
    println!("Product of first 5: {}", product);
    println!("Any negative: {}", any_neg);
}
