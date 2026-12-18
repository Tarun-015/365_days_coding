use std::env;

struct Config {
    file: String,
    top: usize,
    verbose: bool,
}

fn parse_args(args: &[String]) -> Result<Config, String> {
    let mut file = None;
    let mut top = 5;
    let mut verbose = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--top" => {
                let v = args.get(i + 1).ok_or("--top needs a number")?;
                top = v.parse().map_err(|_| format!("'{}' is not a number", v))?;
                i += 1;
            }
            "--verbose" | "-v" => verbose = true,
            other if other.starts_with('-') => return Err(format!("unknown flag {}", other)),
            other => file = Some(other.to_string()),
        }
        i += 1;
    }

    Ok(Config { file: file.ok_or("missing input file")?, top, verbose })
}

fn report(label: &str, result: Result<Config, String>) {
    match result {
        Ok(c) => println!("{} -> file = {}, top = {}, verbose = {}", label, c.file, c.top, c.verbose),
        Err(e) => println!("{} -> error: {}", label, e),
    }
}

fn main() {
    let real: Vec<String> = env::args().skip(1).collect();
    if !real.is_empty() {
        report("your command line", parse_args(&real));
    }

    // Demonstration with fixed inputs
    let examples = [
        vec!["sales.csv", "--top", "3", "-v"],
        vec!["--top", "ten", "sales.csv"],
        vec!["--verbose"],
    ];
    for ex in examples.iter() {
        let args: Vec<String> = ex.iter().map(|s| s.to_string()).collect();
        report(&format!("{:?}", ex), parse_args(&args));
    }
}
