struct Account {
    holder: String,
    number: u32,
    balance: f64,
}

impl Account {
    fn new(holder: &str, number: u32) -> Account {
        Account {
            holder: String::from(holder),
            number,
            balance: 0.0,
        }
    }

    fn deposit(&mut self, amount: f64) {
        self.balance += amount;
        println!("Deposited {:.2}", amount);
    }

    fn withdraw(&mut self, amount: f64) -> bool {
        if amount > self.balance {
            println!("Withdrawal of {:.2} failed: insufficient balance", amount);
            return false;
        }
        self.balance -= amount;
        println!("Withdrew {:.2}", amount);
        true
    }

    fn display(&self) {
        println!("\n===== ACCOUNT SUMMARY =====");
        println!("Holder: {}", self.holder);
        println!("Account No: {}", self.number);
        println!("Balance: {:.2}", self.balance);
    }
}

fn main() {
    let mut acc = Account::new("Tarun", 1001);

    acc.deposit(5000.0);
    acc.withdraw(1200.0);
    acc.withdraw(10000.0);

    acc.display();
}
