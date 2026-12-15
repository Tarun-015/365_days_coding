// Elision: one input reference -> output gets its lifetime automatically.
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

// 'static: lives for the whole program.
fn greeting() -> &'static str {
    "Hello from a static string"
}

fn main() {
    let text = String::from("lifetimes keep references valid");

    println!("{}", first_word(&text));
    println!("{}", greeting());
}
