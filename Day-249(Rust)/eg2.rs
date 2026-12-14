trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Student {
    name: String,
}

impl Greet for Student {
    fn name(&self) -> String {
        self.name.clone()
    }
}

fn main() {
    let s = Student { name: String::from("Tarun") };

    println!("{}", s.greet());
}
