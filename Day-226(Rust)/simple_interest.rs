use std::io;

fn main() {
    let mut principal = String::new();
    let mut rate = String::new();
    let mut time = String::new();

    println!("Enter principal amount:");
    io::stdin()
        .read_line(&mut principal)
        .expect("Input error");

    println!("Enter annual interest rate (%):");
    io::stdin()
        .read_line(&mut rate)
        .expect("Input error");

    println!("Enter time (in years):");
    io::stdin()
        .read_line(&mut time)
        .expect("Input error");

    let p: f64 = principal.trim().parse().expect("Invalid principal");
    let r: f64 = rate.trim().parse().expect("Invalid rate");
    let t: f64 = time.trim().parse().expect("Invalid time");

    let si = (p * r * t) / 100.0;
    let total_amount = p + si;

    println!("\n===== SIMPLE INTEREST REPORT =====");
    println!("Principal: {:.2}", p);
    println!("Rate: {:.2}%", r);
    println!("Time: {:.2} years", t);
    println!("Simple Interest: {:.2}", si);
    println!("Total Amount: {:.2}", total_amount);
}