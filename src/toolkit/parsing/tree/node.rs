use crate::toolkit::math::domain::{
    constant::Constant, function::Function, logical_operators::LogicalOperators, matrix::Matrix,
    operator::Operator,
};

#[derive(Debug, PartialEq, Clone)]
pub enum Node {
    Number(f64),
    Variable(String),
    Constant(Constant),
    UnaryMinus(Box<Node>),
    LogicalNot(Box<Node>),
    Operator(Operator, Box<Node>, Box<Node>),
    LogicalOp(LogicalOperators, Box<Node>, Box<Node>),
    Function(Function, Vec<Node>),
    Matrix(Matrix),
    Assign(String, Box<Node>),
}
