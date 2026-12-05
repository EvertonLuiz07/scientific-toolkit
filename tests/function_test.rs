use scientific_toolkit::toolkit::math::domain::binary_function::BinaryFunction;
use scientific_toolkit::toolkit::math::domain::function::Function;
use scientific_toolkit::toolkit::math::domain::matrix::Matrix;
use scientific_toolkit::toolkit::math::domain::matrix_function::MatrixFunction;
use scientific_toolkit::toolkit::math::domain::ternary::TernaryFunction;
use scientific_toolkit::toolkit::math::domain::unary_function::UnaryFunction;
use scientific_toolkit::toolkit::math::domain::value::Value;
use std::str::FromStr;

// ---------- Integration with MatrixFunction ----------

#[test]
fn string_to_enum_resolves_matrix_function() {
    let f = Function::from_str("transpose").unwrap();
    assert_eq!(f, Function::Matrix(MatrixFunction::Transpose));
}

#[test]
fn name_delegates_to_matrix_function() {
    let f = Function::Matrix(MatrixFunction::Determinant);
    assert_eq!(f.name(), "determinant");
}

#[test]
fn arity_delegates_to_matrix_function() {
    assert_eq!(Function::Matrix(MatrixFunction::Inverse).arity(), 1);
}

#[test]
fn all_includes_matrix_functions() {
    let all: Vec<Function> = Function::all().collect();
    let expected_len = UnaryFunction::ALL.len()
        + BinaryFunction::ALL.len()
        + TernaryFunction::ALL.len()
        + MatrixFunction::ALL.len();

    assert_eq!(all.len(), expected_len);
}

#[test]
fn eval_scalar_on_matrix_function_is_error() {
    let f = Function::Matrix(MatrixFunction::Transpose);
    assert!(f.eval_scalar(&[1.0]).is_err());
}

#[test]
fn eval_matrix_on_scalar_function_is_error() {
    let f = Function::Unary(UnaryFunction::Sin);
    let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
    assert!(f.eval_matrix(&m).is_err());
}

#[test]
fn eval_matrix_on_matrix_function_succeeds() {
    let f = Function::Matrix(MatrixFunction::Determinant);
    let m = Matrix::new(2, 2, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
    let result = f.eval_matrix(&m).unwrap();
    assert_eq!(result, Value::Number(-2.0));
}

// ---------- Testes originais (Unary/Binary/Ternary), adaptados ----------

#[test]
fn string_to_enum_resolves_unary() {
    let f = Function::from_str("sin").unwrap();
    assert_eq!(f, Function::Unary(UnaryFunction::Sin));
}

#[test]
fn string_to_enum_resolves_binary() {
    let f = Function::from_str("pow").unwrap();
    assert_eq!(f, Function::Binary(BinaryFunction::Pow));
}

#[test]
fn string_to_enum_resolves_ternary() {
    let f = Function::from_str("clamp").unwrap();
    assert_eq!(f, Function::Ternary(TernaryFunction::Clamp));
}

#[test]
fn string_to_enum_rejects_unknown_name() {
    assert!(Function::from_str("banana").is_err());
}

#[test]
fn name_delegates_to_inner_function() {
    let f = Function::Unary(UnaryFunction::Sqrt);
    assert_eq!(f.name(), "sqrt");

    let f = Function::Binary(BinaryFunction::Pow);
    assert_eq!(f.name(), "pow");

    let f = Function::Ternary(TernaryFunction::Lerp);
    assert_eq!(f.name(), "lerp");
}

#[test]
fn arity_delegates_to_inner_function() {
    assert_eq!(Function::Unary(UnaryFunction::Abs).arity(), 1);
    assert_eq!(Function::Binary(BinaryFunction::Pow).arity(), 2);
    assert_eq!(Function::Ternary(TernaryFunction::Clamp).arity(), 3);
}

#[test]
fn eval_scalar_delegates_to_inner_function() {
    let f = Function::Unary(UnaryFunction::Sqrt);
    assert_eq!(f.eval_scalar(&[9.0]).unwrap(), 3.0);

    let f = Function::Binary(BinaryFunction::Hypot);
    assert_eq!(f.eval_scalar(&[3.0, 4.0]).unwrap(), 5.0);

    let f = Function::Ternary(TernaryFunction::Fma);
    assert_eq!(f.eval_scalar(&[2.0, 3.0, 4.0]).unwrap(), 10.0);
}

#[test]
fn eval_scalar_with_wrong_arity_fails() {
    let f = Function::Unary(UnaryFunction::Abs);
    assert!(f.eval_scalar(&[1.0, 2.0]).is_err());
}

#[test]
fn all_names_are_unique_across_categories() {
    let names: Vec<&str> = Function::all().map(|f| f.name()).collect();
    let mut sorted_names = names.clone();
    sorted_names.sort();
    sorted_names.dedup();

    assert_eq!(
        names.len(),
        sorted_names.len(),
        "Found duplicate function names across Unary/Binary/Ternary/Matrix categories"
    );
}
