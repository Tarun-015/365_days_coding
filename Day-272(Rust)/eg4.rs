fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C {
    move |x| g(f(x))
}

fn main() {
    let mut next_id = make_counter();
    println!("ids: {} {} {}", next_id(), next_id(), next_id());

    let clean_then_len = compose(|s: &str| s.trim().to_lowercase(), |s: String| s.len());
    println!("length after cleaning: {}", clean_then_len("  Hello Rust  "));
}
