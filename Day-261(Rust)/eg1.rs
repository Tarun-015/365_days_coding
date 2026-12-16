use std::fs;

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("day261_notes.txt");

    fs::write(&path, "Rust file I/O\nDay 261\n")?;
    let content = fs::read_to_string(&path)?;

    println!("File contents:\n{}", content);
    fs::remove_file(&path)?;
    Ok(())
}
