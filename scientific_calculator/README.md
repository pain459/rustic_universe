# Scientific Calculator

A desktop scientific calculator built with [egui](https://egui.rs) / [eframe](https://github.com/emilk/eframe).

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

- **`src/calc.rs`** — pure engine (no UI, no I/O). Tokenizer → shunting-yard
  parser → RPN evaluator. Fully unit-tested in isolation.
- **`src/app.rs`** — thin egui front-end: display, keypad, RAD/DEG toggle,
  keyboard handling. Delegates all computation to `calc`.

### Unary minus handling

A minus in value position (start of input, after an operator, or after `(`) is
unary negation. It is pushed onto the operator stack with precedence 3 (between
`* /` and `^`). The pop rule is asymmetric: a unary minus is only popped by a
*strictly higher*-precedence operator, which keeps it on the stack until its
operand is emitted. In RPN it is emitted as a distinct `Neg` token (single
operand), while binary subtraction remains `Minus` (two operands).

## Run

```sh
cargo run -p scientific_calculator
```

## Test

```sh
cargo test -p scientific_calculator
```
