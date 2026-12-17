use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::thread;

fn tokenize(text: &str, stop: &HashSet<&str>) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
                .to_lowercase()
        })
        .filter(|w| !w.is_empty() && !stop.contains(w.as_str()))
        .collect()
}

fn count_words(text: &str, stop: &HashSet<&str>) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for w in tokenize(text, stop) {
        *counts.entry(w).or_insert(0) += 1;
    }
    counts
}

fn count_parallel(docs: Vec<String>, stop: HashSet<&'static str>) -> HashMap<String, usize> {
    let total = Arc::new(Mutex::new(HashMap::new()));
    let stop = Arc::new(stop);
    let mut handles = Vec::new();

    for doc in docs {
        let total = Arc::clone(&total);
        let stop = Arc::clone(&stop);
        handles.push(thread::spawn(move || {
            let local = count_words(&doc, &stop);
            let mut shared = total.lock().unwrap();
            for (w, c) in local {
                *shared.entry(w).or_insert(0) += c;
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    Arc::try_unwrap(total).unwrap().into_inner().unwrap()
}

fn top_n(counts: &HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut heap = BinaryHeap::new();
    for (w, &c) in counts {
        heap.push(Reverse((c, Reverse(w.clone()))));
        if heap.len() > n {
            heap.pop();
        }
    }
    let mut out: Vec<(String, usize)> = heap
        .into_iter()
        .map(|Reverse((c, Reverse(w)))| (w, c))
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

fn stop_words() -> HashSet<&'static str> {
    ["the", "a", "an", "and", "of", "to", "in", "is", "for", "on", "with", "it", "as", "are", "that", "from"]
        .into_iter()
        .collect()
}

fn main() {
    let docs = vec![
        "Rust gives memory safety without a garbage collector. Safety and speed matter.".to_string(),
        "Data science needs clean data, good features and honest evaluation of models.".to_string(),
        "Machine learning models learn patterns from data; evaluation tells if models generalise.".to_string(),
        "Rust threads share data safely with Arc and Mutex. Threads make counting fast.".to_string(),
    ];

    let counts = count_parallel(docs.clone(), stop_words());

    let stop = stop_words();
    let single = count_words(&docs.join(" "), &stop);
    println!("Parallel result matches single-threaded count: {}", counts == single);

    println!("Distinct words: {}", counts.len());
    println!("Total words:    {}", counts.values().sum::<usize>());

    println!("\n===== TOP 5 WORDS =====");
    for (w, c) in top_n(&counts, 5) {
        println!("{:<10} {}", w, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_cleans_and_filters() {
        let stop = stop_words();
        assert_eq!(tokenize("The Data, the MODEL!", &stop), vec!["data", "model"]);
    }

    #[test]
    fn parallel_equals_sequential() {
        let docs = vec!["a b b c".to_string(), "b c c c".to_string(), "d".to_string()];
        let none: HashSet<&'static str> = HashSet::new();
        let par = count_parallel(docs.clone(), none.clone());
        let seq = count_words(&docs.join(" "), &none);
        assert_eq!(par, seq);
        assert_eq!(par["c"], 4);
    }

    #[test]
    fn top_n_orders_by_count() {
        let mut m = HashMap::new();
        m.insert("x".to_string(), 1);
        m.insert("y".to_string(), 5);
        m.insert("z".to_string(), 3);
        assert_eq!(top_n(&m, 2), vec![("y".to_string(), 5), ("z".to_string(), 3)]);
    }
}
