# Scientific Calculator

A scientific calculator with a Rust engine and two front-ends:
a TypeScript web UI (primary) and an egui desktop app (secondary).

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

Three layers:

- **`src/calc.rs`** — pure Rust engine (no UI, no I/O). Tokenizer →
  shunting-yard parser → RPN evaluator. Fully unit-tested in isolation.
- **`src/app.rs`** — thin egui front-end (desktop). Display, keypad,
  RAD/DEG toggle, keyboard handling. Delegates all computation to `calc`.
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

### Web UI (primary)

```sh
cd scientific_calculator/web
npm install
npm run build    # bundles calculator.ts → calculator.js via esbuild
npm run serve    # serves on http://localhost:8080
```

### Desktop (egui)

```sh
cargo run -p scientific_calculator
```

## Test

```sh
# Rust engine + UI state (30 tests)
cargo test -p scientific_calculator

# TypeScript engine + UI state (95 tests)
cd scientific_calculator/web
npm test
```
