fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        x if x % 2 == 0 => "positive even",
        _ => "positive odd",
    }
}

fn main() {
    for n in [-4, 0, 7, 12].iter() {
        println!("{} is {}", n, classify(*n));
    }
}
