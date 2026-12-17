use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for msg in ["loading data", "training", "evaluating", "done"].iter() {
            tx.send(msg.to_string()).unwrap();
        }
    });

    for received in rx {
        println!("Got: {}", received);
    }
}
