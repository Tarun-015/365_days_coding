use std::fmt;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
struct Money(i64); // stored in paise

impl Money {
    fn rupees(r: i64) -> Money {
        Money(r * 100)
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money { Money(self.0 + o.0) }
}

impl Sub for Money {
    type Output = Money;
    fn sub(self, o: Money) -> Money { Money(self.0 - o.0) }
}

impl Mul<i64> for Money {
    type Output = Money;
    fn mul(self, k: i64) -> Money { Money(self.0 * k) }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Rs {}.{:02}", self.0 / 100, self.0 % 100)
    }
}

trait Payable {
    fn name(&self) -> &str;
    fn kind(&self) -> &str;
    fn gross_pay(&self) -> Money;
}

struct Salaried { name: String, monthly: Money }
struct Hourly { name: String, rate: Money, hours: i64 }
struct Contractor { name: String, fee_per_task: Money, tasks: i64 }

impl Payable for Salaried {
    fn name(&self) -> &str { &self.name }
    fn kind(&self) -> &str { "Salaried" }
    fn gross_pay(&self) -> Money { self.monthly }
}

impl Payable for Hourly {
    fn name(&self) -> &str { &self.name }
    fn kind(&self) -> &str { "Hourly" }
    fn gross_pay(&self) -> Money {
        let regular = self.hours.min(160);
        let overtime = (self.hours - 160).max(0);
        // overtime paid at 1.5x: rate * overtime * 3 / 2
        self.rate * regular + Money(self.rate.0 * overtime * 3 / 2)
    }
}

impl Payable for Contractor {
    fn name(&self) -> &str { &self.name }
    fn kind(&self) -> &str { "Contract" }
    fn gross_pay(&self) -> Money { self.fee_per_task * self.tasks }
}

/// Monthly tax: 0% up to Rs 50,000, 10% from 50,000 to 1,00,000, 20% above.
fn tax(gross: Money) -> Money {
    let g = gross.0;
    let slab1 = Money::rupees(50_000).0;
    let slab2 = Money::rupees(100_000).0;
    let mut t = 0;
    if g > slab1 {
        t += (g.min(slab2) - slab1) / 10;
    }
    if g > slab2 {
        t += (g - slab2) / 5;
    }
    Money(t)
}

fn run_payroll(staff: &[Box<dyn Payable>]) -> (Money, Money) {
    let mut total_gross = Money::default();
    let mut total_tax = Money::default();

    println!("{:<8} {:<9} {:>14} {:>13} {:>14}", "Name", "Type", "Gross", "Tax", "Net");
    for e in staff {
        let gross = e.gross_pay();
        let t = tax(gross);
        println!("{:<8} {:<9} {:>14} {:>13} {:>14}", e.name(), e.kind(),
                 gross.to_string(), t.to_string(), (gross - t).to_string());
        total_gross = total_gross + gross;
        total_tax = total_tax + t;
    }
    (total_gross, total_tax)
}

fn main() {
    let staff: Vec<Box<dyn Payable>> = vec![
        Box::new(Salaried { name: "Tarun".into(), monthly: Money::rupees(120_000) }),
        Box::new(Hourly { name: "Aman".into(), rate: Money::rupees(350), hours: 172 }),
        Box::new(Contractor { name: "Riya".into(), fee_per_task: Money::rupees(4_500), tasks: 9 }),
        Box::new(Salaried { name: "Kabir".into(), monthly: Money::rupees(45_000) }),
    ];

    println!("===== PAYROLL: DECEMBER =====");
    let (gross, t) = run_payroll(&staff);
    println!("\nTotal gross: {}", gross);
    println!("Total tax:   {}", t);
    println!("Total net:   {}", gross - t);
}

// Run the tests with:  rustc --test mini_proj.rs && ./mini_proj
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hourly_pays_overtime_at_one_and_a_half() {
        let e = Hourly { name: "x".into(), rate: Money::rupees(100), hours: 170 };
        // 160 * 100 + 10 * 150 = 17,500
        assert_eq!(e.gross_pay(), Money::rupees(17_500));
    }

    #[test]
    fn no_tax_below_first_slab() {
        assert_eq!(tax(Money::rupees(50_000)), Money(0));
    }

    #[test]
    fn tax_across_both_slabs() {
        // 10% of 50,000 + 20% of 20,000 = 5,000 + 4,000
        assert_eq!(tax(Money::rupees(120_000)), Money::rupees(9_000));
    }

    #[test]
    fn money_displays_paise() {
        assert_eq!(Money(123_456).to_string(), "Rs 1234.56");
    }
}
