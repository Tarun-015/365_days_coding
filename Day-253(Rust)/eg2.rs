fn main() {
    let threshold = 50;
    let is_pass = |marks: u32| marks >= threshold;

    for m in [35, 50, 78].iter() {
        println!("{} -> pass: {}", m, is_pass(*m));
    }

    let mut count = 0;
    let mut increment = || count += 1;
    increment();
    increment();
    println!("Count: {}", count);
}
