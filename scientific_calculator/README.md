# Scientific Calculator

A scientific calculator with a pure Rust engine and a TypeScript web UI.

## Features

- Basic arithmetic: `+ - * / ^` (power, right-associative)
- Unary minus: `-5`, `2*-3`, `-2^2` (= `-(2^2)`)
- Parentheses: `(2+3)*4`
- Factorial: `5!` (integer arguments up to 170)
- Trig: `sin`, `cos`, `tan`, `asin`, `acos`, `atan` (RAD/DEG toggle)
- Other functions: `sqrt`, `ln`, `log` (base 10), `exp`, `abs`
- Constants: `pi`, `e`
- Keyboard input: `Enter` = evaluate, `Backspace` = delete, `Escape` = clear

## Architecture

Two layers:

- **`src/calc.rs`** — pure Rust engine (no UI, no I/O, no dependencies).
  Tokenizer → shunting-yard parser → RPN evaluator. Fully unit-tested in
  isolation. Exposed as a library crate (`scientific_calculator`).
- **`web/src/calculator.ts`** — TypeScript web UI. Contains a standalone
  mirror of the Rust engine (tokenizer, shunting-yard, RPN eval) so the
  web UI works without shelling out to a Rust CLI. Also provides DOM
  rendering: display, keypad, RAD/DEG toggle, keyboard input.

### Unary minus handling

A minus in value position (start of input, after an operator, or after `(`) is
unary negation. It is pushed onto the operator stack with precedence 3 (between
`* /` and `^`). In RPN it is emitted as a distinct `Neg` token (single
operand), while binary subtraction remains `Minus` (two operands).

The TypeScript mirror uses the same approach: a `{ kind: "neg" }` token is
pushed onto the operator stack and `precedence()` returns 3 for it, so the
shunting-yard pop rule correctly emits it after its operand.

## Run

### Web UI

```sh
cd scientific_calculator/web
npm install
npm run build    # bundles calculator.ts → calculator.js via esbuild
npm run serve    # serves on http://localhost:8080
```

## Test

```sh
# Rust engine (10 tests)
cargo test -p scientific_calculator

# TypeScript engine + UI state (95 tests)
cd scientific_calculator/web
npm test
```

## Using the Rust engine as a library

```rust
use scientific_calculator::{evaluate, format_result, AngleMode};

let result = evaluate("2+3*4", AngleMode::Radians).unwrap();
println!("{}", format_result(result)); // "14"
```
