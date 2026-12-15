fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let outer = String::from("long string is long");
    let result;

    {
        let inner = String::from("xyz");
        let r = longest(&outer, &inner);
        println!("Inside the block: {}", r);
        result = outer.as_str();
    }

    // `r` could not be used here: `inner` has been dropped.
    println!("Outside the block: {}", result);
}
