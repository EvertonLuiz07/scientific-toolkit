use crate::toolkit::validation as validator_utils;

use crate::toolkit::{
    errors::DomainError,
    math::{
        domain::{associative::Associative, priority::Priority, token::Token},
        validator::math_validator::MathValidator,
    },
    parsing::{lexer::Lexer, pop_or_err::StackExt, tree::node::Node},
};

pub struct Parser;

impl Parser {
    pub fn parse(expression: String) -> Result<Node, DomainError> {
        validator_utils::required_not_blank(&expression, "expression")
            .map_err(DomainError::generic)?;

        let tokens = Lexer::tokenize(expression.as_str())?;
        Self::parse_tokens(&tokens)
    }

    fn parse_tokens(tokens: &[Token]) -> Result<Node, DomainError> {
        if let [Token::Variable(name), Token::Equals, rest @ ..] = tokens {
            if rest.is_empty() {
                return Err(DomainError::generic("Assignment without a value"));
            }
            let value = Self::parse_tokens(rest)?;
            return Ok(Node::Assign(name.clone(), Box::new(value)));
        };
        Self::parse_expression(tokens)
    }

    fn parse_expression(tokens: &[Token]) -> Result<Node, DomainError> {
        MathValidator::validate_expression(tokens)?;

        let mut operators: Vec<Token> = Vec::new();
        let mut nodes: Vec<Node> = Vec::new();
        let mut prev: Option<&Token> = None;
        let mut i = 0;

        while i < tokens.len() {
            let token = &tokens[i];

            if token.is_bracket_open() {
                let end = Self::find_matching_bracket(tokens, i)
                    .ok_or_else(|| DomainError::generic("Unbalanced brackets"))?;
                let rows = Self::parse_matrix_rows(&tokens[i + 1..end])?;
                nodes.push(Node::MatrixLiteral(rows));
                prev = Some(&tokens[end]);
                i = end + 1;
                continue;
            }

            Self::process_token(token, prev, &mut operators, &mut nodes)?;
            prev = Some(token);
            i += 1;
        }

        while !operators.is_empty() {
            Self::resolve_top_operators(&mut operators, &mut nodes)?;
        }

        if nodes.len() != 1 {
            return Err(DomainError::generic(format!(
                "Failed to parse expression: expected exactly 1 result node, found {}",
                nodes.len()
            )));
        }

        nodes.pop_or_err("Failed to parse expression: no root node produced")
    }

    fn find_matching_bracket(tokens: &[Token], open: usize) -> Option<usize> {
        let mut depth = 0i32;
        for (i, t) in tokens.iter().enumerate().skip(open) {
            if t.is_bracket_open() {
                depth += 1;
            } else if t.is_bracket_close() {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
        }
        None
    }

    /// Splits on commas that are not nested inside parentheses or brackets.
    fn split_top_level(tokens: &[Token]) -> Result<Vec<&[Token]>, DomainError> {
        let mut parts = Vec::new();
        let mut depth = 0i32;
        let mut start = 0;

        for (i, t) in tokens.iter().enumerate() {
            if t.is_paren_open() || t.is_bracket_open() {
                depth += 1;
            } else if t.is_paren_close() || t.is_bracket_close() {
                depth -= 1;
                if depth < 0 {
                    return Err(DomainError::generic("Mismatched delimiters in matrix"));
                }
            } else if t.is_comma() && depth == 0 {
                parts.push(&tokens[start..i]);
                start = i + 1;
            }
        }
        parts.push(&tokens[start..]);
        Ok(parts)
    }

    fn is_bracket_literal(part: &[Token]) -> bool {
        part.first().is_some_and(|t| t.is_bracket_open())
            && Self::find_matching_bracket(part, 0) == Some(part.len() - 1)
    }

    fn parse_elements(tokens: &[Token]) -> Result<Vec<Node>, DomainError> {
        Self::split_top_level(tokens)?
            .into_iter()
            .map(Self::parse_expression)
            .collect()
    }

    /// `[1,2,3]` is one row; `[[1,2],[3,4]]` is a list of rows.
    fn parse_matrix_rows(inner: &[Token]) -> Result<Vec<Vec<Node>>, DomainError> {
        let parts = Self::split_top_level(inner)?;
        let literals = parts.iter().filter(|p| Self::is_bracket_literal(p)).count();

        let rows = if literals == 0 {
            vec![Self::parse_elements(inner)?]
        } else if literals == parts.len() {
            parts
                .iter()
                .map(|p| Self::parse_elements(&p[1..p.len() - 1]))
                .collect::<Result<Vec<_>, _>>()?
        } else {
            return Err(DomainError::generic(
                "Matrix cannot mix rows and scalar elements",
            ));
        };

        let width = rows[0].len();
        if rows.iter().any(|r| r.len() != width) {
            return Err(DomainError::generic(
                "Matrix rows must have the same length",
            ));
        }
        Ok(rows)
    }
    fn process_token(
        token: &Token,
        prev: Option<&Token>,
        stack_op: &mut Vec<Token>,
        stack_node: &mut Vec<Node>,
    ) -> Result<(), DomainError> {
        if token.is_number() || token.is_constant() {
            Self::handle_value(token, stack_node)?;
            return Ok(());
        }

        if let Some(var) = token.as_variable() {
            stack_node.push(Node::Variable(var));
            return Ok(());
        }

        if matches!(token, Token::Func(_)) || token.is_paren_open() {
            stack_op.push(token.clone());
            return Ok(());
        }

        if token.is_comma() || token.is_paren_close() {
            Self::resolve_until_open_paren(stack_op, stack_node)?;
            if token.is_paren_close() {
                Self::handle_close_paren(stack_op, stack_node)?;
            }
            return Ok(());
        }

        if Self::handle_special_context(token.clone(), prev, stack_op) {
            return Ok(());
        }

        if token.is_operator() {
            Self::handle_precedence(token.clone(), stack_op, stack_node)?;
            stack_op.push(token.clone());
            return Ok(());
        }

        Err(DomainError::generic(format!(
            "Unhandled token in parser: [{token}]"
        )))
    }

    fn handle_value(token: &Token, stack_node: &mut Vec<Node>) -> Result<(), DomainError> {
        match token {
            Token::Cons(c) => {
                stack_node.push(Node::Constant(*c));
                Ok(())
            }
            Token::Number(n) => {
                stack_node.push(Node::Number(*n));
                Ok(())
            }
            _ => Err(DomainError::generic(format!("Invalid value: [{token}]"))),
        }
    }

    fn resolve_until_open_paren(
        stack_op: &mut Vec<Token>,
        stack_node: &mut Vec<Node>,
    ) -> Result<(), DomainError> {
        while stack_op.last().is_some_and(|op| !op.is_paren_open()) {
            Self::resolve_top_operators(stack_op, stack_node)?;
        }
        Ok(())
    }

    fn handle_close_paren(
        stack_op: &mut Vec<Token>,
        stack_node: &mut Vec<Node>,
    ) -> Result<(), DomainError> {
        stack_op.pop();
        if stack_op
            .last()
            .is_some_and(|op| matches!(op, Token::Func(_)))
        {
            Self::resolve_top_operators(stack_op, stack_node)?;
        }
        Ok(())
    }

    fn reduce_function(token: Token, stack_node: &mut Vec<Node>) -> Result<(), DomainError> {
        let func = token
            .as_func()
            .ok_or(format!("Invalid token function: [{token}]"))
            .map_err(DomainError::generic)?;

        let mut args = Vec::with_capacity(func.arity());

        for _ in 0..func.arity() {
            let arg = stack_node.pop_or_err("Missing arguments")?;
            args.push(arg);
        }

        args.reverse();

        let func_node = Node::Function(*func, args);
        stack_node.push(func_node);

        Ok(())
    }

    fn reduce_operators(stack_node: &mut Vec<Node>, top: Token) -> Result<(), DomainError> {
        if stack_node.len() < 2 {
            return Err(DomainError::generic(format!(
                "Missing operands for: [{top}]"
            )));
        }

        let right = stack_node.pop().unwrap();
        let left = stack_node.pop().unwrap();

        let node = match top {
            Token::Op(op) => Node::Operator(op, Box::new(left), Box::new(right)),
            Token::LogicalOp(lp) if lp.is_binary() => {
                Node::LogicalOp(lp, Box::new(left), Box::new(right))
            }
            _ => {
                return Err(DomainError::generic(format!(
                    "Invalid binary operator: [{top}]"
                )));
            }
        };

        stack_node.push(node);

        Ok(())
    }

    fn reduce_unary_minus(stack_node: &mut Vec<Node>) -> Result<(), DomainError> {
        let operand = stack_node.pop_or_err("Missing operand")?;
        stack_node.push(Node::UnaryMinus(Box::new(operand)));
        Ok(())
    }

    fn reduce_logical_not(stack_node: &mut Vec<Node>) -> Result<(), DomainError> {
        let op = stack_node.pop_or_err("Missing operand")?;
        stack_node.push(Node::LogicalNot(Box::new(op)));
        Ok(())
    }

    fn resolve_top_operators(
        stack_op: &mut Vec<Token>,
        stack_node: &mut Vec<Node>,
    ) -> Result<(), DomainError> {
        let top = stack_op.pop_or_err("Empty stack")?;

        match top {
            Token::UnaryMinus => Self::reduce_unary_minus(stack_node)?,
            Token::LogicalOp(lp) if !lp.is_binary() => Self::reduce_logical_not(stack_node)?,
            Token::Func(_) => Self::reduce_function(top, stack_node)?,
            _ => Self::reduce_operators(stack_node, top)?,
        }
        Ok(())
    }

    fn handle_precedence(
        current: Token,
        stack_op: &mut Vec<Token>,
        stack_node: &mut Vec<Node>,
    ) -> Result<(), DomainError> {
        while stack_op.last().is_some_and(|op| op.is_operator()) {
            let top = stack_op.last().unwrap();

            let should_pop = if current.is_left_associative() {
                top.priority() >= current.priority()
            } else {
                top.priority() > current.priority()
            };

            if !should_pop {
                break;
            }

            Self::resolve_top_operators(stack_op, stack_node)?;
        }
        Ok(())
    }

    fn handle_special_context(
        current: Token,
        prev: Option<&Token>,
        stack_op: &mut Vec<Token>,
    ) -> bool {
        if !Token::is_unary_context(prev) {
            return false;
        }

        if current.is_logical_not() {
            stack_op.push(current);
            return true;
        }
        if current.is_subtraction() {
            stack_op.push(Token::UnaryMinus);
            return true;
        }

        current.is_addition()
    }
}
