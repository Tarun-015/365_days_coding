fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_scaler(factor: f64) -> impl Fn(f64) -> f64 {
    move |x| x * factor
}

fn main() {
    let add5 = make_adder(5);
    let to_percent = make_scaler(100.0);

    println!("{}", add5(10));
    println!("{}%", to_percent(0.874));
}
