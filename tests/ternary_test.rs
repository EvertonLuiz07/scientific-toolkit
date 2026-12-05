#[cfg(test)]
mod tests {
    use scientific_toolkit::toolkit::math::domain::ternary::TernaryFunction;

    use scientific_toolkit::toolkit::math::domain::math_function::MathFunction;
    use std::str::FromStr;

    #[test]
    fn clamp_within_range_returns_value() {
        assert_eq!(TernaryFunction::Clamp.eval(5.0, 0.0, 10.0).unwrap(), 5.0);
    }

    #[test]
    fn clamp_outside_range_gets_clamped() {
        assert_eq!(TernaryFunction::Clamp.eval(-5.0, 0.0, 10.0).unwrap(), 0.0);
        assert_eq!(TernaryFunction::Clamp.eval(15.0, 0.0, 10.0).unwrap(), 10.0);
    }

    #[test]
    fn clamp_with_min_greater_than_max_is_error() {
        assert!(TernaryFunction::Clamp.eval(5.0, 10.0, 0.0).is_err());
    }

    #[test]
    fn ifelse_picks_correct_branch() {
        assert_eq!(TernaryFunction::IfElse.eval(1.0, 10.0, 20.0).unwrap(), 10.0);
        assert_eq!(TernaryFunction::IfElse.eval(0.0, 10.0, 20.0).unwrap(), 20.0);
    }

    #[test]
    fn lerp_computes_correctly() {
        // a=0, b=10, t=0.5 -> 0 + 0.5*(10-0) = 5
        assert_eq!(TernaryFunction::Lerp.eval(0.0, 10.0, 0.5).unwrap(), 5.0);
    }

    #[test]
    fn hypot3d_computes_correctly() {
        assert_eq!(TernaryFunction::Hypot3d.eval(2.0, 3.0, 6.0).unwrap(), 7.0);
    }

    #[test]
    fn fma_computes_correctly() {
        // a*b + c = 2*3 + 4 = 10
        assert_eq!(TernaryFunction::Fma.eval(2.0, 3.0, 4.0).unwrap(), 10.0);
    }

    #[test]
    fn string_to_enum_parses_valid_name() {
        assert_eq!(
            TernaryFunction::from_str("clamp").unwrap(),
            TernaryFunction::Clamp
        );
    }

    #[test]
    fn string_to_enum_rejects_unknown_name() {
        assert!(TernaryFunction::from_str("nope").is_err());
    }

    #[test]
    fn apply_with_wrong_arity_fails() {
        assert!(TernaryFunction::Clamp.apply(&[1.0, 2.0]).is_err());
    }

    #[test]
    fn apply_with_correct_arity_matches_eval() {
        let result = TernaryFunction::Fma.apply(&[2.0, 3.0, 4.0]).unwrap();
        assert_eq!(result, 10.0);
    }
}
