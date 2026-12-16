fn checked_ratio(a: i32, b: i32) -> Result<f64, String> {
    if b == 0 {
        return Err(String::from("division by zero"));
    }
    Ok(a as f64 / b as f64)
}

fn main() {
    let r = checked_ratio(10, 0)
        .map(|v| v * 100.0)
        .map_err(|e| format!("could not compute percentage: {}", e));
    println!("{:?}", r);

    let fallback = checked_ratio(10, 0).unwrap_or_else(|_| 0.0);
    println!("Fallback: {}", fallback);

    let pct = checked_ratio(3, 4).map(|v| v * 100.0);
    println!("{:?}", pct);
}
