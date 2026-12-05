use crate::toolkit::errors::DomainError;

pub trait MathFunction {
    fn arity(&self) -> usize;
    fn apply(&self, args: &[f64]) -> Result<f64, DomainError>;
}
