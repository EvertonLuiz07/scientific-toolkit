// tests/parser_test.rs
use scientific_toolkit::toolkit::math::domain::binary_function::BinaryFunction;
use scientific_toolkit::toolkit::math::domain::constant::Constant;
use scientific_toolkit::toolkit::math::domain::function::Function;
use scientific_toolkit::toolkit::math::domain::logical_operators::LogicalOperators;
use scientific_toolkit::toolkit::math::domain::operator::Operator;
use scientific_toolkit::toolkit::math::domain::ternary::TernaryFunction;
use scientific_toolkit::toolkit::math::domain::unary_function::UnaryFunction;
use scientific_toolkit::toolkit::parsing::parser::Parser;
use scientific_toolkit::toolkit::parsing::tree::node::Node;

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Node {
        Parser::parse(s.to_string()).unwrap()
    }

    // ---------- Valores simples ----------

    #[test]
    fn parses_single_number() {
        assert_eq!(parse("42"), Node::Number(42.0));
    }

    #[test]
    fn parses_single_variable() {
        assert_eq!(parse("x"), Node::Variable("x".to_string()));
    }

    #[test]
    fn parses_single_constant() {
        assert_eq!(parse("pi"), Node::Constant(Constant::Pi));
    }

    // ---------- Simple binary operators ----------

    #[test]
    fn parses_simple_addition() {
        let node = parse("3 + 4");
        assert_eq!(
            node,
            Node::Operator(
                Operator::Addition,
                Box::new(Node::Number(3.0)),
                Box::new(Node::Number(4.0))
            )
        );
    }

    #[test]
    fn parses_simple_subtraction() {
        let node = parse("10 - 4");
        assert_eq!(
            node,
            Node::Operator(
                Operator::Subtraction,
                Box::new(Node::Number(10.0)),
                Box::new(Node::Number(4.0))
            )
        );
    }

    // ---------- Precedence ----------

    #[test]
    fn multiplication_has_higher_precedence_than_addition() {
        // 2 + 3 * 4  =>  2 + (3 * 4)
        let node = parse("2 + 3 * 4");
        let expected = Node::Operator(
            Operator::Addition,
            Box::new(Node::Number(2.0)),
            Box::new(Node::Operator(
                Operator::Multiplication,
                Box::new(Node::Number(3.0)),
                Box::new(Node::Number(4.0)),
            )),
        );
        assert_eq!(node, expected);
    }

    #[test]
    fn parentheses_override_precedence() {
        // (2 + 3) * 4
        let node = parse("(2 + 3) * 4");
        let expected = Node::Operator(
            Operator::Multiplication,
            Box::new(Node::Operator(
                Operator::Addition,
                Box::new(Node::Number(2.0)),
                Box::new(Node::Number(3.0)),
            )),
            Box::new(Node::Number(4.0)),
        );
        assert_eq!(node, expected);
    }

    // ---------- Associatividade ----------

    #[test]
    fn subtraction_is_left_associative() {
        // 10 - 3 - 2  =>  (10 - 3) - 2
        let node = parse("10 - 3 - 2");
        let expected = Node::Operator(
            Operator::Subtraction,
            Box::new(Node::Operator(
                Operator::Subtraction,
                Box::new(Node::Number(10.0)),
                Box::new(Node::Number(3.0)),
            )),
            Box::new(Node::Number(2.0)),
        );
        assert_eq!(node, expected);
    }

    #[test]
    fn exponentiation_is_right_associative() {
        // 2 ^ 3 ^ 2  =>  2 ^ (3 ^ 2)
        let node = parse("2 ^ 3 ^ 2");
        let expected = Node::Operator(
            Operator::Exponentiation,
            Box::new(Node::Number(2.0)),
            Box::new(Node::Operator(
                Operator::Exponentiation,
                Box::new(Node::Number(3.0)),
                Box::new(Node::Number(2.0)),
            )),
        );
        assert_eq!(node, expected);
    }

    // ---------- Unary ----------

    #[test]
    fn parses_leading_unary_minus() {
        let node = parse("-5");
        assert_eq!(node, Node::UnaryMinus(Box::new(Node::Number(5.0))));
    }

    #[test]
    fn parses_unary_minus_on_parenthesized_expression() {
        // -(2+3)
        let node = parse("-(2+3)");
        let inner = Node::Operator(
            Operator::Addition,
            Box::new(Node::Number(2.0)),
            Box::new(Node::Number(3.0)),
        );
        assert_eq!(node, Node::UnaryMinus(Box::new(inner)));
    }

    #[test]
    fn parses_unary_minus_on_variable() {
        let node = parse("-x");
        assert_eq!(
            node,
            Node::UnaryMinus(Box::new(Node::Variable("x".to_string())))
        );
    }

    #[test]
    fn parses_unary_minus_on_function_call() {
        // -sin(1)
        let node = parse("-sin(1)");
        let inner = Node::Function(Function::Unary(UnaryFunction::Sin), vec![Node::Number(1.0)]);
        assert_eq!(node, Node::UnaryMinus(Box::new(inner)));
    }

    #[test]
    fn parses_logical_not() {
        let node = parse("!1");
        assert_eq!(node, Node::LogicalNot(Box::new(Node::Number(1.0))));
    }

    // ---------- Logical operators ----------

    #[test]
    fn parses_logical_and() {
        let node = parse("1 && 0");
        assert_eq!(
            node,
            Node::LogicalOp(
                LogicalOperators::LogicalAnd,
                Box::new(Node::Number(1.0)),
                Box::new(Node::Number(0.0))
            )
        );
    }

    #[test]
    fn parses_comparison_operator() {
        let node = parse("3 > 2");
        assert_eq!(
            node,
            Node::LogicalOp(
                LogicalOperators::GreaterThan,
                Box::new(Node::Number(3.0)),
                Box::new(Node::Number(2.0))
            )
        );
    }

    // ---------- Functions ----------

    #[test]
    fn parses_unary_function_call() {
        let node = parse("sin(0)");
        assert_eq!(
            node,
            Node::Function(Function::Unary(UnaryFunction::Sin), vec![Node::Number(0.0)])
        );
    }

    #[test]
    fn parses_binary_function_call() {
        let node = parse("pow(2, 3)");
        assert_eq!(
            node,
            Node::Function(
                Function::Binary(BinaryFunction::Pow),
                vec![Node::Number(2.0), Node::Number(3.0)]
            )
        );
    }

    #[test]
    fn parses_ternary_function_call() {
        let node = parse("clamp(5, 0, 10)");
        assert_eq!(
            node,
            Node::Function(
                Function::Ternary(TernaryFunction::Clamp),
                vec![Node::Number(5.0), Node::Number(0.0), Node::Number(10.0)]
            )
        );
    }

    #[test]
    fn parses_function_call_with_expression_argument() {
        // sin(1 + 1)
        let node = parse("sin(1 + 1)");
        let arg = Node::Operator(
            Operator::Addition,
            Box::new(Node::Number(1.0)),
            Box::new(Node::Number(1.0)),
        );
        assert_eq!(
            node,
            Node::Function(Function::Unary(UnaryFunction::Sin), vec![arg])
        );
    }

    #[test]
    fn parses_nested_function_calls() {
        // pow(sin(0), 2)
        let node = parse("pow(sin(0), 2)");
        let sin_call = Node::Function(Function::Unary(UnaryFunction::Sin), vec![Node::Number(0.0)]);
        assert_eq!(
            node,
            Node::Function(
                Function::Binary(BinaryFunction::Pow),
                vec![sin_call, Node::Number(2.0)]
            )
        );
    }

    #[test]
    fn parses_binary_function_with_unary_minus_argument() {
        // pow(2, -3)
        let node = parse("pow(2, -3)");
        assert_eq!(
            node,
            Node::Function(
                Function::Binary(BinaryFunction::Pow),
                vec![
                    Node::Number(2.0),
                    Node::UnaryMinus(Box::new(Node::Number(3.0)))
                ]
            )
        );
    }

    // ---------- Complex expressions ----------

    #[test]
    fn parses_complex_nested_expression() {
        // (2 + 3) * sin(0) - 1
        let node = parse("(2 + 3) * sin(0) - 1");

        let sum = Node::Operator(
            Operator::Addition,
            Box::new(Node::Number(2.0)),
            Box::new(Node::Number(3.0)),
        );
        let sin_call = Node::Function(Function::Unary(UnaryFunction::Sin), vec![Node::Number(0.0)]);
        let mult = Node::Operator(Operator::Multiplication, Box::new(sum), Box::new(sin_call));
        let expected = Node::Operator(
            Operator::Subtraction,
            Box::new(mult),
            Box::new(Node::Number(1.0)),
        );

        assert_eq!(node, expected);
    }

    #[test]
    fn parses_constant_in_expression() {
        // 2 * pi
        let node = parse("2 * pi");
        assert_eq!(
            node,
            Node::Operator(
                Operator::Multiplication,
                Box::new(Node::Number(2.0)),
                Box::new(Node::Constant(Constant::Pi))
            )
        );
    }

    // ---------- Erros esperados ----------

    #[test]
    fn empty_expression_is_error() {
        assert!(Parser::parse("".to_string()).is_err());
    }

    #[test]
    fn blank_expression_is_error() {
        assert!(Parser::parse("   ".to_string()).is_err());
    }

    #[test]
    fn invalid_syntax_is_error() {
        assert!(Parser::parse("3 + * 4".to_string()).is_err());
    }

    #[test]
    fn unbalanced_parens_is_error() {
        assert!(Parser::parse("(3 + 4".to_string()).is_err());
    }

    #[test]
    fn wrong_function_arity_is_error() {
        // pow expects 2 arguments, only 1 here
        assert!(Parser::parse("pow(2)".to_string()).is_err());
    }

    // ---------- Regression: unimplemented bracket must fail, not pass silently ----------

    #[test]
    fn matrix_literal_is_error_until_matrix_parser_exists() {
        // This documents the CURRENT state: [] has no MatrixParser yet.
        // Once this is implemented, this test will start failing
        // (because it will stop returning an error) -- that is the signal to come back and update it
        // with a success test that expects Node::Matrix.
        let result = Parser::parse("[1,2]".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn unary_plus_is_treated_as_identity() {
        // 3 + +4  =>  3 + 4  (the unary '+' produces no node of its own, it is discarded)
        let node = parse("3 + +4");
        assert_eq!(
            node,
            Node::Operator(
                Operator::Addition,
                Box::new(Node::Number(3.0)),
                Box::new(Node::Number(4.0))
            )
        );
    }

    #[test]
    fn chained_unary_plus_and_minus_resolves_correctly() {
        // -+-+-5  =>  -5  (odd number of effective minus signs)
        let node = parse("-+-+-5");
        // -( +( -( +( -5 ) ) ) ) -- the '+' signs vanish, leaving a chain of UnaryMinus
        let expected = Node::UnaryMinus(Box::new(Node::UnaryMinus(Box::new(Node::UnaryMinus(
            Box::new(Node::Number(5.0)),
        )))));
        assert_eq!(node, expected);
    }
}
