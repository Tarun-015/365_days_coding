fn main() {
    let square = |x: i32| x * x;
    let add = |a, b| a + b;

    println!("Square of 7: {}", square(7));
    println!("3 + 4 = {}", add(3, 4));
}
