fn mean(values: &[f64]) -> Result<f64, String> {
    if values.is_empty() {
        return Err(String::from("empty input"));
    }
    Ok(values.iter().sum::<f64>() / values.len() as f64)
}

fn main() {
    println!("{:?}", mean(&[2.0, 4.0, 9.0]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_of_values() -> Result<(), String> {
        let m = mean(&[2.0, 4.0, 9.0])?;
        assert!((m - 5.0).abs() < 1e-9, "mean was {}", m);
        Ok(())
    }

    #[test]
    fn mean_of_empty_is_error() {
        assert_eq!(mean(&[]), Err(String::from("empty input")));
    }
}
