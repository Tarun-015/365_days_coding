fn main() {
    let mut v: Vec<i32> = Vec::new();

    v.push(10);
    v.push(20);
    v.push(30);

    println!("{:?}, length = {}", v, v.len());

    let last = v.pop();
    println!("Popped: {:?}, now {:?}", last, v);
}
