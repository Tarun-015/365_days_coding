use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<&str, i32> = HashMap::new();

    stock.insert("pen", 10);

    *stock.entry("pen").or_insert(0) += 5;
    *stock.entry("book").or_insert(0) += 3;

    let mut items: Vec<_> = stock.iter().collect();
    items.sort();

    println!("{:?}", items);
}
