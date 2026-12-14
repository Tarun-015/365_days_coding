fn main() {
    let mut s = String::from("  rust");

    s.push_str(" programming  ");

    println!("[{}]", s);
    println!("[{}]", s.trim());
    println!("{}", s.trim().to_uppercase());

    for part in s.trim().split(' ') {
        println!("- {}", part);
    }
}
