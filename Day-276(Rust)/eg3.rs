fn first_n_chars(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((byte_idx, _)) => &s[..byte_idx],
        None => s,
    }
}

fn main() {
    let s = "naïve café";

    println!("First 4 chars: {}", first_n_chars(s, 4));
    println!("Is byte 3 a char boundary? {}", s.is_char_boundary(3));
    println!("Is byte 4 a char boundary? {}", s.is_char_boundary(4));

    // &s[0..3] would panic here: byte 3 is inside 'ï'
    println!("Safe get(0..3): {:?}", s.get(0..3));
    println!("Safe get(0..4): {:?}", s.get(0..4));
}
