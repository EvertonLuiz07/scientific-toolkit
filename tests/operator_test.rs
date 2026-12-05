#[cfg(test)]
mod tests {
    use scientific_toolkit::toolkit::math::domain::operator::Operator;

    use std::str::FromStr;
    #[test]
    fn addition_computes_correctly() {
        assert_eq!(Operator::Addition.value(2.0, 3.0).unwrap(), 5.0);
    }

    #[test]
    fn subtraction_computes_correctly() {
        assert_eq!(Operator::Subtraction.value(5.0, 3.0).unwrap(), 2.0);
    }

    #[test]
    fn multiplication_computes_correctly() {
        assert_eq!(Operator::Multiplication.value(4.0, 3.0).unwrap(), 12.0);
    }

    #[test]
    fn exponentiation_computes_correctly() {
        assert_eq!(Operator::Exponentiation.value(2.0, 10.0).unwrap(), 1024.0);
    }

    #[test]
    fn division_by_zero_is_error() {
        assert!(Operator::Division.value(5.0, 0.0).is_err());
    }

    #[test]
    fn division_computes_correctly() {
        assert_eq!(Operator::Division.value(10.0, 4.0).unwrap(), 2.5);
    }

    #[test]
    fn modulo_by_zero_is_error() {
        assert!(Operator::Modulo.value(5.0, 0.0).is_err());
    }

    #[test]
    fn modulo_computes_correctly() {
        assert_eq!(Operator::Modulo.value(10.0, 3.0).unwrap(), 1.0);
    }

    #[test]
    fn string_to_enum_parses_valid_symbol() {
        assert_eq!(Operator::from_str("+").unwrap(), Operator::Addition);
        assert_eq!(Operator::from_str("^").unwrap(), Operator::Exponentiation);
    }

    #[test]
    fn string_to_enum_rejects_unknown_symbol() {
        assert!(Operator::from_str("&").is_err());
    }

    #[test]
    fn string_to_enum_rejects_blank_input() {
        assert!(Operator::from_str("   ").is_err());
    }
}
