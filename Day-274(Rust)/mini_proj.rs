use std::fmt;
use std::ops::{Add, Index, IndexMut, Mul};

#[derive(Debug, Clone, PartialEq)]
struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl Matrix {
    fn new(rows: usize, cols: usize, data: Vec<f64>) -> Result<Matrix, String> {
        if data.len() != rows * cols {
            return Err(format!("expected {} values, got {}", rows * cols, data.len()));
        }
        Ok(Matrix { rows, cols, data })
    }

    fn zeros(rows: usize, cols: usize) -> Matrix {
        Matrix { rows, cols, data: vec![0.0; rows * cols] }
    }

    fn identity(n: usize) -> Matrix {
        let mut m = Matrix::zeros(n, n);
        for i in 0..n {
            m[(i, i)] = 1.0;
        }
        m
    }

    fn transpose(&self) -> Matrix {
        let mut t = Matrix::zeros(self.cols, self.rows);
        for r in 0..self.rows {
            for c in 0..self.cols {
                t[(c, r)] = self[(r, c)];
            }
        }
        t
    }

    fn inverse(&self) -> Result<Matrix, String> {
        if self.rows != self.cols {
            return Err(String::from("only square matrices can be inverted"));
        }
        let n = self.rows;
        let mut a = self.clone();
        let mut inv = Matrix::identity(n);

        for col in 0..n {
            // partial pivoting: pick the row with the largest absolute value
            let pivot = (col..n)
                .max_by(|&i, &j| a[(i, col)].abs().partial_cmp(&a[(j, col)].abs()).unwrap())
                .unwrap();
            if a[(pivot, col)].abs() < 1e-12 {
                return Err(String::from("matrix is singular"));
            }
            for k in 0..n {
                a.data.swap(col * n + k, pivot * n + k);
                inv.data.swap(col * n + k, pivot * n + k);
            }

            let p = a[(col, col)];
            for k in 0..n {
                a[(col, k)] /= p;
                inv[(col, k)] /= p;
            }

            for r in 0..n {
                if r != col {
                    let f = a[(r, col)];
                    for k in 0..n {
                        a[(r, k)] -= f * a[(col, k)];
                        inv[(r, k)] -= f * inv[(col, k)];
                    }
                }
            }
        }
        Ok(inv)
    }
}

impl Index<(usize, usize)> for Matrix {
    type Output = f64;
    fn index(&self, (r, c): (usize, usize)) -> &f64 {
        &self.data[r * self.cols + c]
    }
}

impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut f64 {
        &mut self.data[r * self.cols + c]
    }
}

impl Add for &Matrix {
    type Output = Result<Matrix, String>;
    fn add(self, o: &Matrix) -> Result<Matrix, String> {
        if self.rows != o.rows || self.cols != o.cols {
            return Err(String::from("shape mismatch in addition"));
        }
        let data = self.data.iter().zip(&o.data).map(|(a, b)| a + b).collect();
        Matrix::new(self.rows, self.cols, data)
    }
}

impl Mul for &Matrix {
    type Output = Result<Matrix, String>;
    fn mul(self, o: &Matrix) -> Result<Matrix, String> {
        if self.cols != o.rows {
            return Err(format!("cannot multiply {}x{} by {}x{}", self.rows, self.cols, o.rows, o.cols));
        }
        let mut out = Matrix::zeros(self.rows, o.cols);
        for i in 0..self.rows {
            for j in 0..o.cols {
                out[(i, j)] = (0..self.cols).map(|k| self[(i, k)] * o[(k, j)]).sum();
            }
        }
        Ok(out)
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for r in 0..self.rows {
            let row: Vec<String> = (0..self.cols).map(|c| format!("{:>9.4}", self[(r, c)])).collect();
            writeln!(f, "[{}]", row.join(" "))?;
        }
        Ok(())
    }
}

/// Least squares: beta = (X^T X)^-1 X^T y
fn fit_linear_regression(x: &Matrix, y: &Matrix) -> Result<Matrix, String> {
    let xt = x.transpose();
    let xtx = (&xt * x)?;
    let xty = (&xt * y)?;
    &xtx.inverse()? * &xty
}

fn r_squared(x: &Matrix, y: &Matrix, beta: &Matrix) -> Result<f64, String> {
    let pred = (x * beta)?;
    let mean = y.data.iter().sum::<f64>() / y.rows as f64;
    let ss_res: f64 = y.data.iter().zip(&pred.data).map(|(a, p)| (a - p).powi(2)).sum();
    let ss_tot: f64 = y.data.iter().map(|a| (a - mean).powi(2)).sum();
    Ok(1.0 - ss_res / ss_tot)
}

fn main() -> Result<(), String> {
    let a = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0])?;
    println!("A =\n{}", a);
    println!("A transpose =\n{}", a.transpose());
    println!("A x A^T =\n{}", (&a * &a.transpose())?);

    match &a * &a {
        Ok(m) => println!("{}", m),
        Err(e) => println!("Expected error: {}\n", e),
    }

    // house price (lakhs) from area (100 sq ft) and age (years)
    let rows = [
        (8.0, 5.0, 52.0), (10.0, 2.0, 66.5), (12.0, 10.0, 70.0), (6.0, 1.0, 43.0),
        (15.0, 8.0, 89.5), (9.0, 15.0, 48.0), (11.0, 4.0, 69.0), (14.0, 20.0, 71.0),
    ];

    let mut xdata = Vec::new();
    let mut ydata = Vec::new();
    for (area, age, price) in rows.iter() {
        xdata.extend([1.0, *area, *age]); // column of 1s for the intercept
        ydata.push(*price);
    }
    let x = Matrix::new(rows.len(), 3, xdata)?;
    let y = Matrix::new(rows.len(), 1, ydata)?;

    let beta = fit_linear_regression(&x, &y)?;
    println!("===== LINEAR REGRESSION =====");
    println!("price = {:.3} {:+.3} * area {:+.3} * age", beta[(0, 0)], beta[(1, 0)], beta[(2, 0)]);
    println!("R squared = {:.4}", r_squared(&x, &y, &beta)?);

    let new_house = Matrix::new(1, 3, vec![1.0, 10.0, 5.0])?;
    println!("Predicted price for 1000 sq ft, 5 years old: {:.2} lakhs", (&new_house * &beta)?[(0, 0)]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn multiply_known_result() {
        let a = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        let b = Matrix::new(2, 2, vec![5.0, 6.0, 7.0, 8.0]).unwrap();
        assert_eq!((&a * &b).unwrap().data, vec![19.0, 22.0, 43.0, 50.0]);
    }

    #[test]
    fn inverse_times_matrix_is_identity() {
        let a = Matrix::new(3, 3, vec![2.0, 1.0, 1.0, 1.0, 3.0, 2.0, 1.0, 0.0, 0.0]).unwrap();
        let prod = (&a * &a.inverse().unwrap()).unwrap();
        let id = Matrix::identity(3);
        assert!(prod.data.iter().zip(&id.data).all(|(x, y)| close(*x, *y)));
    }

    #[test]
    fn singular_matrix_is_rejected() {
        let s = Matrix::new(2, 2, vec![1.0, 2.0, 2.0, 4.0]).unwrap();
        assert!(s.inverse().is_err());
    }

    #[test]
    fn regression_recovers_exact_line() {
        // y = 3 + 2x exactly
        let x = Matrix::new(4, 2, vec![1.0, 0.0, 1.0, 1.0, 1.0, 2.0, 1.0, 3.0]).unwrap();
        let y = Matrix::new(4, 1, vec![3.0, 5.0, 7.0, 9.0]).unwrap();
        let b = fit_linear_regression(&x, &y).unwrap();
        assert!(close(b[(0, 0)], 3.0) && close(b[(1, 0)], 2.0));
        assert!(close(r_squared(&x, &y, &b).unwrap(), 1.0));
    }

    #[test]
    fn shape_mismatch_is_an_error() {
        let a = Matrix::zeros(2, 3);
        assert!((&a * &a).is_err());
        assert!(Matrix::new(2, 2, vec![1.0]).is_err());
    }
}
