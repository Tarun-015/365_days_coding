# Mini Project: Matrix Library with Linear Regression

A small matrix library built from scratch with operator overloading and tests, then used to fit a linear regression with the normal equation.

## Features

- Creates matrices from data, zeros and identity.
- Supports addition, matrix multiplication and transpose with dimension checks.
- Indexes elements with m[(row, col)].
- Solves small linear systems with Gauss-Jordan elimination.
- Fits y = b0 + b1*x1 + b2*x2 with the normal equation and reports R².

## Functions Implemented

| Function | Responsibility |
|---|---|
| `Matrix::new()` | Builds a matrix and checks its shape |
| `Mul / Add / Index` | Operator overloading for matrix maths |
| `transpose()` | Swaps rows and columns |
| `inverse()` | Gauss-Jordan inverse with partial pivoting |
| `fit_linear_regression()` | Computes (XᵀX)⁻¹Xᵀy |
| `tests` | Unit tests for maths and the fitted coefficients |

## Key Learnings

- Operator overloading makes matrix code read like the maths.
- Dimension mismatches return errors instead of producing wrong answers.
- The normal equation shows exactly what linear regression computes under the hood.
- Partial pivoting keeps elimination numerically stable.
