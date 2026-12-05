#[cfg(test)]
mod tests {
    use scientific_toolkit::toolkit::math::domain::unary_function::UnaryFunction;

    use scientific_toolkit::toolkit::math::domain::math_function::MathFunction;
    use std::str::FromStr;

    #[test]
    fn sqrt_of_negative_returns_error() {
        assert!(UnaryFunction::Sqrt.eval(-4.0).is_err());
    }

    #[test]
    fn sqrt_of_positive_returns_correct_value() {
        assert_eq!(UnaryFunction::Sqrt.eval(4.0).unwrap(), 2.0);
    }

    #[test]
    fn ln_of_zero_or_negative_returns_error() {
        assert!(UnaryFunction::Ln.eval(0.0).is_err());
        assert!(UnaryFunction::Ln.eval(-1.0).is_err());
    }

    #[test]
    fn asin_outside_range_returns_error() {
        assert!(UnaryFunction::Asin.eval(1.5).is_err());
        assert!(UnaryFunction::Asin.eval(-1.5).is_err());
    }

    #[test]
    fn acosh_below_one_returns_error() {
        assert!(UnaryFunction::Acosh.eval(0.5).is_err());
    }

    #[test]
    fn atanh_at_boundaries_returns_error() {
        assert!(UnaryFunction::Atanh.eval(1.0).is_err());
        assert!(UnaryFunction::Atanh.eval(-1.0).is_err());
    }

    #[test]
    fn abs_of_negative_returns_positive() {
        assert_eq!(UnaryFunction::Abs.eval(-7.0).unwrap(), 7.0);
    }

    #[test]
    fn string_to_enum_parses_valid_name_case_insensitive() {
        assert_eq!(UnaryFunction::from_str("SIN").unwrap(), UnaryFunction::Sin);
        assert_eq!(
            UnaryFunction::from_str("  cos  ").unwrap(),
            UnaryFunction::Cos
        );
    }

    #[test]
    fn string_to_enum_rejects_unknown_name() {
        assert!(UnaryFunction::from_str("banana").is_err());
    }

    #[test]
    fn string_to_enum_rejects_blank_input() {
        assert!(UnaryFunction::from_str("   ").is_err());
    }

    #[test]
    fn apply_with_wrong_arity_fails() {
        assert!(UnaryFunction::Abs.apply(&[1.0, 2.0]).is_err());
        assert!(UnaryFunction::Abs.apply(&[]).is_err());
    }

    #[test]
    fn apply_with_correct_arity_matches_eval() {
        let result = UnaryFunction::Sqrt.apply(&[9.0]).unwrap();
        assert_eq!(result, 3.0);
    }

    #[test]
    fn arity_is_always_one() {
        for f in UnaryFunction::ALL {
            assert_eq!(f.arity(), 1);
        }
    }
}
