use std::fmt::Display;

pub fn required_number_in_range<T>(
    value: T,
    min: T,
    max: T,
    operation_name: &str,
) -> Result<(), String>
where
    T: PartialOrd + Display,
{
    if value < min || value > max {
        return Err(format!(
            "{} must be between {} and {}, but was [{}]",
            operation_name, min, max, value
        ));
    }
    Ok(())
}

pub fn required_not_blank<S>(value: S, operation_name: &str) -> Result<(), String>
where
    S: AsRef<str> + Display,
{
    if value.as_ref().trim().is_empty() {
        return Err(format!(
            "{} is required and cannot be blank, but was [{}]",
            operation_name, value
        ));
    }
    Ok(())
}
