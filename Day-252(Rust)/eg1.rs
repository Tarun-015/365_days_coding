fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

fn main() {
    let s1 = String::from("machine learning");
    let s2 = String::from("rust");

    println!("Longest: {}", longest(&s1, &s2));
}
