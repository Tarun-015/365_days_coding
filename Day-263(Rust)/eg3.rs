trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat;

impl Speak for Dog {
    fn speak(&self) -> String { String::from("Woof") }
}

impl Speak for Cat {
    fn speak(&self) -> String { String::from("Meow") }
}

// Static dispatch: compiled separately for each concrete type
fn talk_static(x: &impl Speak) -> String {
    x.speak()
}

// Dynamic dispatch: one function, method looked up at runtime via a vtable
fn talk_dynamic(x: &dyn Speak) -> String {
    x.speak()
}

fn main() {
    println!("static:  {} {}", talk_static(&Dog), talk_static(&Cat));
    println!("dynamic: {} {}", talk_dynamic(&Dog), talk_dynamic(&Cat));
}
