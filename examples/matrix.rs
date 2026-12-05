
use scientific_toolkit::toolkit::evaluation::Context;
use scientific_toolkit::toolkit::parsing::parser::Parser;

fn run(ctx: &mut Context, expr: &str) {
    match Parser::parse(expr.to_string()).and_then(|node| node.evaluate(ctx)) {
        Ok(value) => println!("  {expr:<28} => {value:?}"),
        Err(err) => println!("  {expr:<28} => error: {err}"),
    }
}

fn main() {
    let mut ctx = Context::new();

    println!("1. Matrix literals:");
    run(&mut ctx, "[1, 2, 3]");
    run(&mut ctx, "[[1, 2], [3, 4]]");
    run(&mut ctx, "[[1], [2], [3]]");
    println!();

    println!("2. Matrix elements as expressions:");
    run(&mut ctx, "[1 + 2, 3 * 4, 2 ^ 3]");
    run(&mut ctx, "[[sqrt(16), 2], [3, 4]]");
    println!();

    println!("3. Variables inside matrices:");
    run(&mut ctx, "x = 5");
    run(&mut ctx, "y = 10");
    run(&mut ctx, "[x, y, x + y]");
    println!();

    println!("4. Matrix assignment and reuse:");
    run(&mut ctx, "m = [[1, 2], [3, 4]]");
    run(&mut ctx, "determinant(m)");
    run(&mut ctx, "transpose(m)");
    println!();

    println!("5. Matrix functions:");
    run(&mut ctx, "determinant([[2, 0], [0, 3]])");
    run(&mut ctx, "transpose([[1, 2, 3]])");
    println!();

    println!("6. Variables injected from Rust:");
    ctx.set_number("a", 2.5);
    ctx.set_number("b", 7.5);
    run(&mut ctx, "[a, b, a + b]");
    println!();

    println!("7. Errors:");
    run(&mut ctx, "[[1, 2], [3]]");
    run(&mut ctx, "[1, 2] + [3, 4]");
    run(&mut ctx, "determinant([1, 2, 3])");
    run(&mut ctx, "[unknown, 2]");
}

