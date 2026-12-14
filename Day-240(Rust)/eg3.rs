#[derive(Debug)]
struct Config {
    learning_rate: f64,
    epochs: u32,
    batch_size: u32,
}

fn main() {
    let base = Config {
        learning_rate: 0.01,
        epochs: 10,
        batch_size: 32,
    };

    let tuned = Config {
        epochs: 50,
        ..base
    };

    println!("Base:  {:?}", base);
    println!("Tuned: {:?}", tuned);
    println!(
        "Tuned run: {} epochs, lr {}, batch {}",
        tuned.epochs, tuned.learning_rate, tuned.batch_size
    );
}
