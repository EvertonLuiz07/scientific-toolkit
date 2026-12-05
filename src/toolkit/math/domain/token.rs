use std::{fmt, str::FromStr};

use crate::toolkit::validation as validator_utils;

use crate::toolkit::{
    errors::DomainError,
    math::domain::{
        associative::Associative, constant::Constant, function::Function,
        logical_operators::LogicalOperators, operator::Operator, priority::Priority,
    },
};

#[derive(Debug, Clone, PartialEq)]

pub enum Token {
    Op(Operator),
    LogicalOp(LogicalOperators),
    Func(Function),
    Cons(Constant),
    Number(f64),
    Variable(String),
    UnaryMinus,
    OpenParen,
    CloseParen,
    Comma,
    Equals,
    OpenBracket,
    CloseBracket,
    Eof,
}

impl Token {
    pub fn token_type(&self) -> &Self {
        self
    }

    pub fn text(&self) -> String {
        match self {
            Self::Op(op) => op.symbol().to_string(),
            Self::LogicalOp(op) => op.symbol().to_string(),
            Self::Func(f) => f.name().to_string(),
            Self::Cons(c) => c.identifier().to_string(),
            Self::Number(n) => n.to_string(),
            Self::Variable(name) => name.clone(),
            Self::UnaryMinus => "-".to_string(),
            Self::OpenParen => "(".to_string(),
            Self::CloseParen => ")".to_string(),
            Self::Comma => ",".to_string(),
            Self::Equals => "=".to_string(),
            Self::OpenBracket => "[".to_string(),
            Self::CloseBracket => "]".to_string(),
            Self::Eof => "EOF".to_string(),
        }
    }

    pub fn as_variable(&self) -> Option<String> {
        match self {
            Self::Variable(v) => Some(v.clone()),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_func(&self) -> Option<&Function> {
        match self {
            Self::Func(f) => Some(f),
            _ => None,
        }
    }

    pub fn is_constant(&self) -> bool {
        matches!(self, Self::Cons(_))
    }

    pub fn is_number(&self) -> bool {
        matches!(self, Self::Number(_))
    }

    pub fn is_variable(&self) -> bool {
        matches!(self, Self::Variable(_))
    }

    pub fn is_logical_not(&self) -> bool {
        matches!(self, Self::LogicalOp(LogicalOperators::LogicalNot))
    }

    pub fn is_subtraction(&self) -> bool {
        matches!(self, Self::Op(Operator::Subtraction))
    }

    pub fn is_unary_minus(&self) -> bool {
        matches!(self, Self::UnaryMinus)
    }

    pub fn is_addition(&self) -> bool {
        matches!(self, Self::Op(Operator::Addition))
    }

    pub fn is_bracket_open(&self) -> bool {
        matches!(self, Self::OpenBracket)
    }

    pub fn is_bracket_close(&self) -> bool {
        matches!(self, Self::CloseBracket)
    }

    pub fn is_function(tokens: &[Token]) -> bool {
        tokens.last().is_some_and(|f| matches!(f, Token::Func(_)))
    }

    pub fn starts_with_invalid_paren(tokens: &[Token]) -> bool {
        tokens
            .first()
            .is_some_and(|f| matches!(f, Token::CloseParen))
    }

    pub fn ends_with_invalid_paren(tokens: &[Token]) -> bool {
        tokens.last().is_some_and(|f| matches!(f, Token::OpenParen))
    }

    pub fn is_paren_open(&self) -> bool {
        matches!(self, Self::OpenParen)
    }

    pub fn is_paren_close(&self) -> bool {
        matches!(self, Self::CloseParen)
    }

    pub fn is_operator(&self) -> bool {
        matches!(self, Self::Op(_) | Self::UnaryMinus | Self::LogicalOp(_))
    }

    pub fn is_binary_only(&self) -> bool {
        match self {
            Self::Op(_) => true,
            Self::LogicalOp(logic) => logic.is_binary(),
            _ => false,
        }
    }

    pub fn is_comma(&self) -> bool {
        matches!(self, Self::Comma)
    }

    pub fn is_operand(&self) -> bool {
        matches!(self, Self::Number(_) | Self::Variable(_) | Self::Cons(_))
    }

    pub fn is_assign(&self) -> bool {
        matches!(self, Self::Equals)
    }

    pub fn is_unary_context(prev: Option<&Token>) -> bool {
        match prev {
            None => true,
            Some(n) => {
                n.is_bracket_open()
                    || n.is_comma()
                    || n.is_operator()
                    || n.is_paren_open()
                    || n.is_assign()
            }
        }
    }

    pub fn string_to_enum(value: &str) -> Result<Self, DomainError> {
        validator_utils::required_not_blank(value, "value").map_err(DomainError::generic)?;
        let clean_v = value.trim();

        if let Ok(op) = Operator::from_str(clean_v) {
            return Ok(Self::Op(op));
        }
        if let Ok(logical) = LogicalOperators::from_str(clean_v) {
            return Ok(Self::LogicalOp(logical));
        }
        if let Ok(func) = Function::from_str(clean_v) {
            return Ok(Self::Func(func));
        }
        if let Ok(cons) = Constant::from_str(clean_v) {
            return Ok(Self::Cons(cons));
        }

        match clean_v {
            "(" => Ok(Self::OpenParen),
            ")" => Ok(Self::CloseParen),
            "," => Ok(Self::Comma),
            "=" => Ok(Self::Equals),
            "[" => Ok(Self::OpenBracket),
            "]" => Ok(Self::CloseBracket),
            "eof" => Ok(Self::Eof),
            _ => Err(DomainError::generic(format!("Invalid token: [{value}]"))),
        }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text())
    }
}

impl Associative for Token {
    fn is_left_associative(&self) -> bool {
        match self {
            Self::Op(op) => op.is_left_associative(),
            Self::LogicalOp(lp) => lp.is_left_associative(),
            Self::Func(f) => f.is_left_associative(),
            Self::Cons(c) => c.is_left_associative(),
            Self::UnaryMinus => false,
            _ => true,
        }
    }
}

impl Priority for Token {
    fn priority(&self) -> i8 {
        match self {
            Self::Op(op) => op.priority(),
            Self::LogicalOp(lp) => lp.priority(),
            Self::Func(f) => f.priority(),
            Self::Cons(c) => c.priority(),
            Self::UnaryMinus => 6,

            // unused for non-operator tokens
            _ => -1,
        }
    }
}
