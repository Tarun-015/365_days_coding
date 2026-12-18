use std::env;

fn main() {
    let level = env::var("LOG_LEVEL").unwrap_or_else(|_| String::from("info"));
    let workers: usize = env::var("WORKERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4);

    println!("Log level: {}", level);
    println!("Workers: {}", workers);

    match env::var("HOME") {
        Ok(home) => println!("HOME is set ({} characters)", home.len()),
        Err(_) => println!("HOME is not set"),
    }
}
