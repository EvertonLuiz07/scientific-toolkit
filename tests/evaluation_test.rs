use scientific_toolkit::toolkit::errors::DomainError;
use scientific_toolkit::toolkit::evaluation::Context;
use scientific_toolkit::toolkit::math::domain::matrix::Matrix;
use scientific_toolkit::toolkit::math::domain::value::Value;
use scientific_toolkit::toolkit::parsing::parser::Parser;

#[cfg(test)]
mod tests {
    use super::*;

    fn eval_with(expr: &str, ctx: &mut Context) -> Result<Value, DomainError> {
        Parser::parse(expr.to_string())?.evaluate(ctx)
    }

    fn eval(expr: &str) -> Result<Value, DomainError> {
        eval_with(expr, &mut Context::new())
    }

    fn num(expr: &str) -> f64 {
        eval(expr).unwrap().as_number().unwrap()
    }

    fn matrix_ctx(name: &str, rows: usize, cols: usize, data: Vec<f64>) -> Context {
        let mut ctx = Context::new();
        ctx.set(name, Value::Matrix(Matrix::new(rows, cols, data).unwrap()));
        ctx
    }

    #[test]
    fn evaluates_number_literal() {
        assert_eq!(eval("42").unwrap(), Value::Number(42.0));
    }

    #[test]
    fn evaluates_constant() {
        assert!((num("pi") - std::f64::consts::PI).abs() < 1e-12);
    }

    #[test]
    fn evaluates_variable_from_context() {
        let mut ctx = Context::new();
        ctx.set_number("x", 3.0);
        assert_eq!(eval_with("x * 2", &mut ctx).unwrap(), Value::Number(6.0));
    }

    #[test]
    fn undefined_variable_is_error() {
        let err = eval("x + 1").unwrap_err();
        assert!(err.to_string().contains("Undefined variable"));
    }

    #[test]
    fn evaluates_nested_functions() {
        assert!((num("log10(1000) + ln(exp(5))") - 8.0).abs() < 1e-9);
    }

    #[test]
    fn evaluates_precedence_and_associativity() {
        assert_eq!(num("2^3^2"), 512.0);
        assert_eq!(num("10 * 3 + 2 ^ 2 ^ 2 / 4 - 5"), 29.0);
    }

    #[test]
    fn evaluates_stacked_unary_operators() {
        assert_eq!(num("-+-+-5"), -5.0);
        assert_eq!(num("--++--5"), 5.0);
    }

    #[test]
    fn logical_ops_return_one_or_zero() {
        assert_eq!(num("5 > 3"), 1.0);
        assert_eq!(num("5 < 3"), 0.0);
        assert_eq!(num("!0"), 1.0);
        assert_eq!(num("(5 > 3 && 2 < 4) || (10 == 9)"), 1.0);
    }

    #[test]
    fn division_by_zero_propagates_error() {
        assert!(eval("1 / 0").is_err());
    }

    #[test]
    fn domain_error_in_function_propagates() {
        assert!(eval("sqrt(-1)").is_err());
    }

    #[test]
    fn matrix_variable_in_scalar_operation_is_error() {
        let mut ctx = matrix_ctx("m", 1, 2, vec![1.0, 2.0]);
        let err = eval_with("m + 1", &mut ctx).unwrap_err();
        assert!(err.to_string().contains("not supported for matrices"));
    }

    #[test]
    fn scalar_function_on_matrix_is_error() {
        let mut ctx = matrix_ctx("m", 1, 2, vec![1.0, 2.0]);
        assert!(eval_with("sin(m)", &mut ctx).is_err());
    }

    #[test]
    fn determinant_of_matrix_variable_evaluates() {
        let mut ctx = matrix_ctx("m", 2, 2, vec![1.0, 2.0, 3.0, 4.0]);
        let det = eval_with("determinant(m)", &mut ctx)
            .unwrap()
            .as_number()
            .unwrap();
        assert!((det - -2.0).abs() < 1e-9);
    }

    #[test]
    fn transpose_of_matrix_variable_returns_matrix() {
        let mut ctx = matrix_ctx("m", 1, 2, vec![1.0, 2.0]);
        let result = eval_with("transpose(m)", &mut ctx).unwrap();
        let t = result.as_matrix().unwrap();
        assert_eq!((t.rows(), t.cols()), (2, 1));
    }

    #[test]
    fn matrix_function_on_scalar_is_error() {
        assert!(eval("determinant(3)").is_err());
    }

    #[test]
    fn assignment_stores_value_in_context() {
        let mut ctx = Context::new();
        let v = eval_with("x = 5", &mut ctx).unwrap();
        assert_eq!(v, Value::Number(5.0));
        assert_eq!(ctx.get("x"), Some(&Value::Number(5.0)));
    }

    #[test]
    fn assigned_variable_is_usable_in_next_expression() {
        let mut ctx = Context::new();
        eval_with("x = 5", &mut ctx).unwrap();
        assert_eq!(eval_with("x * 2", &mut ctx).unwrap(), Value::Number(10.0));
    }

    #[test]
    fn chained_assignment_is_right_associative() {
        let mut ctx = Context::new();
        eval_with("a = b = 3", &mut ctx).unwrap();
        assert_eq!(ctx.get("a"), Some(&Value::Number(3.0)));
        assert_eq!(ctx.get("b"), Some(&Value::Number(3.0)));
    }

    #[test]
    fn assignment_with_negative_value() {
        let mut ctx = Context::new();
        eval_with("x = -5", &mut ctx).unwrap();
        assert_eq!(ctx.get("x"), Some(&Value::Number(-5.0)));
    }

    #[test]
    fn assigning_to_constant_is_error() {
        assert!(eval("pi = 3").is_err());
        assert!(eval("e = 5").is_err());
    }

    #[test]
    fn assignment_without_value_is_error() {
        assert!(eval("x =").is_err());
    }
}
