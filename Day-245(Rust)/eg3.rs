#[derive(Debug)]
enum AgeError {
    Negative,
    TooLarge,
}

fn validate_age(age: i32) -> Result<i32, AgeError> {
    if age < 0 {
        Err(AgeError::Negative)
    } else if age > 150 {
        Err(AgeError::TooLarge)
    } else {
        Ok(age)
    }
}

fn main() {
    for age in [21, -5, 200].iter() {
        match validate_age(*age) {
            Ok(a) => println!("Valid age: {}", a),
            Err(e) => println!("Invalid age {}: {:?}", age, e),
        }
    }
}
