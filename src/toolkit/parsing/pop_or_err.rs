use crate::toolkit::errors::DomainError;

pub trait StackExt<T> {
    fn pop_or_err(&mut self, context: &str) -> Result<T, DomainError>;
}

impl<T> StackExt<T> for Vec<T> {
    fn pop_or_err(&mut self, context: &str) -> Result<T, DomainError> {
        self.pop()
            .ok_or_else(|| DomainError::generic(context.to_string()))
    }
}
