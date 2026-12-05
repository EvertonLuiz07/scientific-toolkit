// tests/lexer_test.rs
use scientific_toolkit::toolkit::math::domain::binary_function::BinaryFunction;
use scientific_toolkit::toolkit::math::domain::constant::Constant;
use scientific_toolkit::toolkit::math::domain::function::Function;
use scientific_toolkit::toolkit::math::domain::logical_operators::LogicalOperators;
use scientific_toolkit::toolkit::math::domain::operator::Operator;
use scientific_toolkit::toolkit::math::domain::token::Token;
use scientific_toolkit::toolkit::math::domain::unary_function::UnaryFunction;
use scientific_toolkit::toolkit::parsing::lexer::Lexer;

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- Regression: Fix 3 (UnaryMinus inside brackets) ----------

    #[test]
    fn tokenize_minus_after_open_bracket_is_unary() {
        // [-1, 2]
        let tokens = Lexer::tokenize("[-1, 2]").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::OpenBracket,
                Token::UnaryMinus,
                Token::Number(1.0),
                Token::Comma,
                Token::Number(2.0),
                Token::CloseBracket,
            ]
        );
    }

    #[test]
    fn tokenize_minus_after_comma_inside_bracket_is_unary() {
        // [1, -2]
        let tokens = Lexer::tokenize("[1, -2]").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::OpenBracket,
                Token::Number(1.0),
                Token::Comma,
                Token::UnaryMinus,
                Token::Number(2.0),
                Token::CloseBracket,
            ]
        );
    }

    #[test]
    fn tokenize_nested_matrix_with_unary_minus_in_every_row() {
        // [[-1,2],[3,-4]]
        let tokens = Lexer::tokenize("[[-1,2],[3,-4]]").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::OpenBracket,
                Token::OpenBracket,
                Token::UnaryMinus,
                Token::Number(1.0),
                Token::Comma,
                Token::Number(2.0),
                Token::CloseBracket,
                Token::Comma,
                Token::OpenBracket,
                Token::Number(3.0),
                Token::Comma,
                Token::UnaryMinus,
                Token::Number(4.0),
                Token::CloseBracket,
                Token::CloseBracket,
            ]
        );
    }

    #[test]
    fn tokenize_minus_after_close_bracket_is_binary_subtraction() {
        // [1,2] - 3  -- here the "-" comes after "]", so it is NOT unary
        let tokens = Lexer::tokenize("[1,2] - 3").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::OpenBracket,
                Token::Number(1.0),
                Token::Comma,
                Token::Number(2.0),
                Token::CloseBracket,
                Token::Op(Operator::Subtraction),
                Token::Number(3.0),
            ]
        );
    }

    // ---------- Numbers ----------

    #[test]
    fn tokenize_simple_integer() {
        let tokens = Lexer::tokenize("42").unwrap();
        assert_eq!(tokens, vec![Token::Number(42.0)]);
    }

    #[test]
    fn tokenize_decimal_number() {
        let tokens = Lexer::tokenize("3.14").unwrap();
        assert_eq!(tokens, vec![Token::Number(3.14)]);
    }

    #[test]
    fn tokenize_number_starting_with_dot() {
        let tokens = Lexer::tokenize(".5").unwrap();
        assert_eq!(tokens, vec![Token::Number(0.5)]);
    }

    #[test]
    fn tokenize_number_ending_with_dot() {
        let tokens = Lexer::tokenize("5.").unwrap();
        assert_eq!(tokens, vec![Token::Number(5.0)]);
    }

    #[test]
    fn tokenize_number_with_two_dots_is_error() {
        assert!(Lexer::tokenize("1.2.3").is_err());
    }

    // ---------- Words: variables, functions, constants ----------

    #[test]
    fn tokenize_recognizes_function_name() {
        let tokens = Lexer::tokenize("sin").unwrap();
        assert_eq!(
            tokens,
            vec![Token::Func(Function::Unary(UnaryFunction::Sin))]
        );
    }

    #[test]
    fn tokenize_recognizes_constant_name() {
        let tokens = Lexer::tokenize("pi").unwrap();
        assert_eq!(tokens, vec![Token::Cons(Constant::Pi)]);
    }

    #[test]
    fn tokenize_unknown_word_becomes_variable() {
        let tokens = Lexer::tokenize("xyz").unwrap();
        assert_eq!(tokens, vec![Token::Variable("xyz".to_string())]);
    }

    #[test]
    fn tokenize_variable_with_underscore_and_digits() {
        let tokens = Lexer::tokenize("var_1").unwrap();
        assert_eq!(tokens, vec![Token::Variable("var_1".to_string())]);
    }

    #[test]
    fn tokenize_word_is_case_insensitive_for_keywords() {
        let tokens = Lexer::tokenize("SIN").unwrap();
        assert_eq!(
            tokens,
            vec![Token::Func(Function::Unary(UnaryFunction::Sin))]
        );
    }

    // ---------- Composite symbols ----------

    #[test]
    fn tokenize_composite_operators() {
        assert_eq!(
            Lexer::tokenize(">=").unwrap(),
            vec![Token::LogicalOp(LogicalOperators::GreaterEqual)]
        );
        assert_eq!(
            Lexer::tokenize("!=").unwrap(),
            vec![Token::LogicalOp(LogicalOperators::NotEqual)]
        );
        assert_eq!(
            Lexer::tokenize("&&").unwrap(),
            vec![Token::LogicalOp(LogicalOperators::LogicalAnd)]
        );
    }

    #[test]
    fn tokenize_single_pipe_without_pair_is_error() {
        assert!(Lexer::tokenize("|").is_err());
    }

    #[test]
    fn tokenize_single_ampersand_without_pair_is_error() {
        assert!(Lexer::tokenize("&").is_err());
    }

    // ---------- Whitespace ----------

    #[test]
    fn tokenize_ignores_whitespace() {
        let tokens = Lexer::tokenize("  3   +   4  ").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Number(3.0),
                Token::Op(Operator::Addition),
                Token::Number(4.0)
            ]
        );
    }

    // ---------- Regression: Fix 1 (infinite loop with Unicode) ----------

    #[test]
    fn tokenize_unicode_letter_does_not_hang() {
        // Runs in a separate thread with a timeout: if the fix is not
        // applied, this expression hangs in an infinite loop in the lexer.
        // We prefer failing the test after 2s over hanging the whole suite.
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let result = Lexer::tokenize("π");
            let _ = tx.send(result);
        });

        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(_) => {
                // It did not hang -- that is what matters here. Accepts both
                // reconhecer 'π' quanto rejeitar como caractere desconhecido.
            }
            Err(_) => {
                panic!("Lexer::tokenize(\"π\") did not return within 2s -- infinite loop suspected")
            }
        }
    }

    #[test]
    fn tokenize_mixed_unicode_and_ascii_word_does_not_hang() {
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let result = Lexer::tokenize("año");
            let _ = tx.send(result);
        });

        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(_) => {}
            Err(_) => panic!(
                "Lexer::tokenize(\"año\") did not return within 2s -- infinite loop suspected"
            ),
        }
    }

    // ---------- Regression: Fix 2 (UnaryMinus) ----------

    #[test]
    fn tokenize_leading_minus_produces_unary_minus() {
        let tokens = Lexer::tokenize("-3").unwrap();
        assert_eq!(tokens, vec![Token::UnaryMinus, Token::Number(3.0)]);
    }

    #[test]
    fn tokenize_minus_between_operands_produces_binary_subtraction() {
        let tokens = Lexer::tokenize("3 - 5").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Number(3.0),
                Token::Op(Operator::Subtraction),
                Token::Number(5.0)
            ]
        );
    }

    #[test]
    fn tokenize_minus_after_open_paren_is_unary() {
        let tokens = Lexer::tokenize("(-3)").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::OpenParen,
                Token::UnaryMinus,
                Token::Number(3.0),
                Token::CloseParen
            ]
        );
    }

    #[test]
    fn tokenize_minus_after_operator_is_unary() {
        // 3 + -5
        let tokens = Lexer::tokenize("3 + -5").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Number(3.0),
                Token::Op(Operator::Addition),
                Token::UnaryMinus,
                Token::Number(5.0),
            ]
        );
    }

    #[test]
    fn tokenize_minus_after_comma_is_unary() {
        // pow(2, -3)
        let tokens = Lexer::tokenize("pow(2, -3)").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Func(Function::Binary(BinaryFunction::Pow)),
                Token::OpenParen,
                Token::Number(2.0),
                Token::Comma,
                Token::UnaryMinus,
                Token::Number(3.0),
                Token::CloseParen,
            ]
        );
    }

    #[test]
    fn tokenize_double_minus_is_binary_then_unary() {
        // 3 - -5  =>  Op(Subtraction) seguido de UnaryMinus
        let tokens = Lexer::tokenize("3 - -5").unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Number(3.0),
                Token::Op(Operator::Subtraction),
                Token::UnaryMinus,
                Token::Number(5.0),
            ]
        );
    }
}
