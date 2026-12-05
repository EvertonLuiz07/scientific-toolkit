#[cfg(test)]
mod tests {
    use scientific_toolkit::toolkit::math::domain::binary_function::BinaryFunction;

    use scientific_toolkit::toolkit::math::domain::math_function::MathFunction;
    use std::str::FromStr;

    #[test]
    fn pow_computes_correctly() {
        assert_eq!(BinaryFunction::Pow.eval(2.0, 3.0).unwrap(), 8.0);
    }

    #[test]
    fn pow_zero_to_negative_exponent_is_error() {
        assert!(BinaryFunction::Pow.eval(0.0, -1.0).is_err());
    }

    #[test]
    fn pow_negative_base_with_fractional_exponent_is_error() {
        assert!(BinaryFunction::Pow.eval(-2.0, 0.5).is_err());
    }

    #[test]
    fn fmod_by_zero_is_error() {
        assert!(BinaryFunction::Fmod.eval(5.0, 0.0).is_err());
    }

    #[test]
    fn fmod_computes_correctly() {
        assert_eq!(BinaryFunction::Fmod.eval(5.0, 3.0).unwrap(), 2.0);
    }

    #[test]
    fn log_base_with_invalid_base_is_error() {
        assert!(BinaryFunction::LogBase.eval(10.0, 1.0).is_err()); // base == 1
        assert!(BinaryFunction::LogBase.eval(10.0, -2.0).is_err()); // base negativa
        assert!(BinaryFunction::LogBase.eval(-10.0, 2.0).is_err()); // valor negativo
    }

    #[test]
    fn log_base_computes_correctly() {
        assert_eq!(BinaryFunction::LogBase.eval(8.0, 2.0).unwrap(), 3.0);
    }

    #[test]
    fn max_and_min_pick_correct_value() {
        assert_eq!(BinaryFunction::Max.eval(3.0, 7.0).unwrap(), 7.0);
        assert_eq!(BinaryFunction::Min.eval(3.0, 7.0).unwrap(), 3.0);
    }

    #[test]
    fn step_returns_zero_or_one() {
        assert_eq!(BinaryFunction::Step.eval(5.0, 3.0).unwrap(), 0.0);
        assert_eq!(BinaryFunction::Step.eval(3.0, 5.0).unwrap(), 1.0);
    }

    #[test]
    fn string_to_enum_parses_valid_name() {
        assert_eq!(
            BinaryFunction::from_str("pow").unwrap(),
            BinaryFunction::Pow
        );
        assert_eq!(
            BinaryFunction::from_str("log_base").unwrap(),
            BinaryFunction::LogBase
        );
    }

    #[test]
    fn string_to_enum_rejects_unknown_name() {
        assert!(BinaryFunction::from_str("nope").is_err());
    }

    #[test]
    fn apply_with_wrong_arity_fails() {
        assert!(BinaryFunction::Pow.apply(&[1.0]).is_err());
        assert!(BinaryFunction::Pow.apply(&[1.0, 2.0, 3.0]).is_err());
    }

    #[test]
    fn apply_with_correct_arity_matches_eval() {
        assert_eq!(BinaryFunction::Hypot.apply(&[3.0, 4.0]).unwrap(), 5.0);
    }
}
