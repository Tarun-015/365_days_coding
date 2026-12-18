macro_rules! make_getter {
    ($name:ident, $field:ident, $t:ty) => {
        fn $name(&self) -> $t {
            self.$field
        }
    };
}

struct Metrics {
    accuracy: f64,
    epochs: u32,
}

impl Metrics {
    make_getter!(get_accuracy, accuracy, f64);
    make_getter!(get_epochs, epochs, u32);
}

fn main() {
    let m = Metrics { accuracy: 0.91, epochs: 25 };
    println!("accuracy = {}, epochs = {}", m.get_accuracy(), m.get_epochs());
}
