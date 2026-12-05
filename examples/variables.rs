use scientific_toolkit::toolkit::evaluation::Context;
use scientific_toolkit::toolkit::parsing::parser::Parser;

fn run(ctx: &mut Context, expr: &str) {
    match Parser::parse(expr.to_string()).and_then(|node| node.evaluate(ctx)) {
        Ok(value) => println!("   {expr:<28} => {value:?}"),
        Err(err) => println!("   {expr:<28} => error: {err}"),
    }
}

fn main() {
    let mut ctx = Context::new();

    println!("1. Assignment and reuse:");
    run(&mut ctx, "x = 5");
    run(&mut ctx, "y = x * 2");
    run(&mut ctx, "x + y");
    println!();

    println!("2. Chained assignment (right-associative):");
    run(&mut ctx, "a = b = 3");
    run(&mut ctx, "a + b");
    println!();

    println!("3. Variables in functions and constants:");
    run(&mut ctx, "r = 2");
    run(&mut ctx, "area = pi * r ^ 2");
    run(&mut ctx, "sqrt(area / pi)");
    println!();

    println!("4. Variables injected from Rust:");
    ctx.set_number("g", 9.81);
    run(&mut ctx, "0.5 * g * 3 ^ 2");
    println!();

    println!("5. Errors:");
    run(&mut ctx, "unknown + 1");
    run(&mut ctx, "pi = 3");
    run(&mut ctx, "x =");
    run(&mut ctx, "1 + x = 2");
}
