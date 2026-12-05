# scientific_toolkit

A scientific expression processing toolkit written in Rust. It provides lexical analysis, syntax validation and parsing, transforming mathematical expressions into a typed Abstract Syntax Tree (AST).

## Features

### Expression Processing
- Lexer with unary/binary minus disambiguation.
- Syntax validator:
  - Balanced parentheses and brackets.
  - Operator placement validation.
  - Missing operator detection.
- Parser with operator precedence and associativity.
  - Right-associative exponentiation (`2^3^2 = 2^(3^2)`).
- Typed Abstract Syntax Tree (AST).

### Operators

**Arithmetic**
- `+`, `-`, `*`, `/`, `%`, `^`

**Comparison**
- `<`, `<=`, `>`, `>=`, `==`, `!=`

**Logical**
- `&&`, `||`, `!`

### Constants

- `pi`
- `e`
- `tau`
- `phi`

### Mathematical Functions

**Unary**
- `abs`, `sin`, `cos`, `tan`
- `asin`, `acos`, `atan`
- `sinh`, `cosh`, `tanh`
- `asinh`, `acosh`, `atanh`
- `sqrt`, `cbrt`
- `exp`, `exp2`
- `ln`, `log2`, `log10`
- `ceil`, `floor`, `round`, `trunc`
- `signum`, `radians`, `degrees`, `fract`

**Binary**
- `pow`, `hypot`, `atan2`, `dist`
- `max`, `min`, `step`
- `log_base`, `fmod`, `copysign`

**Ternary**
- `clamp`, `ifelse`, `lerp`
- `hypot3d`, `fma`

**Matrix**
- `transpose`
- `determinant`
- `inverse`

### Matrix Operations

Includes a `Matrix` type with support for:
- Determinant calculation.
- Matrix inversion.
- Matrix transposition.

## Usage

```rust
use scientific_toolkit::toolkit::parsing::parser::Parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ast = Parser::parse("sin(pi / 2) + 2 ^ 3 ^ 2".to_string())?;

    println!("{ast:?}");

    Ok(())
}
```

## Examples

The `examples/demo.rs` file contains a reference evaluator demonstrating how parsed expressions can be evaluated.

Run the example with:

```bash
cargo run --example demo
```

## Roadmap

- [x] Lexer
- [x] Syntax validator
- [x] Parser
- [x] Typed AST
- [x] Mathematical constants and functions
- [x] Matrix operations
- [ ] Evaluator inside the library.
- [ ] Variable support (`Node::Variable`).
- [ ] Matrix literal parsing (`[[1, 2], [3, 4]]`).

### Planned Modules

Future modules built on top of the expression processing core:

- Statistics
- Physics
- Chemistry

## Notes

Comparisons follow C-like semantics.

For example:

```text
5 > 3 > 1
```

Is interpreted as:

```text
(5 > 3) > 1
```

It is not interpreted as a mathematical chained comparison.

## Status

**Work in progress.**

The lexer, syntax validator, parser, AST, mathematical functions and matrix operations are implemented.

The evaluator and additional expression features are still under development.

## Development

Run the test suite:

```bash
cargo test
```

### Requirements

- Rust 1.85+
- Edition 2024

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.

