use scientific_toolkit::toolkit::math::domain::matrix::Matrix;
use scientific_toolkit::toolkit::math::domain::matrix_function::MatrixFunction;
use scientific_toolkit::toolkit::math::domain::value::Value;

use std::str::FromStr;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_returns_correct_string() {
        assert_eq!(MatrixFunction::Transpose.name(), "transpose");
        assert_eq!(MatrixFunction::Determinant.name(), "determinant");
        assert_eq!(MatrixFunction::Inverse.name(), "inverse");
    }

    #[test]
    fn string_to_enum_parses_valid_name() {
        assert_eq!(
            MatrixFunction::from_str("transpose").unwrap(),
            MatrixFunction::Transpose
        );
        assert_eq!(
            MatrixFunction::from_str("determinant").unwrap(),
            MatrixFunction::Determinant
        );
    }

    #[test]
    fn string_to_enum_is_case_insensitive() {
        assert_eq!(
            MatrixFunction::from_str("INVERSE").unwrap(),
            MatrixFunction::Inverse
        );
    }

    #[test]
    fn string_to_enum_rejects_unknown_name() {
        assert!(MatrixFunction::from_str("banana").is_err());
    }

    #[test]
    fn arity_is_always_one() {
        for f in MatrixFunction::ALL {
            assert_eq!(f.arity(), 1);
        }
    }

    #[test]
    fn eval_transpose_returns_matrix_variant() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        let result = MatrixFunction::Transpose.eval(&m).unwrap();

        match result {
            Value::Matrix(t) => assert_eq!(t.data(), &[1.0, 3.0, 2.0, 4.0]),
            Value::Number(_) => panic!("expected Value::Matrix, got Value::Number"),
        }
    }

    #[test]
    fn eval_determinant_returns_number_variant() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        let result = MatrixFunction::Determinant.eval(&m).unwrap();

        match result {
            Value::Number(n) => assert_eq!(n, -2.0),
            Value::Matrix(_) => panic!("expected Value::Number, got Value::Matrix"),
        }
    }

    #[test]
    fn eval_inverse_of_singular_matrix_propagates_error() {
        let m = Matrix::new(2, 2, vec![1.0, 2.0, 2.0, 4.0]).unwrap();
        assert!(MatrixFunction::Inverse.eval(&m).is_err());
    }

    #[test]
    fn eval_determinant_of_non_square_propagates_error() {
        let m = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        assert!(MatrixFunction::Determinant.eval(&m).is_err());
    }
}
