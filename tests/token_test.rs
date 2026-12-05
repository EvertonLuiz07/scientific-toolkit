// tests/token_test.rs
use scientific_toolkit::toolkit::math::domain::constant::Constant;
use scientific_toolkit::toolkit::math::domain::function::Function;
use scientific_toolkit::toolkit::math::domain::logical_operators::LogicalOperators;
use scientific_toolkit::toolkit::math::domain::operator::Operator;
use scientific_toolkit::toolkit::math::domain::token::Token;
use scientific_toolkit::toolkit::math::domain::unary_function::UnaryFunction;

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- string_to_enum: operators and symbols ----------

    #[test]
    fn string_to_enum_parses_operator() {
        assert_eq!(
            Token::string_to_enum("+").unwrap(),
            Token::Op(Operator::Addition)
        );
    }

    #[test]
    fn string_to_enum_parses_logical_operator() {
        assert_eq!(
            Token::string_to_enum("&&").unwrap(),
            Token::LogicalOp(LogicalOperators::LogicalAnd)
        );
    }

    #[test]
    fn string_to_enum_parses_function() {
        assert_eq!(
            Token::string_to_enum("sin").unwrap(),
            Token::Func(Function::Unary(UnaryFunction::Sin))
        );
    }

    #[test]
    fn string_to_enum_parses_constant() {
        assert_eq!(
            Token::string_to_enum("pi").unwrap(),
            Token::Cons(Constant::Pi)
        );
    }

    #[test]
    fn string_to_enum_parses_structural_tokens() {
        assert_eq!(Token::string_to_enum("(").unwrap(), Token::OpenParen);
        assert_eq!(Token::string_to_enum(")").unwrap(), Token::CloseParen);
        assert_eq!(Token::string_to_enum(",").unwrap(), Token::Comma);
        assert_eq!(Token::string_to_enum("=").unwrap(), Token::Equals);
        assert_eq!(Token::string_to_enum("eof").unwrap(), Token::Eof);
    }

    #[test]
    fn string_to_enum_rejects_unknown_token() {
        assert!(Token::string_to_enum("@@invalid@@").is_err());
    }

    #[test]
    fn string_to_enum_rejects_blank_input() {
        assert!(Token::string_to_enum("   ").is_err());
    }

    #[test]
    fn string_to_enum_priority_order_operator_before_function() {
        // "e" is ambiguous: it can be read as Euler's constant.
        // Confirms it resolves to Constant, since Operator/LogicalOperators
        // have no "e" symbol.
        assert_eq!(
            Token::string_to_enum("e").unwrap(),
            Token::Cons(Constant::Euler)
        );
    }

    // ---------- is_unary_context ----------

    #[test]
    fn is_unary_context_true_when_no_previous_token() {
        // start of expression: "-5" -> UnaryMinus is valid
        assert!(Token::is_unary_context(None));
    }

    #[test]
    fn is_unary_context_true_after_open_paren() {
        // "(-5"
        let prev = Token::OpenParen;
        assert!(Token::is_unary_context(Some(&prev)));
    }

    #[test]
    fn is_unary_context_true_after_comma() {
        // "pow(2, -3)"
        let prev = Token::Comma;
        assert!(Token::is_unary_context(Some(&prev)));
    }

    #[test]
    fn is_unary_context_true_after_operator() {
        // "3 + -5"
        let prev = Token::Op(Operator::Addition);
        assert!(Token::is_unary_context(Some(&prev)));
    }

    #[test]
    fn is_unary_context_false_after_operand() {
        // "3 -5" (here the - should be binary, not unary)
        let prev = Token::Number(3.0);
        assert!(!Token::is_unary_context(Some(&prev)));
    }

    #[test]
    fn is_unary_context_false_after_close_paren() {
        // "(3) -5"
        let prev = Token::CloseParen;
        assert!(!Token::is_unary_context(Some(&prev)));
    }
}
