use std::collections::HashMap;

fn main() {
    let text = "data science and machine learning and data engineering";

    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut result: Vec<_> = counts.into_iter().collect();
    result.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));

    for (word, n) in result {
        println!("{}: {}", word, n);
    }
}
