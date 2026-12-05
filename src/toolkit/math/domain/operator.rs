use std::{fmt, str::FromStr};

use crate::toolkit::validation as validator_utils;

use crate::toolkit::{
    errors::DomainError,
    math::domain::{associative::Associative, priority::Priority},
};

#[derive(Debug, PartialEq, Clone, Copy, Eq, Hash)]
pub enum Operator {
    Addition,
    Subtraction,
    Multiplication,
    Division,
    Modulo,
    Exponentiation,
}

impl Operator {
    pub const ALL: &'static [Self] = &[
        Self::Addition,
        Self::Subtraction,
        Self::Multiplication,
        Self::Division,
        Self::Modulo,
        Self::Exponentiation,
    ];

    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Addition => "+",
            Self::Subtraction => "-",
            Self::Multiplication => "*",
            Self::Division => "/",
            Self::Modulo => "%",
            Self::Exponentiation => "^",
        }
    }

    pub fn value(&self, a: f64, b: f64) -> Result<f64, DomainError> {
        match self {
            Self::Addition => Ok(a + b),
            Self::Subtraction => Ok(a - b),
            Self::Multiplication => Ok(a * b),
            Self::Exponentiation => Ok(a.powf(b)),
            Self::Division | Self::Modulo => {
                if b == 0.0 {
                    Err(DomainError::generic(
                        "Invalid operation: divisor cannot be 0",
                    ))
                } else if matches!(self, Self::Division) {
                    Ok(a / b)
                } else {
                    Ok(a % b)
                }
            }
        }
    }

    pub fn string_to_enum(value: &str) -> Result<Self, DomainError> {
        validator_utils::required_not_blank(value, "value").map_err(DomainError::generic)?;
        let clean_v = value.trim().to_ascii_lowercase();

        Self::ALL
            .iter()
            .find(|v| v.symbol() == clean_v.as_str())
            .copied()
            .ok_or_else(|| DomainError::generic(format!("Invalid operator: [{value}]")))
    }
}

impl FromStr for Operator {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::string_to_enum(s)
    }
}

impl fmt::Display for Operator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl Priority for Operator {
    fn priority(&self) -> i8 {
        match self {
            Self::Addition | Self::Subtraction => 4,
            Self::Multiplication | Self::Division | Self::Modulo => 5,
            Self::Exponentiation => 7,
        }
    }
}

impl Associative for Operator {
    fn is_left_associative(&self) -> bool {
        match self {
            Self::Addition
            | Self::Subtraction
            | Self::Division
            | Self::Multiplication
            | Self::Modulo => true,
            Self::Exponentiation => false,
        }
    }
}
