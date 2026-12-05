use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum DomainError {
    Generic(String),
    DataParsing {
        field_name: String,
        target_type: String,
        failed_value: String,
        cause: String,
    },
}

impl DomainError {
    pub fn generic(message: impl Into<String>) -> Self {
        DomainError::Generic(message.into())
    }

    pub fn data_parsing(
        field_name: impl Into<String>,
        target_type: impl Into<String>,
        failed_value: impl Into<String>,
        cause: impl fmt::Display,
    ) -> Self {
        DomainError::DataParsing {
            field_name: field_name.into(),
            target_type: target_type.into(),
            failed_value: failed_value.into(),
            cause: cause.to_string(),
        }
    }
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DomainError::Generic(msg) => write!(f, "{msg}"),
            DomainError::DataParsing {
                field_name,
                target_type,
                failed_value,
                cause,
            } => write!(
                f,
                "Failed to parse field [{field_name}] as [{target_type}] from value '{failed_value}'. Cause: '{cause}'."
            ),
        }
    }
}

impl Error for DomainError {}
