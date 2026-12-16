use std::fs::File;
use std::io::{BufRead, BufReader, Write};

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("day261_scores.txt");

    let mut file = File::create(&path)?;
    for (name, score) in [("Tarun", 91), ("Aman", 74), ("Riya", 82)].iter() {
        writeln!(file, "{},{}", name, score)?;
    }

    let reader = BufReader::new(File::open(&path)?);
    for (i, line) in reader.lines().enumerate() {
        println!("Line {}: {}", i + 1, line?);
    }

    std::fs::remove_file(&path)?;
    Ok(())
}
