fn main() {
    let raw = "  Machine Learning,  DATA science ,rust  ";

    let cleaned: Vec<String> = raw
        .split(',')
        .map(|t| t.trim().to_lowercase().replace(' ', "_"))
        .collect();
    println!("{:?}", cleaned);

    let title: String = "hello world from rust"
        .split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    println!("{}", title);

    let reversed: String = "stressed".chars().rev().collect();
    println!("{}", reversed);
    println!("{:>10}|{:<10}|{:^10}|", "right", "left", "centre");
}
