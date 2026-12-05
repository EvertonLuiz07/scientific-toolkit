use std::{fmt, str::FromStr};

use crate::toolkit::validation as validator_utils;

use crate::toolkit::{errors::DomainError, math::domain::math_function::MathFunction};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum UnaryFunction {
    Abs,

    // Trigonometric
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,

    // Hyperbolic
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,

    // Powers and roots
    Sqrt,
    Cbrt,
    Exp,
    Exp2,

    // Logarithms
    Ln,
    Log2,
    Log10,

    // Rounding
    Ceil,
    Floor,
    Round,
    Trunc,

    // Utilities
    Signum,
    Radians,
    Degrees,
    Fract,
}

impl UnaryFunction {
    pub const ALL: &'static [Self] = &[
        Self::Abs,
        Self::Sin,
        Self::Cos,
        Self::Tan,
        Self::Asin,
        Self::Acos,
        Self::Atan,
        Self::Sinh,
        Self::Cosh,
        Self::Tanh,
        Self::Asinh,
        Self::Acosh,
        Self::Atanh,
        Self::Sqrt,
        Self::Cbrt,
        Self::Exp,
        Self::Exp2,
        Self::Ln,
        Self::Log2,
        Self::Log10,
        Self::Ceil,
        Self::Floor,
        Self::Round,
        Self::Trunc,
        Self::Signum,
        Self::Radians,
        Self::Degrees,
        Self::Fract,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            Self::Abs => "abs",
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Tan => "tan",
            Self::Asin => "asin",
            Self::Acos => "acos",
            Self::Atan => "atan",
            Self::Sinh => "sinh",
            Self::Cosh => "cosh",
            Self::Tanh => "tanh",
            Self::Asinh => "asinh",
            Self::Acosh => "acosh",
            Self::Atanh => "atanh",
            Self::Sqrt => "sqrt",
            Self::Cbrt => "cbrt",
            Self::Exp => "exp",
            Self::Exp2 => "exp2",
            Self::Ln => "ln",
            Self::Log2 => "log2",
            Self::Log10 => "log10",
            Self::Ceil => "ceil",
            Self::Floor => "floor",
            Self::Round => "round",
            Self::Trunc => "trunc",
            Self::Signum => "signum",
            Self::Radians => "radians",
            Self::Degrees => "degrees",
            Self::Fract => "fract",
        }
    }

    pub fn eval(&self, x: f64) -> Result<f64, DomainError> {
        match self {
            Self::Sqrt if x < 0.0 => {
                return Err(DomainError::generic("Square root of negative number"));
            }
            Self::Ln | Self::Log2 | Self::Log10 if x <= 0.0 => {
                return Err(DomainError::generic(
                    "Logarithm of number less than or equal to zero",
                ));
            }
            Self::Asin | Self::Acos if !(-1.0..=1.0).contains(&x) => {
                return Err(DomainError::generic("Input outside range [-1, 1]"));
            }
            Self::Acosh if x < 1.0 => {
                return Err(DomainError::generic("Acosh requires x >= 1"));
            }
            Self::Atanh if x <= -1.0 || x >= 1.0 => {
                return Err(DomainError::generic("Atanh requires x in range (-1, 1)"));
            }
            _ => {}
        }

        let result = match self {
            Self::Abs => x.abs(),
            Self::Sin => x.sin(),
            Self::Cos => x.cos(),
            Self::Tan => x.tan(),
            Self::Asin => x.asin(),
            Self::Acos => x.acos(),
            Self::Atan => x.atan(),
            Self::Sinh => x.sinh(),
            Self::Cosh => x.cosh(),
            Self::Tanh => x.tanh(),
            Self::Asinh => x.asinh(),
            Self::Acosh => x.acosh(),
            Self::Atanh => x.atanh(),
            Self::Sqrt => x.sqrt(),
            Self::Cbrt => x.cbrt(),
            Self::Exp => x.exp(),
            Self::Exp2 => x.exp2(),
            Self::Ln => x.ln(),
            Self::Log2 => x.log2(),
            Self::Log10 => x.log10(),
            Self::Ceil => x.ceil(),
            Self::Floor => x.floor(),
            Self::Round => x.round(),
            Self::Trunc => x.trunc(),
            Self::Signum => x.signum(),
            Self::Fract => x.fract(),
            Self::Radians => x.to_radians(),
            Self::Degrees => x.to_degrees(),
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
            .ok_or_else(|| DomainError::generic(format!("Invalid Function: {value}")))
    }
}

impl fmt::Display for UnaryFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for UnaryFunction {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::string_to_enum(s)
    }
}

impl MathFunction for UnaryFunction {
    fn arity(&self) -> usize {
        1
    }

    fn apply(&self, args: &[f64]) -> Result<f64, DomainError> {
        if args.len() != self.arity() {
            return Err(DomainError::generic(
                "Unary function requires exactly one argument",
            ));
        }
        self.eval(args[0])
    }
}
