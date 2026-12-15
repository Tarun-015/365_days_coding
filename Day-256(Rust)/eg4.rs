use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));

    let writer1 = Rc::clone(&log);
    let writer2 = Rc::clone(&log);

    writer1.borrow_mut().push("model trained");
    writer2.borrow_mut().push("metrics saved");

    println!("Log: {:?}", log.borrow());
    println!("Entries: {}", log.borrow().len());
}
