trait Area {
    fn area(&self) -> f64;
}

struct Square(f64);
struct Circle(f64);

impl Area for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Area for Circle {
    fn area(&self) -> f64 {
        3.14159 * self.0 * self.0
    }
}

fn print_area<T: Area>(shape: &T) {
    println!("Area: {:.2}", shape.area());
}

fn main() {
    print_area(&Square(4.0));
    print_area(&Circle(2.0));
}
