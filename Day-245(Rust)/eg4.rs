fn main() {
    let good: Result<i32, String> = Ok(10);
    let bad: Result<i32, String> = Err(String::from("failed"));

    println!("{}", good.clone().unwrap_or(0));
    println!("{}", bad.clone().unwrap_or(0));
    println!("is_ok: {}, is_err: {}", good.is_ok(), bad.is_err());
}
