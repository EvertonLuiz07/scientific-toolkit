use crate::toolkit::{
    errors::DomainError,
    math::domain::{operator::Operator, token::Token},
};

pub struct MathValidator;

impl MathValidator {
    pub fn validate_expression(tokens: &[Token]) -> Result<(), DomainError> {
        if tokens.is_empty() {
            return Err(DomainError::generic("List cannot be empty"));
        }

        Self::validate_no_stray_equals(tokens)?;
        Self::validate_paren(tokens)?;
        Self::validate_brackets(tokens)?;
        Self::validate_operator_sequence(tokens)?;
        Self::validate_adjacent_operands(tokens)?;
        Self::validate_borders(tokens)?;
        Self::validate_func(tokens)?;

        Ok(())
    }
    fn validate_no_stray_equals(tokens: &[Token]) -> Result<(), DomainError> {
        if tokens.iter().any(|t| matches!(t, Token::Equals)) {
            return Err(DomainError::generic(
                "Assignment is only allowed as [variable = expression] at the start of an expression",
            ));
        }
        Ok(())
    }

    fn validate_paren(tokens: &[Token]) -> Result<(), DomainError> {
        let mut counter: i32 = 0;
        for t in tokens {
            if t.is_paren_open() {
                counter += 1;
            } else if t.is_paren_close() {
                counter -= 1;
                if counter < 0 {
                    return Err(DomainError::generic("Closing parenthesis without opening"));
                }
            }
        }

        if counter != 0 {
            return Err(DomainError::generic("Unbalanced parentheses"));
        }

        Ok(())
    }

    fn validate_brackets(tokens: &[Token]) -> Result<(), DomainError> {
        let mut counter: i32 = 0;
        for t in tokens {
            if t.is_bracket_open() {
                counter += 1;
            } else if t.is_bracket_close() {
                counter -= 1;
                if counter < 0 {
                    return Err(DomainError::generic("Closing bracket without opening"));
                }
            }
        }

        if counter != 0 {
            return Err(DomainError::generic("Unbalanced brackets"));
        }

        Ok(())
    }

    fn validate_operator_sequence(tokens: &[Token]) -> Result<(), DomainError> {
        for tok in tokens.windows(2) {
            let prev = &tok[0];
            let next = &tok[1];

            if prev.is_operator() && next.is_operator() {
                let next_can_be_unary: bool = match next {
                    Token::UnaryMinus => true,
                    Token::Op(Operator::Addition) => true,
                    Token::LogicalOp(l) => !l.is_binary(),
                    _ => false,
                };

                if !next_can_be_unary {
                    return Err(DomainError::generic(format!(
                        "Two operators in sequence: [{prev}] followed by [{next}]"
                    )));
                }
            }

            if (prev.is_paren_open() || prev.is_bracket_open()) && next.is_binary_only() {
                return Err(DomainError::generic(format!(
                    "Invalid operator [{next}] after opening delimiter"
                )));
            }

            if prev.is_operator() && (next.is_paren_close() || next.is_bracket_close()) {
                return Err(DomainError::generic(format!(
                    "Invalid operator [{prev}] before closing delimiter"
                )));
            }
        }
        Ok(())
    }

    fn validate_adjacent_operands(tokens: &[Token]) -> Result<(), DomainError> {
        for tok in tokens.windows(2) {
            let prev = &tok[0];
            let next = &tok[1];

            if (prev.is_paren_open() && next.is_paren_close())
                || (prev.is_bracket_open() && next.is_bracket_close())
            {
                return Err(DomainError::generic("Empty delimiters are not allowed"));
            }

            if prev.is_operand() && next.is_operand() {
                return Err(DomainError::generic("Missing operator between values"));
            }

            if (prev.is_operand() || prev.is_paren_close() || prev.is_bracket_close())
                && (next.is_paren_open()
                    || next.is_bracket_open()
                    || matches!(next, Token::Func(_)))
            {
                return Err(DomainError::generic(
                    "Missing operator before opening delimiter or function",
                ));
            }

            if (prev.is_paren_close() || prev.is_bracket_close()) && next.is_operand() {
                return Err(DomainError::generic(
                    "Missing operator after closing delimiter",
                ));
            }
        }
        Ok(())
    }

    fn validate_borders(tokens: &[Token]) -> Result<(), DomainError> {
        if let (Some(first), Some(last)) = (tokens.first(), tokens.last()) {
            if first.is_binary_only() {
                return Err(DomainError::generic("Invalid start operator"));
            }

            if last.is_operator() {
                return Err(DomainError::generic("Invalid end operator"));
            }
        }
        Ok(())
    }

    fn validate_func(tokens: &[Token]) -> Result<(), DomainError> {
        for tok in tokens.windows(2) {
            let prev = &tok[0];
            let next = &tok[1];

            if matches!(prev, Token::Func(_)) && !next.is_paren_open() {
                return Err(DomainError::generic("Function must be followed by [ ( ]"));
            }
        }

        if let Some(last) = tokens.last() {
            if matches!(last, Token::Func(_)) {
                return Err(DomainError::generic("Function cannot be the last element"));
            }
        }

        Ok(())
    }
}
