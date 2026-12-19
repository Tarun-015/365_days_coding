/// Xorshift64* pseudo-random number generator (Vigna, 2016). Seedable, so results are reproducible.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform float in [0, 1)
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform integer in 0..n
    fn below(&mut self, n: usize) -> usize {
        (self.next_f64() * n as f64) as usize
    }

    /// Exponential(1) draw, used to make skewed demo data
    fn exponential(&mut self) -> f64 {
        -(1.0 - self.next_f64()).ln()
    }
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn sorted(v: &[f64]) -> Vec<f64> {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    s
}

fn median(v: &[f64]) -> f64 {
    let s = sorted(v);
    let n = s.len();
    if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 }
}

/// Mean after dropping the lowest and highest 10% of values
fn trimmed_mean(v: &[f64]) -> f64 {
    let s = sorted(v);
    let k = s.len() / 10;
    mean(&s[k..s.len() - k])
}

fn percentile(sorted_vals: &[f64], q: f64) -> f64 {
    let pos = q * (sorted_vals.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    sorted_vals[lo] + (sorted_vals[hi] - sorted_vals[lo]) * (pos - lo as f64)
}

fn resample(data: &[f64], rng: &mut Rng) -> Vec<f64> {
    (0..data.len()).map(|_| data[rng.below(data.len())]).collect()
}

/// Percentile bootstrap confidence interval for any statistic.
fn bootstrap_ci<F>(data: &[f64], stat: F, reps: usize, level: f64, rng: &mut Rng) -> (f64, f64)
where
    F: Fn(&[f64]) -> f64,
{
    let mut stats: Vec<f64> = (0..reps).map(|_| stat(&resample(data, rng))).collect();
    stats.sort_by(|a, b| a.total_cmp(b));
    let tail = (1.0 - level) / 2.0;
    (percentile(&stats, tail), percentile(&stats, 1.0 - tail))
}

fn main() {
    let mut rng = Rng::new(2026);

    // Skewed "order value" data: 120 customers, exponential with mean 800
    let orders: Vec<f64> = (0..120).map(|_| 800.0 * rng.exponential()).collect();

    println!("===== BOOTSTRAP REPORT (n = {}, 5,000 resamples, 95% CI) =====", orders.len());
    let stats: [(&str, fn(&[f64]) -> f64); 3] =
        [("Mean", mean), ("Median", median), ("10% trimmed mean", trimmed_mean)];

    for (name, f) in stats.iter() {
        let (lo, hi) = bootstrap_ci(&orders, f, 5000, 0.95, &mut rng);
        println!("{:<17} {:>8.2}   CI [{:>8.2}, {:>8.2}]", name, f(&orders), lo, hi);
    }

    let (lo, hi) = bootstrap_ci(&orders, |v| v.iter().filter(|&&x| x > 1500.0).count() as f64 / v.len() as f64,
                                5000, 0.95, &mut rng);
    println!("Share above 1500  CI [{:.3}, {:.3}]", lo, hi);
    println!("\nTrue population values: mean 800.00, median {:.2}", 800.0 * 2f64.ln());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_reproducible() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        assert!((0..100).all(|_| a.next_u64() == b.next_u64()));
    }

    #[test]
    fn rng_uniform_mean_is_about_half() {
        let mut r = Rng::new(7);
        let m = mean(&(0..100_000).map(|_| r.next_f64()).collect::<Vec<_>>());
        assert!((m - 0.5).abs() < 0.01, "mean was {}", m);
    }

    #[test]
    fn statistics_are_correct() {
        let v = [1.0, 2.0, 3.0, 4.0, 100.0];
        assert_eq!(mean(&v), 22.0);
        assert_eq!(median(&v), 3.0);
        assert_eq!(median(&[1.0, 2.0, 3.0, 4.0]), 2.5);
    }

    #[test]
    fn interval_contains_estimate() {
        let mut r = Rng::new(1);
        let data: Vec<f64> = (0..200).map(|_| r.exponential()).collect();
        let (lo, hi) = bootstrap_ci(&data, mean, 2000, 0.95, &mut r);
        let m = mean(&data);
        assert!(lo < m && m < hi);
    }

    #[test]
    fn coverage_is_close_to_95_percent() {
        // True mean of Exponential(1) is 1.0
        let mut r = Rng::new(99);
        let trials = 300;
        let mut hits = 0;
        for _ in 0..trials {
            let data: Vec<f64> = (0..100).map(|_| r.exponential()).collect();
            let (lo, hi) = bootstrap_ci(&data, mean, 1000, 0.95, &mut r);
            if lo <= 1.0 && 1.0 <= hi {
                hits += 1;
            }
        }
        let coverage = hits as f64 / trials as f64;
        assert!(coverage > 0.88 && coverage < 0.99, "coverage was {}", coverage);
    }
}
