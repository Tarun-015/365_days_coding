struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn announce(&self, msg: &str) -> &'a str {
        println!("Note: {}", msg);
        self.part
    }
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first = novel.split('.').next().unwrap();

    let ex = Excerpt { part: first };
    println!("Excerpt: {}", ex.announce("reading the first sentence"));
}
