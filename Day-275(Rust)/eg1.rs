use std::env;

// Try:  ./eg1 data.csv --verbose
fn main() {
    let args: Vec<String> = env::args().collect();

    println!("Program: {}", args[0]);
    println!("Number of arguments: {}", args.len() - 1);
    for (i, a) in args.iter().enumerate().skip(1) {
        println!("  arg {}: {}", i, a);
    }
}
