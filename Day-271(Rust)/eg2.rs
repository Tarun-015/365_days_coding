trait Convert<T> {
    fn convert(&self) -> T;
}

struct Celsius(f64);

impl Convert<f64> for Celsius {
    fn convert(&self) -> f64 {
        self.0 * 9.0 / 5.0 + 32.0
    }
}

impl Convert<String> for Celsius {
    fn convert(&self) -> String {
        format!("{:.1} °C", self.0)
    }
}

fn main() {
    let t = Celsius(37.0);

    let f: f64 = t.convert();
    let s: String = t.convert();

    println!("{} = {:.1} °F", s, f);
}
