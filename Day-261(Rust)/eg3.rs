use std::fs::{self, OpenOptions};
use std::io::Write;

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("day261_log.txt");
    fs::write(&path, "started\n")?;

    for step in 1..=3 {
        let mut f = OpenOptions::new().append(true).open(&path)?;
        writeln!(f, "epoch {} done", step)?;
    }

    print!("{}", fs::read_to_string(&path)?);
    fs::remove_file(&path)?;
    Ok(())
}
