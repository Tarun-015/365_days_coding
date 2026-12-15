use std::rc::Rc;

fn main() {
    let shared = Rc::new(String::from("shared dataset"));
    println!("Count after creation: {}", Rc::strong_count(&shared));

    let a = Rc::clone(&shared);
    let b = Rc::clone(&shared);
    println!("Count after two clones: {}", Rc::strong_count(&shared));

    {
        let c = Rc::clone(&shared);
        println!("Inside block: {} (count {})", c, Rc::strong_count(&shared));
    }

    println!("After block: {}", Rc::strong_count(&shared));
    println!("{} | {}", a, b);
}
