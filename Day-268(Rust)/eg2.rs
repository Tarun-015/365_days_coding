use std::sync::Mutex;

fn main() {
    let m = Mutex::new(5);

    {
        let mut num = m.lock().unwrap();
        *num += 10;
    } // lock released here

    println!("Value: {}", *m.lock().unwrap());
}
