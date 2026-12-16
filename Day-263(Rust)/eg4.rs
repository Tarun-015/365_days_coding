trait Model {
    fn predict(&self, x: f64) -> f64;
    fn name(&self) -> &str;
}

struct Linear { w: f64, b: f64 }
struct Constant { value: f64 }

impl Model for Linear {
    fn predict(&self, x: f64) -> f64 { self.w * x + self.b }
    fn name(&self) -> &str { "linear" }
}

impl Model for Constant {
    fn predict(&self, _x: f64) -> f64 { self.value }
    fn name(&self) -> &str { "constant" }
}

fn build_model(kind: &str) -> Box<dyn Model> {
    match kind {
        "linear" => Box::new(Linear { w: 2.0, b: 1.0 }),
        _ => Box::new(Constant { value: 5.0 }),
    }
}

fn main() {
    for kind in ["linear", "baseline"].iter() {
        let m = build_model(kind);
        println!("{} model: f(3) = {}", m.name(), m.predict(3.0));
    }
}
