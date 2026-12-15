#[derive(Debug)]
struct Pair<T> {
    first: T,
    second: T,
}

fn main() {
    let ints = Pair { first: 1, second: 2 };
    let words = Pair { first: "data", second: "science" };

    println!("{:?}", ints);
    println!("{:?}", words);
    println!("{} {}", words.first, words.second);
    println!("Sum: {}", ints.first + ints.second);
}
