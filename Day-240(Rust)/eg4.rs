struct Point(i32, i32);
struct Color(u8, u8, u8);

fn main() {
    let p = Point(3, 4);
    let c = Color(255, 128, 0);

    println!("Point: ({}, {})", p.0, p.1);
    println!("Color: rgb({}, {}, {})", c.0, c.1, c.2);
}
