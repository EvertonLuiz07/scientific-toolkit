# scientific_toolkit

A scientific expression toolkit written in Rust. It tokenizes, validates and parses mathematical expressions into a typed Abstract Syntax Tree (AST), and evaluates them with support for variables, assignment and matrices.

## Features

### Expression processing

- Lexer with unary/binary minus disambiguation
- Syntax validator: balanced parentheses and brackets, operator placement, missing operator detection
- Parser with operator precedence and associativity (right-associative exponentiation: `2^3^2 = 2^(3^2)`)
- Typed AST
- Evaluator with variables via `Context`
- Assignment as a statement (`x = 5`, `a = b = 3`)
- Matrix literals (`[1, 2, 3]`, `[[1, 2], [3, 4]]`) with expressions as elements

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

Evaluate expressions with variables, assignment and matrices:

```rust
use scientific_toolkit::toolkit::evaluation::Context;
use scientific_toolkit::toolkit::parsing::parser::Parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = Context::new();
    ctx.set_number("g", 9.81);

    Parser::parse("x = 5".to_string())?.evaluate(&mut ctx)?;
    let a = Parser::parse("x * 2".to_string())?.evaluate(&mut ctx)?;
    println!("{a:?}"); // Number(10.0)

    Parser::parse("m = [[1, 2], [3, 4]]".to_string())?.evaluate(&mut ctx)?;
    let det = Parser::parse("determinant(m)".to_string())?.evaluate(&mut ctx)?;
    println!("{det:?}"); // Number(-2.0)

    Ok(())
}
```

More examples:

```bash
cargo run --example demo        # many expressions
cargo run --example variables   # variables, assignment and errors
```

## Notes

- Comparisons follow C semantics, not mathematical chaining. `5 > 3 > 1` is interpreted as `(5 > 3) > 1`, which is false.
- Assignment is only allowed at the start of an expression (`x = 5`); `1 + (x = 5)` is not supported.
- Matrix arithmetic (`A + B`, `A * B`) is not supported yet. Such expressions parse, and evaluation returns a clear error.

## Roadmap

- [x] Lexer
- [x] Syntax validator
- [x] Parser and typed AST
- [x] Constants and mathematical functions
- [x] Matrix functions (`determinant`, `transpose`, `inverse`)
- [x] Evaluator inside the library
- [x] Variables via `Context`
- [x] Assignment (`x = 5`)
- [x] Matrix literal parsing (`[[1, 2], [3, 4]]`)
- [ ] Matrix arithmetic (`A + B`, `A * B`)

### Planned modules

Ideas for modules built on top of this core (not started):

- Statistics
- Physics
- Chemistry

## Status

Work in progress. 254 tests.

## Development

```bash
cargo test
```

Requires Rust 1.85+ (edition 2024).

## License

MIT. See [LICENSE](LICENSE).
