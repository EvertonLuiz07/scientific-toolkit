use std::{fmt, str::FromStr};

use crate::toolkit::validation as validator_utils;

use crate::toolkit::{errors::DomainError, math::domain::math_function::MathFunction};

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub enum TernaryFunction {
    Clamp,   // clamp(val, min, max)
    IfElse,  // ifelse(cond, true_val, false_val)
    Lerp,    // lerp(a, b, t)
    Hypot3d, // hypot3d(x, y, z)
    Fma,     // fma(a, b, c) -> a * b + c
}

impl TernaryFunction {
    pub const ALL: &'static [Self] = &[
        Self::Clamp,
        Self::IfElse,
        Self::Lerp,
        Self::Hypot3d,
        Self::Fma,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            Self::Clamp => "clamp",
            Self::IfElse => "ifelse",
            Self::Lerp => "lerp",
            Self::Hypot3d => "hypot3d",
            Self::Fma => "fma",
        }
    }

    pub fn eval(&self, a: f64, b: f64, c: f64) -> Result<f64, DomainError> {
        match self {
            Self::Clamp if b > c => {
                return Err(DomainError::generic("Clamp min cannot be greater than max"));
            }
            _ => {}
        }

        let result = match self {
            Self::Clamp => a.clamp(b, c),
            Self::IfElse => {
                if a != 0.0 {
                    b
                } else {
                    c
                }
            }
            Self::Lerp => a + c * (b - a),
            Self::Hypot3d => a.hypot(b).hypot(c),
            Self::Fma => a.mul_add(b, c),
        };

        Ok(result)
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

impl fmt::Display for TernaryFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for TernaryFunction {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::string_to_enum(s)
    }
}

impl MathFunction for TernaryFunction {
    fn arity(&self) -> usize {
        3
    }

    fn apply(&self, args: &[f64]) -> Result<f64, DomainError> {
        if args.len() != self.arity() {
            return Err(DomainError::generic(
                "Ternary function requires exactly three arguments",
            ));
        }
        self.eval(args[0], args[1], args[2])
    }
}
