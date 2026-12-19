fn main() {
    for word in ["data", "café", "नमस्ते", "🦀rust"].iter() {
        println!(
            "{:<8} bytes = {:>2}  chars = {}",
            word,
            word.len(),
            word.chars().count()
        );
    }
}
