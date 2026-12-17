use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("worker: step {}", i);
            thread::sleep(Duration::from_millis(10));
        }
    });

    for i in 1..=3 {
        println!("main: step {}", i);
        thread::sleep(Duration::from_millis(10));
    }

    handle.join().unwrap();
    println!("Both finished");
}
