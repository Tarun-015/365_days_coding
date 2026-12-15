use std::thread;

fn main() {
    let data = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        let total: i32 = data.iter().sum();
        println!("Sum computed in thread: {}", total);
    });

    handle.join().unwrap();
}
