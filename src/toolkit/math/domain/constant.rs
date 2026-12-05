use std::{f64::consts, fmt, str::FromStr};

use crate::toolkit::validation as validator_utils;

use crate::toolkit::{
    errors::DomainError,
    math::domain::{associative::Associative, priority::Priority},
};

#[derive(Debug, PartialEq, Clone, Copy, Eq, Hash)]
pub enum Constant {
    Pi,
    Euler,
    Tau,
    Phi,
}

impl Constant {
    pub const ALL: &'static [Self] = &[Self::Pi, Self::Euler, Self::Tau, Self::Phi];

    pub fn identifier(&self) -> &'static str {
        match self {
            Self::Pi => "pi",
            Self::Tau => "tau",
            Self::Phi => "phi",
            Self::Euler => "e",
        }
    }

    pub fn value(&self) -> f64 {
        match self {
            Self::Pi => consts::PI,
            Self::Tau => consts::TAU,
            Self::Euler => consts::E,
            Self::Phi => (1.0 + 5.0_f64.sqrt()) / 2.0,
        }
    }

    pub fn string_to_enum(value: &str) -> Result<Self, DomainError> {
        validator_utils::required_not_blank(value, "value").map_err(DomainError::generic)?;
        let clean_v = value.trim().to_lowercase();
        match clean_v.as_str() {
            "pi" | "π" => Ok(Self::Pi),
            "euler" | "e" => Ok(Self::Euler),
            "tau" | "τ" => Ok(Self::Tau),
            "phi" | "φ" => Ok(Self::Phi),
            _ => Err(DomainError::generic(format!("Invalid Constant: {value}"))),
        }
    }
}

impl fmt::Display for Constant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.identifier())
    }
}

impl FromStr for Constant {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::string_to_enum(s)
    }
}

impl Priority for Constant {
    fn priority(&self) -> i8 {
        -1
    }
}

impl Associative for Constant {
    fn is_left_associative(&self) -> bool {
        true
    }
}
