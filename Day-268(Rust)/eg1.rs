use std::sync::Arc;
use std::thread;

fn main() {
    let config = Arc::new(vec![0.01, 0.001, 0.0001]);
    let mut handles = vec![];

    for i in 0..3 {
        let cfg = Arc::clone(&config);
        handles.push(thread::spawn(move || {
            println!("thread {} uses learning rate {}", i, cfg[i]);
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("Owners left: {}", Arc::strong_count(&config));
}
