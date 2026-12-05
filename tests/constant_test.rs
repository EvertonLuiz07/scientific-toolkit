#[cfg(test)]
mod tests {
    use scientific_toolkit::toolkit::math::domain::constant::Constant;

    use std::str::FromStr;

    #[test]
    fn pi_value_matches_std_consts() {
        assert_eq!(Constant::Pi.value(), std::f64::consts::PI);
    }

    #[test]
    fn tau_value_matches_std_consts() {
        assert_eq!(Constant::Tau.value(), std::f64::consts::TAU);
    }

    #[test]
    fn euler_value_matches_std_consts() {
        assert_eq!(Constant::Euler.value(), std::f64::consts::E);
    }

    #[test]
    fn phi_value_is_golden_ratio() {
        let expected = (1.0 + 5.0_f64.sqrt()) / 2.0;
        assert_eq!(Constant::Phi.value(), expected);
    }

    #[test]
    fn string_to_enum_parses_ascii_names() {
        assert_eq!(Constant::from_str("pi").unwrap(), Constant::Pi);
        assert_eq!(Constant::from_str("euler").unwrap(), Constant::Euler);
    }

    #[test]
    fn string_to_enum_parses_unicode_aliases() {
        assert_eq!(Constant::from_str("π").unwrap(), Constant::Pi);
        assert_eq!(Constant::from_str("τ").unwrap(), Constant::Tau);
        assert_eq!(Constant::from_str("φ").unwrap(), Constant::Phi);
    }

    #[test]
    fn string_to_enum_is_case_insensitive() {
        assert_eq!(Constant::from_str("PI").unwrap(), Constant::Pi);
    }

    #[test]
    fn string_to_enum_rejects_unknown_name() {
        assert!(Constant::from_str("banana").is_err());
    }

    #[test]
    fn string_to_enum_rejects_blank_input() {
        assert!(Constant::from_str("").is_err());
    }
}
