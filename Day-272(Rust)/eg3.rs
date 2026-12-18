fn pick_metric(name: &str) -> Box<dyn Fn(&[f64]) -> f64> {
    match name {
        "mean" => Box::new(|v| v.iter().sum::<f64>() / v.len() as f64),
        "max" => Box::new(|v| v.iter().cloned().fold(f64::MIN, f64::max)),
        _ => Box::new(|v| v.len() as f64),
    }
}

fn main() {
    let data = [3.0, 9.0, 4.5, 7.0];

    for name in ["mean", "max", "count"].iter() {
        let metric = pick_metric(name);
        println!("{:<5} = {}", name, metric(&data));
    }
}
