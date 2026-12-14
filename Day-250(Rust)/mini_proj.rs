use std::collections::HashMap;
use std::fmt;

struct Product {
    name: String,
    price: f64,
    quantity: u32,
}

impl fmt::Display for Product {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:<12} Rs {:>8.2}  x {:>3}", self.name, self.price, self.quantity)
    }
}

#[derive(Debug)]
enum InventoryError {
    NotFound(String),
    OutOfStock { name: String, available: u32 },
}

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            InventoryError::NotFound(n) => write!(f, "product '{}' not found", n),
            InventoryError::OutOfStock { name, available } => {
                write!(f, "only {} units of '{}' available", available, name)
            }
        }
    }
}

struct Inventory {
    products: HashMap<String, Product>,
}

impl Inventory {
    fn new() -> Inventory {
        Inventory { products: HashMap::new() }
    }

    fn add_product(&mut self, name: &str, price: f64, quantity: u32) {
        self.products.insert(
            name.to_string(),
            Product { name: name.to_string(), price, quantity },
        );
    }

    fn sell(&mut self, name: &str, qty: u32) -> Result<f64, InventoryError> {
        let p = self
            .products
            .get_mut(name)
            .ok_or(InventoryError::NotFound(name.to_string()))?;

        if p.quantity < qty {
            return Err(InventoryError::OutOfStock {
                name: name.to_string(),
                available: p.quantity,
            });
        }

        p.quantity -= qty;
        Ok(p.price * qty as f64)
    }

    fn restock(&mut self, name: &str, qty: u32) -> Result<(), InventoryError> {
        let p = self
            .products
            .get_mut(name)
            .ok_or(InventoryError::NotFound(name.to_string()))?;
        p.quantity += qty;
        Ok(())
    }

    fn total_value(&self) -> f64 {
        self.products.values().map(|p| p.price * p.quantity as f64).sum()
    }

    fn report(&self) {
        println!("\n===== STOCK REPORT =====");
        let mut items: Vec<&Product> = self.products.values().collect();
        items.sort_by(|a, b| a.name.cmp(&b.name));
        for p in items {
            println!("{}", p);
        }
        println!("Total value: Rs {:.2}", self.total_value());
    }
}

fn main() {
    let mut inv = Inventory::new();

    inv.add_product("Keyboard", 1200.0, 10);
    inv.add_product("Mouse", 450.0, 25);
    inv.add_product("Monitor", 9500.0, 4);

    let orders = [("Mouse", 5), ("Monitor", 6), ("Laptop", 1), ("Keyboard", 2)];

    for (name, qty) in orders.iter() {
        match inv.sell(name, *qty) {
            Ok(amount) => println!("Sold {} x {} for Rs {:.2}", qty, name, amount),
            Err(e) => println!("Error: {}", e),
        }
    }

    if let Err(e) = inv.restock("Monitor", 3) {
        println!("Error: {}", e);
    }

    inv.report();
}
