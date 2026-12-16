#[derive(Debug, Clone, PartialEq, Default)]
struct Settings {
    verbose: bool,
    retries: u32,
    name: String,
}

fn main() {
    let a = Settings::default();
    let mut b = a.clone();
    b.retries = 3;

    println!("{:?}", a);
    println!("{:?}", b);
    println!("Equal: {}", a == b);
}
