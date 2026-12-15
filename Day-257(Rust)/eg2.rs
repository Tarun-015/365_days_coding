mod bank {
    pub struct Account {
        pub owner: String,
        balance: f64,
    }

    impl Account {
        pub fn new(owner: &str) -> Account {
            Account { owner: owner.to_string(), balance: 0.0 }
        }

        pub fn deposit(&mut self, amount: f64) {
            self.balance += amount;
        }

        pub fn balance(&self) -> f64 {
            self.balance
        }
    }
}

fn main() {
    let mut acc = bank::Account::new("Tarun");
    acc.deposit(2500.0);

    // acc.balance = 1_000_000.0;  // error: field `balance` is private
    println!("{} has {:.2}", acc.owner, acc.balance());
}
