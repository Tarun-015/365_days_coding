use std::fmt;

#[derive(Debug)]
enum TransferError {
    InsufficientFunds { needed: f64, available: f64 },
    InvalidAmount,
}

impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TransferError::InsufficientFunds { needed, available } => {
                write!(f, "need {:.2} but only {:.2} available", needed, available)
            }
            TransferError::InvalidAmount => write!(f, "amount must be positive"),
        }
    }
}

impl std::error::Error for TransferError {}

fn transfer(balance: f64, amount: f64) -> Result<f64, TransferError> {
    if amount <= 0.0 {
        return Err(TransferError::InvalidAmount);
    }
    if amount > balance {
        return Err(TransferError::InsufficientFunds { needed: amount, available: balance });
    }
    Ok(balance - amount)
}

fn main() {
    for amt in [200.0, -5.0, 5000.0].iter() {
        match transfer(1000.0, *amt) {
            Ok(left) => println!("Transferred {}. Remaining: {:.2}", amt, left),
            Err(e) => println!("Transfer of {} failed: {}", amt, e),
        }
    }
}
