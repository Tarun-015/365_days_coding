use std::fs;

fn main() {
    match fs::read_to_string("this_file_does_not_exist.txt") {
        Ok(text) => println!("{}", text),
        Err(e) => println!("Could not read file: {} ({:?})", e, e.kind()),
    }
}
