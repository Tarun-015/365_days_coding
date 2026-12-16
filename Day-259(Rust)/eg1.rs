struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let (a, b, c) = (1, "two", 3.0);
    println!("{} {} {}", a, b, c);

    let p = Point { x: 0, y: 7 };
    match p {
        Point { x: 0, y } => println!("On the y-axis at y = {}", y),
        Point { x, y: 0 } => println!("On the x-axis at x = {}", x),
        Point { x, y } => println!("At ({}, {})", x, y),
    }
}
