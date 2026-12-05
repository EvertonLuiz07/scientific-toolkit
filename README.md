# scientific_toolkit

A scientific expression toolkit written in Rust. It tokenizes, validates and parses mathematical expressions into a typed Abstract Syntax Tree (AST), and evaluates them with support for variables and assignment.

## Features

### Expression processing

- Lexer with unary/binary minus disambiguation
- Syntax validator: balanced parentheses and brackets, operator placement, missing operator detection
- Parser with operator precedence and associativity (right-associative exponentiation: `2^3^2 = 2^(3^2)`)
- Typed AST
- Evaluator with variables via `Context`
- Assignment as a statement (`x = 5`, `a = b = 3`)

### Operators

| Kind       | Operators                        |
|------------|----------------------------------|
| Arithmetic | `+` `-` `*` `/` `%` `^`          |
| Comparison | `<` `<=` `>` `>=` `==` `!=`      |
| Logical    | `&&` `\|\|` `!`                  |

### Constants

`pi`, `e`, `tau`, `phi`

### Functions

| Kind    | Functions |
|---------|-----------|
| Unary   | `abs` `sin` `cos` `tan` `asin` `acos` `atan` `sinh` `cosh` `tanh` `asinh` `acosh` `atanh` `sqrt` `cbrt` `exp` `exp2` `ln` `log2` `log10` `ceil` `floor` `round` `trunc` `signum` `radians` `degrees` `fract` |
| Binary  | `pow` `hypot` `atan2` `dist` `max` `min` `step` `log_base` `fmod` `copysign` |
| Ternary | `clamp` `ifelse` `lerp` `hypot3d` `fma` |
| Matrix  | `transpose` `determinant` `inverse` |

### Matrix type

A `Matrix` type with determinant, inverse and transpose.

## Usage

Parse an expression into an AST:

```rust
use scientific_toolkit::toolkit::parsing::parser::Parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ast = Parser::parse("sin(pi / 2) + 2 ^ 3 ^ 2".to_string())?;
    println!("{ast:?}");
    Ok(())
}
```

Evaluate an expression with variables:

```rust
use scientific_toolkit::toolkit::evaluation::Context;
use scientific_toolkit::toolkit::parsing::parser::Parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = Context::new();
    ctx.set_number("x", 3.0);

    let value = Parser::parse("x * 2".to_string())?.evaluate(&mut ctx)?;
    println!("{value:?}"); // Number(6.0)

    Ok(())
}
```

Assign variables inside expressions:

```rust
use scientific_toolkit::toolkit::evaluation::Context;
use scientific_toolkit::toolkit::parsing::parser::Parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = Context::new();

    Parser::parse("x = 5".to_string())?.evaluate(&mut ctx)?;
    let value = Parser::parse("x * 2".to_string())?.evaluate(&mut ctx)?;
    println!("{value:?}"); // Number(10.0)

    Ok(())
}
```

A fuller demo with many expressions:

```bash
cargo run --example demo
```

## Notes

Comparisons follow C semantics, not mathematical chaining. `5 > 3 > 1` is interpreted as `(5 > 3) > 1`, which is false.

Assignment is only allowed at the start of an expression (`x = 5`); `1 + (x = 5)` is not supported.

## Roadmap

- [x] Lexer
- [x] Syntax validator
- [x] Parser and typed AST
- [x] Constants and mathematical functions
- [x] Matrix functions (`determinant`, `transpose`, `inverse`)
- [x] Evaluator inside the library
- [x] Variables via `Context`
- [x] Assignment inside expressions (`x = 5`)
- [ ] Matrix literal parsing (`[[1, 2], [3, 4]]`)
- [ ] Matrix arithmetic (`A + B`, `A * B`)

### Planned modules

Ideas for modules built on top of this core (not started):

- Statistics
- Physics
- Chemistry

## Status

Work in progress.

## Development

```bash
cargo test
```

Requires Rust 1.85+ (edition 2024).

## License

MIT. See [LICENSE](LICENSE).
