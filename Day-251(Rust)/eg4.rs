use std::fmt::Display;

fn describe<T>(label: &str, value: T)
where
    T: Display + PartialOrd + From<u8>,
{
    let zero = T::from(0);
    if value > zero {
        println!("{}: {} is positive", label, value);
    } else {
        println!("{}: {} is not positive", label, value);
    }
}

fn main() {
    describe("i32", 42i32);
    describe("f64", -3.5f64);
    describe("u16", 0u16);
}
