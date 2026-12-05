use std::str::FromStr;

use crate::toolkit::{
    errors::DomainError,
    math::domain::{
        associative::Associative, binary_function::BinaryFunction, math_function::MathFunction,
        matrix::Matrix, matrix_function::MatrixFunction, priority::Priority,
        ternary::TernaryFunction, unary_function::UnaryFunction, value::Value,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Function {
    Unary(UnaryFunction),
    Binary(BinaryFunction),
    Ternary(TernaryFunction),
    Matrix(MatrixFunction),
}

impl Function {
    pub fn all() -> impl Iterator<Item = Self> {
        UnaryFunction::ALL
            .iter()
            .copied()
            .map(Self::Unary)
            .chain(BinaryFunction::ALL.iter().copied().map(Self::Binary))
            .chain(TernaryFunction::ALL.iter().copied().map(Self::Ternary))
            .chain(MatrixFunction::ALL.iter().copied().map(Self::Matrix))
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Unary(f) => f.name(),
            Self::Binary(f) => f.name(),
            Self::Ternary(f) => f.name(),
            Self::Matrix(f) => f.name(),
        }
    }

    pub fn arity(&self) -> usize {
        match self {
            Self::Unary(f) => f.arity(),
            Self::Binary(f) => f.arity(),
            Self::Ternary(f) => f.arity(),
            Self::Matrix(f) => f.arity(),
        }
    }

    /// Evaluates scalar functions (Unary/Binary/Ternary), which operate on &[f64].
    /// Returns an error if called on a Matrix variant -- use eval_matrix() instead.
    pub fn eval_scalar(&self, args: &[f64]) -> Result<f64, DomainError> {
        match self {
            Self::Unary(f) => f.apply(args),
            Self::Binary(f) => f.apply(args),
            Self::Ternary(f) => f.apply(args),
            Self::Matrix(_) => Err(DomainError::generic(format!(
                "Function [{}] requires a matrix argument, not scalars",
                self.name()
            ))),
        }
    }

    /// Evaluates the MatrixFunction on a Matrix.
    /// Returns an error if called on a scalar variant -- use eval_scalar() instead.
    pub fn eval_matrix(&self, m: &Matrix) -> Result<Value, DomainError> {
        match self {
            Self::Matrix(f) => f.eval(m),
            _ => Err(DomainError::generic(format!(
                "Function [{}] requires scalar arguments, not a matrix",
                self.name()
            ))),
        }
    }

    pub fn string_to_enum(value: &str) -> Result<Self, DomainError> {
        if let Ok(f) = UnaryFunction::from_str(value) {
            return Ok(Self::Unary(f));
        }
        if let Ok(f) = BinaryFunction::from_str(value) {
            return Ok(Self::Binary(f));
        }
        if let Ok(f) = TernaryFunction::from_str(value) {
            return Ok(Self::Ternary(f));
        }
        if let Ok(f) = MatrixFunction::from_str(value) {
            return Ok(Self::Matrix(f));
        }
        Err(DomainError::generic(format!("Unknown function: {value}")))
    }
}

impl FromStr for Function {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::string_to_enum(s)
    }
}

impl Priority for Function {
    fn priority(&self) -> i8 {
        6
    }
}

impl Associative for Function {
    fn is_left_associative(&self) -> bool {
        true
    }
}
