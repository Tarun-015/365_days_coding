use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for id in 1..=3 {
        let tx = tx.clone();
        thread::spawn(move || {
            let result = id * id;
            tx.send((id, result)).unwrap();
        });
    }
    drop(tx); // close the original sender so the loop below can end

    let mut results: Vec<(i32, i32)> = rx.iter().collect();
    results.sort();
    for (id, r) in results {
        println!("worker {} -> {}", id, r);
    }
}
