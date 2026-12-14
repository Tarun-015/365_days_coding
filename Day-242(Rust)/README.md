# Mini Project: Bank Account Manager

A command-line program that models bank accounts with structs and methods.

## Features

- Creates accounts with a constructor.
- Deposits and withdraws money.
- Rejects withdrawals above the balance.
- Prints an account summary.

## Functions Implemented

| Function | Responsibility |
|---|---|
| `Account::new()` | Creates a new account |
| `deposit()` | Adds money to the balance |
| `withdraw()` | Removes money if funds are available |
| `display()` | Prints account details |
| `main()` | Runs sample transactions |

## Key Learnings

- Structs hold the state of each account.
- `&mut self` methods change balances safely.
- Associated functions work as constructors.
- Returning `bool` lets the caller react to a failed withdrawal.
