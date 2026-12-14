fn main() {
    let mut scores = vec![70, 85, 90];

    for s in scores.iter_mut() {
        *s += 5;
    }

    let total: i32 = scores.iter().sum();
    let avg = total as f64 / scores.len() as f64;

    println!("{:?}, average = {:.2}", scores, avg);
}
