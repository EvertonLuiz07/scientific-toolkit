use std::{fmt, str::FromStr};

use crate::toolkit::validation as validator_utils;

use crate::toolkit::{
    errors::DomainError,
    math::domain::{matrix::Matrix, value::Value},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatrixFunction {
    Transpose,
    Determinant,
    Inverse,
}

impl MatrixFunction {
    pub const ALL: &'static [Self] = &[Self::Transpose, Self::Determinant, Self::Inverse];

    pub fn name(&self) -> &'static str {
        match self {
            Self::Transpose => "transpose",
            Self::Determinant => "determinant",
            Self::Inverse => "inverse",
        }
    }

    pub fn arity(&self) -> usize {
        match self {
            Self::Transpose | Self::Determinant | Self::Inverse => 1,
        }
    }

    pub fn eval(&self, m: &Matrix) -> Result<Value, DomainError> {
        match self {
            Self::Transpose => Ok(Value::Matrix(m.transpose())),
            Self::Determinant => Ok(Value::Number(m.determinant()?)),
            Self::Inverse => Ok(Value::Matrix(m.inverse()?)),
        }
    }

    pub fn string_to_enum(value: &str) -> Result<Self, DomainError> {
        validator_utils::required_not_blank(value, "value").map_err(DomainError::generic)?;
        let clean_v = value.trim().to_ascii_lowercase();

        Self::ALL
            .iter()
            .find(|v| v.name() == clean_v)
            .copied()
            .ok_or_else(|| DomainError::generic(format!("Invalid Function: [{value}]")))
    }
}

impl fmt::Display for MatrixFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for MatrixFunction {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::string_to_enum(s)
    }
}
