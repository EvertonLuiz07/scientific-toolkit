use crate::toolkit::math::domain::matrix::Matrix;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Matrix(Matrix),
}

impl Value {
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_matrix(&self) -> Option<&Matrix> {
        match self {
            Self::Matrix(m) => Some(m),
            _ => None,
        }
    }
}
