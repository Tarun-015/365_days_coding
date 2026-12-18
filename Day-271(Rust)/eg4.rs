use std::fmt::Display;

trait Describe: Display {
    fn describe(&self) -> String {
        format!("[{}]", self)
    }
}

struct Model {
    name: String,
    accuracy: f64,
}

impl std::fmt::Display for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} ({:.1}% accuracy)", self.name, self.accuracy * 100.0)
    }
}

impl Describe for Model {}

fn main() {
    let m = Model { name: String::from("RandomForest"), accuracy: 0.874 };
    println!("{}", m.describe());
}
