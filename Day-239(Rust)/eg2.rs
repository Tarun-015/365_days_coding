fn main() {
    let s = String::from("rustacean");

    println!("{}", &s[..4]);
    println!("{}", &s[4..]);
    println!("{}", &s[..]);
}
