use std::{fmt, str::FromStr};

use crate::toolkit::validation as validator_utils;

use crate::toolkit::{
    errors::DomainError,
    math::domain::{associative::Associative, priority::Priority},
};

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]

pub enum LogicalOperators {
    // Primary logical
    LogicalOr,
    LogicalAnd,
    LogicalNot,
    // Comparison and equality
    EqualTo,
    NotEqual,
    GreaterThan,
    GreaterEqual,
    LessThan,
    LessEqual,
}

impl fmt::Display for LogicalOperators {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl LogicalOperators {
    pub const ALL: &[Self] = &[
        Self::LogicalOr,
        Self::LogicalAnd,
        Self::LogicalNot,
        Self::EqualTo,
        Self::NotEqual,
        Self::GreaterThan,
        Self::GreaterEqual,
        Self::LessThan,
        Self::LessEqual,
    ];

    const EPSILON: f64 = 1e-9;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < Self::EPSILON
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            Self::LogicalOr => "||",
            Self::LogicalAnd => "&&",
            Self::LogicalNot => "!",
            Self::EqualTo => "==",
            Self::NotEqual => "!=",
            Self::GreaterThan => ">",
            Self::GreaterEqual => ">=",
            Self::LessThan => "<",
            Self::LessEqual => "<=",
        }
    }

    pub fn is_binary(&self) -> bool {
        !matches!(self, Self::LogicalNot)
    }

    pub fn eval(&self, left: f64, right: f64) -> f64 {
        match self {
            Self::LogicalOr => {
                if left != 0.0 || right != 0.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::LogicalAnd => {
                if left != 0.0 && right != 0.0 {
                    1.0
                } else {
                    0.0
                }
            }
            // left is ignored for NOT -- only the operand on top of the stack (right) matters
            Self::LogicalNot => {
                if right == 0.0 {
                    1.0
                } else {
                    0.0
                }
            }

            Self::EqualTo => {
                if Self::approx_eq(left, right) {
                    1.0
                } else {
                    0.0
                }
            }
            Self::NotEqual => {
                if !Self::approx_eq(left, right) {
                    1.0
                } else {
                    0.0
                }
            }

            Self::GreaterThan => {
                if left > right {
                    1.0
                } else {
                    0.0
                }
            }
            Self::GreaterEqual => {
                if left >= right {
                    1.0
                } else {
                    0.0
                }
            }
            Self::LessThan => {
                if left < right {
                    1.0
                } else {
                    0.0
                }
            }
            Self::LessEqual => {
                if left <= right {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    pub fn string_to_enum(value: &str) -> Result<Self, DomainError> {
        validator_utils::required_not_blank(value, "value").map_err(DomainError::generic)?;
        let clean_v = value.trim().to_ascii_lowercase();

        Self::ALL
            .iter()
            .find(|v| v.symbol() == clean_v)
            .copied()
            .ok_or_else(|| DomainError::generic(format!("Invalid operator: [{value}]")))
    }
}

impl FromStr for LogicalOperators {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::string_to_enum(s)
    }
}

impl Priority for LogicalOperators {
    fn priority(&self) -> i8 {
        match self {
            Self::LogicalOr => 0,
            Self::LogicalAnd => 1,
            Self::EqualTo | Self::NotEqual => 2,
            Self::GreaterThan | Self::GreaterEqual | Self::LessThan | Self::LessEqual => 3,
            Self::LogicalNot => 6,
        }
    }
}

impl Associative for LogicalOperators {
    fn is_left_associative(&self) -> bool {
        match self {
            Self::LogicalOr
            | Self::LogicalAnd
            | Self::EqualTo
            | Self::NotEqual
            | Self::GreaterThan
            | Self::GreaterEqual
            | Self::LessThan
            | Self::LessEqual => true,
            Self::LogicalNot => false,
        }
    }
}
