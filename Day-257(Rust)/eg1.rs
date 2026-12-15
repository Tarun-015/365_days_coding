mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn square(x: i32) -> i32 {
        x * x
    }
}

fn main() {
    println!("2 + 3 = {}", math::add(2, 3));
    println!("6 squared = {}", math::square(6));
}
