use scientific_toolkit::toolkit::errors::DomainError;
use scientific_toolkit::toolkit::parsing::parser::Parser;
use scientific_toolkit::toolkit::parsing::tree::node::Node;

fn main() {
    println!("========== PARSER DEMO ==========\n");

    // Parses and evaluates an expression; panics on parse or evaluation errors.
    let parse_and_eval = |expr: &str| -> f64 {
        let node = Parser::parse(expr.to_string())
            .unwrap_or_else(|err| panic!("Parse error in expression '{}': {:?}", expr, err));
        eval(&node)
            .unwrap_or_else(|err| panic!("Evaluation error in expression '{}': {:?}", expr, err))
    };

    println!("1. Nested math functions:");
    println!(
        "   sin(cos(tan(radians(45)))) = {}",
        parse_and_eval("sin(cos(tan(radians(45))))")
    );
    println!(
        "   log10(1000) + ln(exp(5)) = {}",
        parse_and_eval("log10(1000) + ln(exp(5))")
    );
    println!(
        "   ceil(3.14) + floor(3.14) + round(3.14) = {}",
        parse_and_eval("ceil(3.14) + floor(3.14) + round(3.14)")
    );
    println!();

    println!("2. Complex logical operators:");
    println!(
        "   (5 > 3 && 2 < 4) || (10 == 9) = {}",
        to_boolean(parse_and_eval("(5 > 3 && 2 < 4) || (10 == 9)"))
    );
    println!(
        "   (10 >= 10 && 5 != 6) && !(3 == 3) = {}",
        to_boolean(parse_and_eval("(10 >= 10 && 5 != 6) && !(3 == 3)"))
    );
    println!(
        "   !!!(1 > 0) = {}",
        to_boolean(parse_and_eval("!!!(1 > 0)"))
    );
    println!();

    println!("3. Boolean literals (1.0 = true, 0.0 = false):");
    println!(
        "   1.0 && 0.0 = {}",
        to_boolean(parse_and_eval("1.0 && 0.0"))
    );
    println!(
        "   1.0 || 0.0 = {}",
        to_boolean(parse_and_eval("1.0 || 0.0"))
    );
    println!(
        "   1.0 && 1.0 && !0.0 = {}",
        to_boolean(parse_and_eval("1.0 && 1.0 && !0.0"))
    );
    println!();

    println!("4. Expression with many terms:");
    let complex = "((15.5^3.2 + sqrt(7.8)) * (1 - 0.125) + max(15.5, 100.0) + min(7.8, 2.5) + \
                   abs(15.5 - 7.8) + pow(4.0, 2) + log10(15.5) + sin(radians(30)) * cos(radians(60))) / \
                   round(pi * 4.0) - floor(0.125 * 100) + ceil(15.5 / 3.2)";
    println!("   Expression: {}", complex);
    println!("   Result: {}", parse_and_eval(complex));
    println!();

    println!("5. Number formats:");
    println!("   .5 + .5 = {}", parse_and_eval(".5 + .5"));
    println!("   1000 + 0.001 = {}", parse_and_eval("1000 + 0.001"));
    println!("   255 + 10 = {}", parse_and_eval("255 + 10"));
    println!("   1000000 + 2000 = {}", parse_and_eval("1000000 + 2000"));
    println!();

    println!("6. Precedence and associativity:");
    println!("   2^3^2 = {}", parse_and_eval("2^3^2"));
    println!(
        "   10 * 3 + 2 ^ 2 ^ 2 / 4 - 5 = {}",
        parse_and_eval("10 * 3 + 2 ^ 2 ^ 2 / 4 - 5")
    );
    println!("   -+-+-5 = {}", parse_and_eval("-+-+-5"));
    println!("   --++--5 = {}", parse_and_eval("--++--5"));
    println!();

    println!("7. Trigonometry:");
    println!("   sin(pi/2) = {}", parse_and_eval("sin(pi/2)"));
    println!("   cos(0) = {}", parse_and_eval("cos(0)"));
    println!("   tan(pi/4) = {}", parse_and_eval("tan(pi/4)"));
    println!("   asin(1) * 2 = {}", parse_and_eval("asin(1) * 2"));
    println!("   acos(0) * 2 = {}", parse_and_eval("acos(0) * 2"));
    println!("   atan(1) * 4 = {}", parse_and_eval("atan(1) * 4"));
    println!();

    println!("8. Chained comparisons (C semantics):");
    println!("   5 > 3 > 1 = {}", to_boolean(parse_and_eval("5 > 3 > 1")));
    println!(
        "   10 >= 10 >= 5 = {}",
        to_boolean(parse_and_eval("10 >= 10 >= 5"))
    );
    println!(
        "   2 < 4 == 5 > 3 = {}",
        to_boolean(parse_and_eval("2 < 4 == 5 > 3"))
    );
    println!();

    println!("9. Syntax error handling:");
    let invalid_exprs = vec!["5 4", "5 + * 3", "((1 + 2)"];
    for expr in invalid_exprs {
        match Parser::parse(expr.to_string()) {
            Ok(node) => println!("   '{}' unexpectedly produced an AST: {:?}", expr, node),
            Err(e) => println!("   '{}' correctly rejected: {}", expr, e),
        }
    }
    println!();

    println!("10. Complex physics-style formula:");
    let formula = "((10.0 * 15.0^2)/2) + (10.0 * 9.81 * 25.0) + ((500.0 * 0.2^2)/2) + \
                   (10.0 * 9.81 * cos(radians(45.0)) * 0.3 * 10) + \
                   sin(radians(2*45.0)) * (15.0^2/9.81) + \
                   sqrt(2*10.0*9.81*25.0) + ln(10.0*9.81*25.0/500.0)";
    println!("   Result: {:.4}", parse_and_eval(formula));
    println!();

    println!("11. Stacked unary operators:");
    println!("   !!!1 = {}", to_boolean(parse_and_eval("!!!1")));
    println!("   !!-5 = {}", to_boolean(parse_and_eval("!!-5")));
    println!("   ---5 = {}", parse_and_eval("---5"));
    println!(
        "   !(1 > 0) && !(2 < 1) = {}",
        to_boolean(parse_and_eval("!(1 > 0) && !(2 < 1)"))
    );
    println!();

    println!("========== DEMO COMPLETE ==========");
}

fn to_boolean(value: f64) -> bool {
    (value - 1.0).abs() < 0.0001
}

// Minimal AST evaluator for the nodes returned by the parser.
// Variables and matrices are not supported yet.
fn eval(node: &Node) -> Result<f64, DomainError> {
    match node {
        Node::Number(n) => Ok(*n),
        Node::Constant(c) => Ok(c.value()),
        Node::UnaryMinus(expr) => Ok(-eval(expr)?),
        Node::LogicalNot(expr) => Ok(if eval(expr)? == 0.0 { 1.0 } else { 0.0 }),
        Node::Operator(op, left, right) => {
            let l = eval(left)?;
            let r = eval(right)?;
            op.value(l, r)
        }
        Node::LogicalOp(op, left, right) => {
            let l = eval(left)?;
            let r = eval(right)?;
            Ok(op.eval(l, r))
        }
        Node::Function(func, args) => {
            let evaluated_args: Vec<f64> = args
                .iter()
                .map(eval)
                .collect::<Result<Vec<f64>, DomainError>>()?;
            func.eval_scalar(&evaluated_args)
        }
        _ => Err(DomainError::generic(format!(
            "Unsupported node in demo evaluator: {:?}",
            node
        ))),
    }
}
