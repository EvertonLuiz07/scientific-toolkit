use scientific_toolkit::toolkit::errors::DomainError;
use scientific_toolkit::toolkit::evaluation::Context;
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

    fn matrix(expr: &str) -> (usize, usize, Vec<f64>) {
        let value = eval(expr).unwrap();
        let m = value.as_matrix().unwrap();
        (m.rows(), m.cols(), m.data().to_vec())
    }

    #[test]
    fn parses_row_vector() {
        assert_eq!(matrix("[1, 2, 3]"), (1, 3, vec![1.0, 2.0, 3.0]));
    }

    #[test]
    fn parses_2x2_matrix() {
        assert_eq!(matrix("[[1, 2], [3, 4]]"), (2, 2, vec![1.0, 2.0, 3.0, 4.0]));
    }

    #[test]
    fn parses_column_vector() {
        assert_eq!(matrix("[[1], [2]]"), (2, 1, vec![1.0, 2.0]));
    }

    #[test]
    fn matrix_elements_can_be_expressions() {
        assert_eq!(matrix("[1 + 1, 2 * 3, -4]"), (1, 3, vec![2.0, 6.0, -4.0]));
    }

    #[test]
    fn matrix_elements_can_use_variables_and_functions() {
        let mut ctx = Context::new();
        ctx.set_number("x", 4.0);
        let value = eval_with("[x, sqrt(x), max(x, 9)]", &mut ctx).unwrap();
        assert_eq!(value.as_matrix().unwrap().data(), &[4.0, 2.0, 9.0]);
    }

    #[test]
    fn determinant_of_matrix_literal_evaluates() {
        let det = eval("determinant([[1, 2], [3, 4]])")
            .unwrap()
            .as_number()
            .unwrap();
        assert!((det - -2.0).abs() < 1e-9);
    }

    #[test]
    fn transpose_of_matrix_literal_evaluates() {
        let value = eval("transpose([[1, 2, 3]])").unwrap();
        let m = value.as_matrix().unwrap();
        assert_eq!((m.rows(), m.cols()), (3, 1));
    }

    #[test]
    fn matrix_can_be_assigned_and_reused() {
        let mut ctx = Context::new();
        eval_with("m = [[1, 2], [3, 4]]", &mut ctx).unwrap();
        let det = eval_with("determinant(m)", &mut ctx)
            .unwrap()
            .as_number()
            .unwrap();
        assert!((det - -2.0).abs() < 1e-9);
    }

    #[test]
    fn ragged_rows_are_error() {
        assert!(eval("[[1, 2], [3]]").is_err());
    }

    #[test]
    fn mixed_rows_and_scalars_is_error() {
        assert!(eval("[[1, 2], 3]").is_err());
    }

    #[test]
    fn empty_element_is_error() {
        assert!(eval("[1, , 2]").is_err());
    }

    #[test]
    fn assignment_inside_matrix_is_error() {
        assert!(eval("[x = 1, 2]").is_err());
    }

    #[test]
    fn three_level_nesting_is_error() {
        assert!(eval("[[[1]]]").is_err());
    }

    #[test]
    fn matrix_arithmetic_is_not_supported_yet() {
        let err = eval("[1, 2] + [3, 4]").unwrap_err();
        assert!(err.to_string().contains("not supported for matrices"));
    }
}
