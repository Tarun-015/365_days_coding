use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Missing(String),
    BadNumber(ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConfigError::Missing(key) => write!(f, "missing key '{}'", key),
            ConfigError::BadNumber(e) => write!(f, "invalid number: {}", e),
        }
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::BadNumber(e)
    }
}

fn get_epochs(config: &[(&str, &str)]) -> Result<u32, ConfigError> {
    let value = config
        .iter()
        .find(|(k, _)| *k == "epochs")
        .map(|(_, v)| *v)
        .ok_or(ConfigError::Missing(String::from("epochs")))?;
    let epochs = value.parse::<u32>()?; // ParseIntError -> ConfigError via From
    Ok(epochs)
}

fn main() {
    let good = [("lr", "0.01"), ("epochs", "20")];
    let bad = [("epochs", "ten")];
    let empty: [(&str, &str); 0] = [];

    for cfg in [&good[..], &bad[..], &empty[..]].iter() {
        match get_epochs(cfg) {
            Ok(e) => println!("Epochs: {}", e),
            Err(e) => println!("Config error: {}", e),
        }
    }
}
