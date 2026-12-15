fn apply<F: Fn(i32) -> i32>(f: F, value: i32) -> i32 {
    f(value)
}

fn apply_twice<F: FnMut()>(mut f: F) {
    f();
    f();
}

fn consume<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn main() {
    println!("{}", apply(|x| x * 10, 5));

    let mut calls = 0;
    apply_twice(|| calls += 1);
    println!("Called {} times", calls);

    let name = String::from("Tarun");
    println!("{}", consume(move || name + " says hi"));
}
