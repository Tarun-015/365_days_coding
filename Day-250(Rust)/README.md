# Mini Project: Inventory Management System

A command-line inventory system that combines vectors, HashMap, traits and error handling.

## Features

- Adds products with price and quantity.
- Sells products and reports stock errors.
- Restocks products.
- Prints a stock report and the total inventory value.

## Functions Implemented

| Function | Responsibility |
|---|---|
| `Inventory::new()` | Creates an empty inventory |
| `add_product()` | Adds a product |
| `sell()` | Reduces stock or returns an error |
| `restock()` | Increases stock |
| `total_value()` | Calculates inventory value |
| `report()` | Prints a sorted stock report |

## Key Learnings

- HashMap gives fast lookup of products by name.
- A custom error enum with `Display` gives readable error messages.
- Traits like `Display` make structs printable.
- This project combines everything from Days 239–249.
