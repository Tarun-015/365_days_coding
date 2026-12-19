fn main() {
    let owned: String = String::from("Rust");
    let borrowed: &str = &owned;
    let literal: &'static str = "hello";

    let mut s = String::with_capacity(16);
    s.push_str(borrowed);
    s.push(' ');
    s += literal;

    println!("{} (len {}, capacity {})", s, s.len(), s.capacity());
}
