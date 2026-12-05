use std::{fmt, str::FromStr};

use crate::toolkit::validation as validator_utils;

use crate::toolkit::{errors::DomainError, math::domain::math_function::MathFunction};

#[derive(Hash, Copy, Clone, Eq, PartialEq, Debug)]
pub enum BinaryFunction {
    // Powers and Roots
    Pow,
    Hypot,
    // Trigonometric / Geometry
    Atan2,
    Distance,
    // Min / Max and Utilities
    Max,
    Min,
    Step,
    // Logarithms
    LogBase, // log_base(val, base)
    // Signs and Float Division
    Fmod,
    Copysign,
}

impl BinaryFunction {
    pub const ALL: &'static [Self] = &[
        Self::Pow,
        Self::Hypot,
        Self::Atan2,
        Self::Distance,
        Self::Max,
        Self::Min,
        Self::Step,
        Self::LogBase,
        Self::Fmod,
        Self::Copysign,
    ];

    const EPSILON: f64 = 1e-9;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < Self::EPSILON
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Pow => "pow",
            Self::Hypot => "hypot",
            Self::Atan2 => "atan2",
            Self::Distance => "dist",
            Self::Max => "max",
            Self::Min => "min",
            Self::Step => "step",
            Self::LogBase => "log_base",
            Self::Fmod => "fmod",
            Self::Copysign => "copysign",
        }
    }

    pub fn eval(&self, a: f64, b: f64) -> Result<f64, DomainError> {
        match self {
            Self::Fmod if b == 0.0 => {
                return Err(DomainError::generic("Division or modulo by zero."));
            }
            Self::LogBase if a <= 0.0 || b <= 0.0 || Self::approx_eq(b, 1.0) => {
                return Err(DomainError::generic("Invalid logarithmic."));
            }
            Self::Pow if (a == 0.0 && b <= 0.0) || (a < 0.0 && b.fract() != 0.0) => {
                return Err(DomainError::generic(
                    "Exponentiation with undefined result.",
                ));
            }
            _ => {}
        }

        let result = match self {
            Self::Pow => a.powf(b),
            Self::Hypot => a.hypot(b),
            Self::Atan2 => a.atan2(b),
            Self::Distance => (a - b).abs(),
            Self::Max => a.max(b),
            Self::Min => a.min(b),
            Self::Step => {
                if b >= a {
                    1.0
                } else {
                    0.0
                }
            }
            Self::LogBase => a.log(b),
            Self::Fmod => a % b,
            Self::Copysign => a.copysign(b),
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

impl fmt::Display for BinaryFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for BinaryFunction {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::string_to_enum(s)
    }
}

impl MathFunction for BinaryFunction {
    fn arity(&self) -> usize {
        2
    }

    fn apply(&self, args: &[f64]) -> Result<f64, DomainError> {
        if args.len() != self.arity() {
            return Err(DomainError::generic(
                "Binary function requires exactly two arguments",
            ));
        }

        self.eval(args[0], args[1])
    }
}
