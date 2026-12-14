struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn square(size: u32) -> Rectangle {
        Rectangle { width: size, height: size }
    }
}

fn main() {
    let big = Rectangle { width: 10, height: 8 };
    let small = Rectangle::square(5);

    println!("Big can hold small: {}", big.can_hold(&small));
}
