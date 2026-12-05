use std::ops::{Index, IndexMut};

use crate::toolkit::errors::DomainError;

#[derive(Debug, PartialEq, Clone)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Result<Self, DomainError> {
        let expected = rows
            .checked_mul(cols)
            .ok_or_else(|| DomainError::generic("Matrix dimensions overflow"))?;

        if data.len() != expected {
            return Err(DomainError::generic(
                "Matrix data length does not match rows*cols",
            ));
        }

        Ok(Self { rows, cols, data })
    }

    pub fn rows(&self) -> usize {
        self.rows
    }
    pub fn cols(&self) -> usize {
        self.cols
    }
    pub fn data(&self) -> &[f64] {
        &self.data
    }

    pub fn is_square(&self) -> bool {
        self.rows == self.cols
    }

    pub fn get(&self, row: usize, col: usize) -> Result<&f64, DomainError> {
        if row >= self.rows || col >= self.cols {
            return Err(DomainError::generic("Matrix index out of bounds"));
        }
        Ok(&self.data[row * self.cols + col])
    }

    pub fn transpose(&self) -> Matrix {
        let mut data = vec![0.0; self.data.len()];
        for r in 0..self.rows {
            for c in 0..self.cols {
                data[c * self.rows + r] = self.data[r * self.cols + c];
            }
        }
        Matrix {
            rows: self.cols,
            cols: self.rows,
            data,
        }
    }

    pub fn determinant(&self) -> Result<f64, DomainError> {
        if !self.is_square() {
            return Err(DomainError::generic("Determinant requires a square matrix"));
        }

        let n = self.rows;
        let mut m: Vec<Vec<f64>> = (0..n)
            .map(|r| (0..n).map(|c| self.data[r * n + c]).collect())
            .collect();

        let mut det = 1.0;

        for col in 0..n {
            let mut pivot_row = col;
            for r in (col + 1)..n {
                if m[r][col].abs() > m[pivot_row][col].abs() {
                    pivot_row = r;
                }
            }

            if m[pivot_row][col].abs() < 1e-12 {
                return Ok(0.0);
            }

            if pivot_row != col {
                m.swap(col, pivot_row);
                det = -det;
            }

            det *= m[col][col];

            for r in (col + 1)..n {
                let factor = m[r][col] / m[col][col];
                for c in col..n {
                    m[r][c] -= factor * m[col][c];
                }
            }
        }

        Ok(det)
    }

    pub fn inverse(&self) -> Result<Matrix, DomainError> {
        if !self.is_square() {
            return Err(DomainError::generic("Inverse requires a square matrix"));
        }

        let n = self.rows;
        let det = self.determinant()?;
        if det.abs() < 1e-12 {
            return Err(DomainError::generic("Matrix is singular, has no inverse"));
        }

        let mut aug: Vec<Vec<f64>> = (0..n)
            .map(|r| {
                let mut row: Vec<f64> = (0..n).map(|c| self.data[r * n + c]).collect();
                row.extend((0..n).map(|c| if c == r { 1.0 } else { 0.0 }));
                row
            })
            .collect();

        for col in 0..n {
            let mut pivot_row = col;
            for r in (col + 1)..n {
                if aug[r][col].abs() > aug[pivot_row][col].abs() {
                    pivot_row = r;
                }
            }
            aug.swap(col, pivot_row);

            let pivot = aug[col][col];
            for value in aug[col].iter_mut().take(2 * n) {
                *value /= pivot;
            }
            for r in 0..n {
                if r == col {
                    continue;
                }
                let factor = aug[r][col];
                for c in 0..(2 * n) {
                    aug[r][c] -= factor * aug[col][c];
                }
            }
        }

        let data: Vec<f64> = (0..n).flat_map(|r| aug[r][n..(2 * n)].to_vec()).collect();
        Matrix::new(n, n, data)
    }
}

impl Index<(usize, usize)> for Matrix {
    type Output = f64;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        assert!(
            row < self.rows && col < self.cols,
            "Internal bug: index ({row}, {col}) out of matrix bounds ({}, {})",
            self.rows,
            self.cols
        );
        &self.data[row * self.cols + col]
    }
}

impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        assert!(
            row < self.rows && col < self.cols,
            "Internal bug: index ({row}, {col}) out of matrix bounds ({}, {})",
            self.rows,
            self.cols
        );
        &mut self.data[row * self.cols + col]
    }
}
