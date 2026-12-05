use std::{collections::HashMap, sync::LazyLock};

use crate::toolkit::validation as validator_utils;

use crate::toolkit::{
    errors::DomainError,
    math::domain::{constant::Constant, function::Function, operator::Operator, token::Token},
};

pub struct Lexer;

impl Lexer {
    fn build() -> HashMap<String, Token> {
        let mut map = HashMap::<String, Token>::new();
        for f in Function::all() {
            map.insert(f.name().to_lowercase(), Token::Func(f));
        }

        for c in Constant::ALL {
            map.insert(c.identifier().to_lowercase(), Token::Cons(*c));
        }

        map
    }

    const MAX_TOKEN_LENGTH: usize = 1024;
    const INITIAL_CAPACITY: usize = 32;

    fn number(array: &[char], start: usize) -> Result<TokenResult, DomainError> {
        let mut builder = String::with_capacity(Self::INITIAL_CAPACITY);

        let mut i = start;

        let mut dot = 0;

        while i < array.len() {
            let ch = array[i];

            if ch.is_ascii_digit() || ch == '.' {
                if builder.len() >= Self::MAX_TOKEN_LENGTH {
                    return Err(DomainError::generic(
                        "Token too long (max length supported: [1024])",
                    ));
                }

                if ch == '.' {
                    dot += 1;
                }

                if dot > 1 {
                    return Err(DomainError::generic("Invalid number format"));
                }

                builder.push(ch);
                i += 1;
            } else {
                break;
            }
        }

        if builder.is_empty() || builder == "." {
            return Err(DomainError::generic("Invalid number format"));
        }

        if builder.starts_with('.') {
            builder.insert(0, '0');
        }

        if builder.ends_with('.') {
            builder.push('0');
        }

        let value: f64 = builder
            .parse()
            .map_err(|_| DomainError::generic("Invalid number format"))?;

        Ok(TokenResult::new(Token::Number(value), i))
    }

    fn word(array: &[char], start: usize) -> Result<TokenResult, DomainError> {
        let mut builder = String::with_capacity(Self::INITIAL_CAPACITY);

        let mut i = start;
        while i < array.len() {
            let ch = array[i];

            if ch.is_alphanumeric() || ch == '_' {
                if builder.len() >= Self::MAX_TOKEN_LENGTH {
                    return Err(DomainError::generic(
                        "Token too long (max length supported: [1024])",
                    ));
                }

                builder.push(ch);
                i += 1;
            } else {
                break;
            }
        }

        if builder.is_empty() {
            return Err(DomainError::generic(format!(
                "Unrecognized character: [{}]",
                array[start]
            )));
        }

        let key = builder.to_lowercase();

        let value = KEYWORDS
            .get(&key)
            .cloned()
            .unwrap_or(Token::Variable(builder));

        Ok(TokenResult::new(value, i))
    }

    fn handle_composite(
        array: &[char],
        start: usize,
        next: char,
        simple_str: &str,
        complex_str: &str,
    ) -> Result<TokenResult, DomainError> {
        if start + 1 < array.len() && array[start + 1] == next {
            let token = Token::string_to_enum(complex_str)?;
            return Ok(TokenResult::new(token, start + 2));
        }

        let token = Token::string_to_enum(simple_str)?;
        Ok(TokenResult::new(token, start + 1))
    }

    fn symbols(array: &[char], start: usize) -> Result<TokenResult, DomainError> {
        let ch = array[start];
        match ch {
            '>' => Self::handle_composite(array, start, '=', ">", ">="),
            '<' => Self::handle_composite(array, start, '=', "<", "<="),
            '!' => Self::handle_composite(array, start, '=', "!", "!="),
            '=' => Self::handle_composite(array, start, '=', "=", "=="),
            '|' => {
                if start + 1 < array.len() && array[start + 1] == '|' {
                    let token = Token::string_to_enum("||")?;
                    return Ok(TokenResult::new(token, start + 2));
                }
                Err(DomainError::generic("Unrecognized character: [ | ]"))
            }
            '&' => {
                if start + 1 < array.len() && array[start + 1] == '&' {
                    let token = Token::string_to_enum("&&")?;
                    return Ok(TokenResult::new(token, start + 2));
                }
                Err(DomainError::generic("Unrecognized character: [ & ]"))
            }
            _ => {
                let token = Token::string_to_enum(&ch.to_string())?;
                Ok(TokenResult::new(token, start + 1))
            }
        }
    }

    pub fn tokenize(expression: &str) -> Result<Vec<Token>, DomainError> {
        validator_utils::required_not_blank(expression, "expression")
            .map_err(DomainError::generic)?;

        let mut list: Vec<Token> = Vec::new();
        let chars: Vec<char> = expression.chars().collect();

        let mut i: usize = 0;

        while i < chars.len() {
            let c: char = chars[i];

            if c.is_whitespace() {
                i += 1;
                continue;
            }

            let result: TokenResult = if c.is_ascii_digit() || c == '.' {
                Self::number(&chars, i)?
            } else if c.is_alphabetic() {
                Self::word(&chars, i)?
            } else {
                Self::symbols(&chars, i)?
            };

            let token = if result.token == Token::Op(Operator::Subtraction)
                && Token::is_unary_context(list.last())
            {
                Token::UnaryMinus
            } else {
                result.token
            };

            list.push(token);
            i = result.index;
        }

        Ok(list)
    }
}

static KEYWORDS: LazyLock<HashMap<String, Token>> = LazyLock::new(Lexer::build);

struct TokenResult {
    token: Token,
    index: usize,
}

impl TokenResult {
    pub fn new(token: Token, index: usize) -> Self {
        TokenResult { token, index }
    }
}
