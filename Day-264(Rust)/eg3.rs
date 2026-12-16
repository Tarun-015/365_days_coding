use std::ops::Mul;

#[derive(Debug, Clone, Copy)]
struct Money {
    paise: i64,
}

impl Mul<i64> for Money {
    type Output = Money;
    fn mul(self, qty: i64) -> Money {
        Money { paise: self.paise * qty }
    }
}

impl std::fmt::Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Rs {}.{:02}", self.paise / 100, self.paise % 100)
    }
}

fn main() {
    let price = Money { paise: 4999 };
    let total = price * 3;

    println!("Price: {}", price);
    println!("3 units: {}", total);
}
