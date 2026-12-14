fn first_word(s: &str) -> &str {
    for (i, ch) in s.char_indices() {
        if ch == ' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let sentence = String::from("Data Science with Rust");

    println!("First word: {}", first_word(&sentence));
    println!("First word: {}", first_word("Hello"));
}
