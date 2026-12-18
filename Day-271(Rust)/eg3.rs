use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Meters(f64);

#[derive(Debug, Clone, Copy)]
struct Millimeters(f64);

// Add<Rhs = Self> by default; here we choose a different right-hand side
impl Add<Millimeters> for Meters {
    type Output = Meters;
    fn add(self, other: Millimeters) -> Meters {
        Meters(self.0 + other.0 / 1000.0)
    }
}

fn main() {
    let total = Meters(1.5) + Millimeters(250.0);
    println!("{:?}", total);
}
