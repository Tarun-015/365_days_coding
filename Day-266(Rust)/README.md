# Mini Project: Employee Payroll System

A payroll calculator that handles different employee types through trait objects, uses a Money type with overloaded operators, and includes unit tests.

## Features

- Supports salaried, hourly and contract employees.
- Pays overtime at 1.5x for hours above 160 a month.
- Applies tax and computes take-home pay.
- Stores money in paise to avoid floating-point errors.
- Includes unit tests for every pay rule.

## Functions Implemented

| Function | Responsibility |
|---|---|
| `Payable::gross_pay()` | Each employee type computes its own pay |
| `Money (Add, Mul, Display)` | Safe currency arithmetic and formatting |
| `tax()` | Tax by slab on monthly gross pay |
| `run_payroll()` | Prints the payslip table and totals |
| `tests` | Unit tests for overtime, tax and totals |

## Key Learnings

- Trait objects let one payroll loop handle every employee type.
- Integer paise avoid rounding errors that floats cause with money.
- Operator overloading makes money arithmetic read naturally.
- Unit tests lock in business rules such as overtime and tax slabs.
