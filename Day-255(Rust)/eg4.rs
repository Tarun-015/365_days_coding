struct Fibonacci {
    curr: u64,
    next: u64,
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let value = self.curr;
        self.curr = self.next;
        self.next += value;
        Some(value)
    }
}

fn main() {
    let fib = Fibonacci { curr: 0, next: 1 };

    let first_ten: Vec<u64> = fib.take(10).collect();
    println!("{:?}", first_ten);

    let even_sum: u64 = Fibonacci { curr: 0, next: 1 }
        .take_while(|&x| x < 1000)
        .filter(|x| x % 2 == 0)
        .sum();
    println!("Sum of even Fibonacci numbers below 1000: {}", even_sum);
}
