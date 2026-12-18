use std::env;
use std::process;

fn run(args: &[String]) -> Result<f64, String> {
    if args.is_empty() {
        return Err(String::from("usage: eg4 <numbers...>"));
    }
    let nums: Result<Vec<f64>, _> = args.iter().map(|a| a.parse::<f64>()).collect();
    let nums = nums.map_err(|e| format!("bad number: {}", e))?;
    Ok(nums.iter().sum::<f64>() / nums.len() as f64)
}

// Try:  ./eg4 4 8 15 16 23 42      or   ./eg4 4 x
fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("No arguments given, using a demo list.");
        args = ["4", "8", "15", "16", "23", "42"].iter().map(|s| s.to_string()).collect();
    }

    match run(&args) {
        Ok(mean) => println!("Mean = {:.3}", mean),
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    }
}
