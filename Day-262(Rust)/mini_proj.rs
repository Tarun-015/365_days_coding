use std::collections::HashMap;
use std::fmt;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::num::{ParseFloatError, ParseIntError};

#[derive(Debug)]
struct Sale {
    region: String,
    product: String,
    quantity: u32,
    unit_price: f64,
}

impl Sale {
    fn revenue(&self) -> f64 {
        self.quantity as f64 * self.unit_price
    }
}

#[derive(Debug)]
enum RowError {
    WrongColumns(usize),
    BadQuantity(ParseIntError),
    BadPrice(ParseFloatError),
}

impl fmt::Display for RowError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RowError::WrongColumns(n) => write!(f, "expected 4 columns, found {}", n),
            RowError::BadQuantity(e) => write!(f, "bad quantity ({})", e),
            RowError::BadPrice(e) => write!(f, "bad price ({})", e),
        }
    }
}

impl From<ParseIntError> for RowError {
    fn from(e: ParseIntError) -> Self {
        RowError::BadQuantity(e)
    }
}

impl From<ParseFloatError> for RowError {
    fn from(e: ParseFloatError) -> Self {
        RowError::BadPrice(e)
    }
}

fn parse_line(line: &str) -> Result<Sale, RowError> {
    let cols: Vec<&str> = line.split(',').map(|c| c.trim()).collect();
    if cols.len() != 4 {
        return Err(RowError::WrongColumns(cols.len()));
    }
    Ok(Sale {
        region: cols[0].to_string(),
        product: cols[1].to_string(),
        quantity: cols[2].parse::<u32>()?,
        unit_price: cols[3].parse::<f64>()?,
    })
}

fn load_sales(path: &std::path::Path) -> std::io::Result<(Vec<Sale>, Vec<(usize, RowError)>)> {
    let reader = BufReader::new(File::open(path)?);
    let mut sales = Vec::new();
    let mut errors = Vec::new();

    for (i, line) in reader.lines().enumerate().skip(1) {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(&line) {
            Ok(s) => sales.push(s),
            Err(e) => errors.push((i + 1, e)),
        }
    }
    Ok((sales, errors))
}

fn revenue_by<F: Fn(&Sale) -> &str>(sales: &[Sale], key: F) -> Vec<(String, f64)> {
    let mut map: HashMap<String, f64> = HashMap::new();
    for s in sales {
        *map.entry(key(s).to_string()).or_insert(0.0) += s.revenue();
    }
    let mut out: Vec<(String, f64)> = map.into_iter().collect();
    out.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    out
}

fn print_report(sales: &[Sale], errors: &[(usize, RowError)]) {
    let total: f64 = sales.iter().map(|s| s.revenue()).sum();

    println!("===== SALES REPORT =====");
    println!("Valid rows: {}   Skipped rows: {}", sales.len(), errors.len());
    for (line, e) in errors {
        println!("  line {}: {}", line, e);
    }

    println!("\nRevenue by region:");
    for (region, rev) in revenue_by(sales, |s| &s.region) {
        println!("  {:<8} Rs {:>10.2}  ({:>5.1}%)", region, rev, rev / total * 100.0);
    }

    println!("\nRevenue by product:");
    let by_product = revenue_by(sales, |s| &s.product);
    for (product, rev) in &by_product {
        println!("  {:<10} Rs {:>10.2}", product, rev);
    }

    println!("\nTotal revenue: Rs {:.2}", total);
    println!("Average order value: Rs {:.2}", total / sales.len() as f64);
    if let Some((best, _)) = by_product.first() {
        println!("Top product by revenue: {}", best);
    }
}

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("day262_sales.csv");
    fs::write(
        &path,
        "region,product,quantity,unit_price\n\
         North,Laptop,3,55000\n\
         South,Mouse,25,450\n\
         North,Monitor,4,9500\n\
         East,Laptop,two,55000\n\
         West,Keyboard,10,1200\n\
         South,Laptop,2,54000\n\
         East,Mouse,15\n\
         West,Monitor,1,9800.5\n",
    )?;

    let (sales, errors) = load_sales(&path)?;
    print_report(&sales, &errors);

    fs::remove_file(&path)?;
    Ok(())
}
