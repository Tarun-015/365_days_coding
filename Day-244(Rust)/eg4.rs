fn main() {
    let input = "42";

    let doubled = input.parse::<i32>().ok().map(|n| n * 2);

    println!("{:?}", doubled);

    let missing: Option<i32> = None;
    println!("{:?}", missing.map(|n| n * 2));
}
