use std::collections::HashMap;
use std::fmt::Display;

use crate::toolkit::{
    errors::DomainError,
    math::domain::{
        function::Function, logical_operators::LogicalOperators, matrix::Matrix, value::Value,
    },
    parsing::tree::node::Node,
};

/// Holds the variables visible to an expression.
#[derive(Debug, Clone, Default)]
pub struct Context {
    vars: HashMap<String, Value>,
}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, name: impl Into<String>, value: Value) {
        self.vars.insert(name.into(), value);
    }

    pub fn set_number(&mut self, name: impl Into<String>, value: f64) {
        self.set(name, Value::Number(value));
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.vars.get(name)
    }
}

fn scalar(value: Value, what: impl Display) -> Result<f64, DomainError> {
    value
        .as_number()
        .ok_or_else(|| DomainError::generic(format!("[{what}] is not supported for matrices yet")))
}

impl Node {
    pub fn evaluate(&self, ctx: &mut Context) -> Result<Value, DomainError> {
        match self {
            Node::Number(n) => Ok(Value::Number(*n)),
            Node::Constant(c) => Ok(Value::Number(c.value())),
            Node::Variable(name) => ctx
                .get(name)
                .cloned()
                .ok_or_else(|| DomainError::generic(format!("Undefined variable: [{name}]"))),
            Node::UnaryMinus(inner) => {
                let x = scalar(inner.evaluate(ctx)?, "unary minus")?;
                Ok(Value::Number(-x))
            }
            Node::LogicalNot(inner) => {
                let x = scalar(inner.evaluate(ctx)?, "!")?;
                Ok(Value::Number(LogicalOperators::LogicalNot.eval(0.0, x)))
            }
            Node::Operator(op, left, right) => {
                let a = scalar(left.evaluate(ctx)?, op)?;
                let b = scalar(right.evaluate(ctx)?, op)?;
                Ok(Value::Number(op.value(a, b)?))
            }
            Node::LogicalOp(op, left, right) => {
                let a = scalar(left.evaluate(ctx)?, op)?;
                let b = scalar(right.evaluate(ctx)?, op)?;
                Ok(Value::Number(op.eval(a, b)))
            }
            Node::Function(func, args) => match func {
                Function::Matrix(_) => {
                    let [arg] = args.as_slice() else {
                        return Err(DomainError::generic(format!(
                            "Function [{}] expects exactly 1 argument",
                            func.name()
                        )));
                    };
                    match arg.evaluate(ctx)? {
                        Value::Matrix(m) => func.eval_matrix(&m),
                        Value::Number(_) => Err(DomainError::generic(format!(
                            "Function [{}] requires a matrix argument",
                            func.name()
                        ))),
                    }
                }
                _ => {
                    let mut values = Vec::with_capacity(args.len());
                    for arg in args {
                        values.push(scalar(arg.evaluate(ctx)?, func.name())?);
                    }
                    func.eval_scalar(&values).map(Value::Number)
                }
            },
            Node::Assign(name, expr) => {
                let val = expr.evaluate(ctx)?;
                ctx.set(name.clone(), val.clone());
                Ok(val)
            }
            Node::MatrixLiteral(rows) => {
                let n_rows = rows.len();
                let n_cols = rows.first().map_or(0, |r| r.len());
                let mut data = Vec::with_capacity(n_rows * n_cols);

                for row in rows {
                    if row.len() != n_cols {
                        return Err(DomainError::generic(
                            "Matrix rows must have the same length",
                        ));
                    }
                    for element in row {
                        let value = element.evaluate(ctx)?.as_number().ok_or_else(|| {
                            DomainError::generic("Matrix elements must be numbers")
                        })?;
                        data.push(value);
                    }
                }
                Ok(Value::Matrix(Matrix::new(n_rows, n_cols, data)?))
            }
        }
    }
}
