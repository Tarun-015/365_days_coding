use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;

fn main() {
    let cache = Arc::new(RwLock::new(HashMap::new()));

    {
        let mut w = cache.write().unwrap();
        w.insert("model", "v3");
        w.insert("dataset", "2026-12");
    }

    let readers: Vec<_> = (0..3)
        .map(|i| {
            let c = Arc::clone(&cache);
            thread::spawn(move || {
                let r = c.read().unwrap();
                format!("reader {} sees model = {}", i, r["model"])
            })
        })
        .collect();

    let mut lines: Vec<String> = readers.into_iter().map(|h| h.join().unwrap()).collect();
    lines.sort();
    for l in lines {
        println!("{}", l);
    }
}
