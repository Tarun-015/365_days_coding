fn main() {
    let x = 10;

    {
        let y = 20;

        println!("X: {}", x);
        println!("Y: {}", y);
    }

    println!("X: {}", x);

    // println!("Y: {}", y); // Error
}