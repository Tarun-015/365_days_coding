trait Describe {
    fn describe(&self) -> String;
}

struct Dog;
struct Car;

impl Describe for Dog {
    fn describe(&self) -> String {
        String::from("A dog that barks")
    }
}

impl Describe for Car {
    fn describe(&self) -> String {
        String::from("A car with four wheels")
    }
}

fn main() {
    println!("{}", Dog.describe());
    println!("{}", Car.describe());
}
