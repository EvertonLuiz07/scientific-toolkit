// tests/math_validator_test.rs
use scientific_toolkit::toolkit::math::domain::binary_function::BinaryFunction;
use scientific_toolkit::toolkit::math::domain::constant::Constant;
use scientific_toolkit::toolkit::math::domain::function::Function;
use scientific_toolkit::toolkit::math::domain::logical_operators::LogicalOperators;
use scientific_toolkit::toolkit::math::domain::operator::Operator;
use scientific_toolkit::toolkit::math::domain::token::Token;
use scientific_toolkit::toolkit::math::domain::unary_function::UnaryFunction;
use scientific_toolkit::toolkit::math::validator::math_validator::MathValidator;

#[cfg(test)]
mod tests {
    use super::*;

    // ---------- Brackets: balancing ----------

    #[test]
    fn unbalanced_extra_close_bracket_is_error() {
        // [1,2]]
        let tokens = vec![
            Token::OpenBracket,
            num(1.0),
            Token::Comma,
            num(2.0),
            Token::CloseBracket,
            Token::CloseBracket,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn unbalanced_missing_close_bracket_is_error() {
        // [1,2
        let tokens = vec![Token::OpenBracket, num(1.0), Token::Comma, num(2.0)];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn balanced_nested_brackets_is_valid() {
        // [[1,2],[3,4]]
        let tokens = vec![
            Token::OpenBracket,
            Token::OpenBracket,
            num(1.0),
            Token::Comma,
            num(2.0),
            Token::CloseBracket,
            Token::Comma,
            Token::OpenBracket,
            num(3.0),
            Token::Comma,
            num(4.0),
            Token::CloseBracket,
            Token::CloseBracket,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    #[test]
    fn mixing_paren_and_bracket_is_error() {
        // (1, 2]  -- opens with ( and closes with ]
        let tokens = vec![
            Token::OpenParen,
            num(1.0),
            Token::Comma,
            num(2.0),
            Token::CloseBracket,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    // ---------- Brackets: operator right after opening / before closing ----------

    #[test]
    fn binary_operator_right_after_open_bracket_is_error() {
        // [*1,2]
        let tokens = vec![
            Token::OpenBracket,
            op(Operator::Multiplication),
            num(1.0),
            Token::Comma,
            num(2.0),
            Token::CloseBracket,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn operator_right_before_close_bracket_is_error() {
        // [1,2+]
        let tokens = vec![
            Token::OpenBracket,
            num(1.0),
            Token::Comma,
            num(2.0),
            op(Operator::Addition),
            Token::CloseBracket,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn unary_minus_right_after_open_bracket_is_still_valid() {
        // [-1, 2]  -- regression case for the is_unary_context bug
        let tokens = vec![
            Token::OpenBracket,
            Token::UnaryMinus,
            num(1.0),
            Token::Comma,
            num(2.0),
            Token::CloseBracket,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    // ---------- Empty brackets ----------

    #[test]
    fn empty_brackets_is_error() {
        // []
        let tokens = vec![Token::OpenBracket, Token::CloseBracket];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    // ---------- Adjacency involving brackets ----------

    #[test]
    fn operand_followed_by_open_bracket_without_operator_is_error() {
        // 3[1,2]
        let tokens = vec![
            num(3.0),
            Token::OpenBracket,
            num(1.0),
            Token::Comma,
            num(2.0),
            Token::CloseBracket,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn close_bracket_followed_by_operand_without_operator_is_error() {
        // [1,2]3
        let tokens = vec![
            Token::OpenBracket,
            num(1.0),
            Token::Comma,
            num(2.0),
            Token::CloseBracket,
            num(3.0),
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn close_bracket_followed_by_open_paren_without_operator_is_error() {
        // [1,2](3)
        let tokens = vec![
            Token::OpenBracket,
            num(1.0),
            Token::Comma,
            num(2.0),
            Token::CloseBracket,
            Token::OpenParen,
            num(3.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn close_paren_followed_by_open_bracket_without_operator_is_error() {
        // (1+2)[3,4]
        let tokens = vec![
            Token::OpenParen,
            num(1.0),
            op(Operator::Addition),
            num(2.0),
            Token::CloseParen,
            Token::OpenBracket,
            num(3.0),
            Token::Comma,
            num(4.0),
            Token::CloseBracket,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    // ---------- "Valid" matrix used inside an operation (syntactically) ----------

    #[test]
    fn matrix_addition_expression_is_syntactically_valid() {
        // [1,2] + [3,4]  -- the validator only checks syntax, it knows nothing about dimensions
        let tokens = vec![
            Token::OpenBracket,
            num(1.0),
            Token::Comma,
            num(2.0),
            Token::CloseBracket,
            op(Operator::Addition),
            Token::OpenBracket,
            num(3.0),
            Token::Comma,
            num(4.0),
            Token::CloseBracket,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    // ---------- Regression: bugs found during review ----------

    #[test]
    fn close_paren_followed_by_open_paren_without_operator_is_error() {
        // (1+2)(3+4)  -- missing implicit operator between the groups
        let tokens = vec![
            Token::OpenParen,
            num(1.0),
            op(Operator::Addition),
            num(2.0),
            Token::CloseParen,
            Token::OpenParen,
            num(3.0),
            op(Operator::Addition),
            num(4.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn close_paren_followed_by_function_without_operator_is_error() {
        // (1+2)sin(3)
        let tokens = vec![
            Token::OpenParen,
            num(1.0),
            op(Operator::Addition),
            num(2.0),
            Token::CloseParen,
            func_unary(UnaryFunction::Sin),
            Token::OpenParen,
            num(3.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn binary_operator_right_after_open_paren_is_error() {
        // ( * 3 )
        let tokens = vec![
            Token::OpenParen,
            op(Operator::Multiplication),
            num(3.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn unary_minus_right_after_open_paren_is_still_valid() {
        // (-3)  -- unary minus must stay valid, it must not become a false positive
        let tokens = vec![
            Token::OpenParen,
            Token::UnaryMinus,
            num(3.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    #[test]
    fn logical_not_right_after_open_paren_is_still_valid() {
        // (!5)  -- LogicalNot is also unary, it must pass
        let tokens = vec![
            Token::OpenParen,
            Token::LogicalOp(LogicalOperators::LogicalNot),
            num(5.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    #[test]
    fn operator_right_before_close_paren_is_error() {
        // ( 3 + )
        let tokens = vec![
            Token::OpenParen,
            num(3.0),
            op(Operator::Addition),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn empty_parens_is_error() {
        // ()
        let tokens = vec![Token::OpenParen, Token::CloseParen];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn function_with_empty_parens_is_error() {
        // sin()
        let tokens = vec![
            func_unary(UnaryFunction::Sin),
            Token::OpenParen,
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn nested_function_call_is_still_valid() {
        // pow((1+2), 3)  -- ensures the fix did not break nested function calls
        let tokens = vec![
            func_binary(BinaryFunction::Pow),
            Token::OpenParen,
            Token::OpenParen,
            num(1.0),
            op(Operator::Addition),
            num(2.0),
            Token::CloseParen,
            Token::Comma,
            num(3.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    // --- helpers to keep the tests readable ---
    fn num(n: f64) -> Token {
        Token::Number(n)
    }
    fn op(o: Operator) -> Token {
        Token::Op(o)
    }
    fn func_unary(f: UnaryFunction) -> Token {
        Token::Func(Function::Unary(f))
    }
    fn func_binary(f: BinaryFunction) -> Token {
        Token::Func(Function::Binary(f))
    }

    // ---------- Basic structure ----------

    #[test]
    fn empty_tokens_is_error() {
        assert!(MathValidator::validate_expression(&[]).is_err());
    }

    // ---------- Parentheses ----------

    #[test]
    fn starts_with_close_paren_is_error() {
        let tokens = vec![Token::CloseParen, num(5.0)];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn ends_with_open_paren_is_error() {
        let tokens = vec![num(5.0), op(Operator::Addition), Token::OpenParen];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn unbalanced_extra_close_paren_is_error() {
        let tokens = vec![
            Token::OpenParen,
            num(1.0),
            Token::CloseParen,
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn unbalanced_missing_close_paren_is_error() {
        let tokens = vec![Token::OpenParen, num(1.0), op(Operator::Addition), num(2.0)];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn balanced_nested_parens_is_valid() {
        // ((1 + 2) * 3)
        let tokens = vec![
            Token::OpenParen,
            Token::OpenParen,
            num(1.0),
            op(Operator::Addition),
            num(2.0),
            Token::CloseParen,
            op(Operator::Multiplication),
            num(3.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    // ---------- Operator sequences ----------

    #[test]
    fn two_binary_operators_in_sequence_is_error() {
        // 3 + * 5
        let tokens = vec![
            num(3.0),
            op(Operator::Addition),
            op(Operator::Multiplication),
            num(5.0),
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn binary_followed_by_unary_minus_is_valid() {
        // 3 + -5
        let tokens = vec![
            num(3.0),
            op(Operator::Addition),
            Token::UnaryMinus,
            num(5.0),
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    #[test]
    fn logical_op_followed_by_not_is_valid() {
        // 3 && !5  (LogicalNot is unary, so it can follow another operator)
        let tokens = vec![
            num(3.0),
            Token::LogicalOp(LogicalOperators::LogicalAnd),
            Token::LogicalOp(LogicalOperators::LogicalNot),
            num(5.0),
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    // ---------- Adjacent operands ----------

    #[test]
    fn two_operands_in_sequence_is_error() {
        // 3 5
        let tokens = vec![num(3.0), num(5.0)];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn operand_followed_by_open_paren_without_operator_is_error() {
        // 3 (4+5)
        let tokens = vec![
            num(3.0),
            Token::OpenParen,
            num(4.0),
            op(Operator::Addition),
            num(5.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn operand_followed_by_function_without_operator_is_error() {
        // 3 sin(5)
        let tokens = vec![
            num(3.0),
            func_unary(UnaryFunction::Sin),
            Token::OpenParen,
            num(5.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn close_paren_followed_by_operand_without_operator_is_error() {
        // (3+4) 5
        let tokens = vec![
            Token::OpenParen,
            num(3.0),
            op(Operator::Addition),
            num(4.0),
            Token::CloseParen,
            num(5.0),
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    // ---------- Edge cases ----------

    #[test]
    fn starts_with_binary_only_operator_is_error() {
        // + 3
        let tokens = vec![op(Operator::Addition), num(3.0)];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn starts_with_unary_minus_is_valid() {
        // -3 + 5
        let tokens = vec![
            Token::UnaryMinus,
            num(3.0),
            op(Operator::Addition),
            num(5.0),
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    #[test]
    fn ends_with_operator_is_error() {
        // 3 +
        let tokens = vec![num(3.0), op(Operator::Addition)];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    // ---------- Functions ----------

    #[test]
    fn function_not_followed_by_open_paren_is_error() {
        // sin 5
        let tokens = vec![func_unary(UnaryFunction::Sin), num(5.0)];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn function_as_last_element_is_error() {
        // 3 + sin
        let tokens = vec![
            num(3.0),
            op(Operator::Addition),
            func_unary(UnaryFunction::Sin),
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn function_call_is_valid() {
        // sin(3)
        let tokens = vec![
            func_unary(UnaryFunction::Sin),
            Token::OpenParen,
            num(3.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    #[test]
    fn binary_function_call_is_valid() {
        // pow(2, 3)
        let tokens = vec![
            func_binary(BinaryFunction::Pow),
            Token::OpenParen,
            num(2.0),
            Token::Comma,
            num(3.0),
            Token::CloseParen,
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    // ---------- General valid cases ----------

    #[test]
    fn simple_addition_is_valid() {
        let tokens = vec![num(3.0), op(Operator::Addition), num(4.0)];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    #[test]
    fn constant_as_operand_is_valid() {
        // pi * 2
        let tokens = vec![
            Token::Cons(Constant::Pi),
            op(Operator::Multiplication),
            num(2.0),
        ];
        assert!(MathValidator::validate_expression(&tokens).is_ok());
    }

    #[test]
    fn equals_anywhere_is_error() {
        // x = 3  -- the parser strips the assignment prefix before validating
        let tokens = vec![Token::Variable("x".into()), Token::Equals, num(3.0)];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }

    #[test]
    fn equals_in_the_middle_is_error() {
        // 1 + x = 2
        let tokens = vec![
            num(1.0),
            op(Operator::Addition),
            Token::Variable("x".into()),
            Token::Equals,
            num(2.0),
        ];
        assert!(MathValidator::validate_expression(&tokens).is_err());
    }
}
