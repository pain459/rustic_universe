# Scientific Calculator

A scientific calculator with a pure Rust engine and a TypeScript web UI.
The engine is a zero-dependency library crate; the web UI is a standalone
TypeScript mirror of the same engine.

## Features

### Operators

| Operator | Syntax | Precedence | Associativity | Description |
|---|---|---|---|---|
| Addition | `a + b` | 1 | left | Standard addition |
| Subtraction | `a - b` | 1 | left | Standard subtraction |
| Multiplication | `a * b` | 2 | left | Standard multiplication |
| Division | `a / b` | 2 | left | Standard division (errors on `/0`) |
| Modulo | `a mod b` | 2 | left | Remainder after integer division (`10 mod 3` = 1) |
| Unary minus | `-a` | 3 | — | Negation (`-5`, `2*-3`, `-2^2` = `-(2^2)`) |
| Exponentiation | `a ^ b` | 4 | **right** | `2^3^2` = `2^(3^2)` = 512 |
| Factorial | `n!` | 5 | postfix | `5!` = 120 (integer args up to 170) |
| Parentheses | `(a)` | — | — | Override precedence: `(2+3)*4` = 20 |

### Functions

#### Single-argument

| Function | Syntax | Description | Example |
|---|---|---|---|
| Sine | `sin(x)` | Trigonometric sine (RAD/DEG aware) | `sin(pi/2)` = 1 |
| Cosine | `cos(x)` | Trigonometric cosine | `cos(0)` = 1 |
| Tangent | `tan(x)` | Trigonometric tangent | `tan(pi/4)` = 1 |
| Arcsine | `asin(x)` | Inverse sine, domain [-1, 1] | `asin(0.5)` = π/6 |
| Arccosine | `acos(x)` | Inverse cosine, domain [-1, 1] | `acos(0.5)` = π/3 |
| Arctangent | `atan(x)` | Inverse tangent | `atan(1)` = π/4 |
| Square root | `sqrt(x)` | Principal square root (x ≥ 0) | `sqrt(16)` = 4 |
| Cube root | `cbrt(x)` | Cube root (works for negatives) | `cbrt(-8)` = -2 |
| Natural log | `ln(x)` | Logarithm base e (x > 0) | `ln(e)` = 1 |
| Log base 10 | `log(x)` or `log10(x)` | Common logarithm (x > 0) | `log(1000)` = 3 |
| Log base 2 | `log2(x)` | Binary logarithm (x > 0) | `log2(8)` = 3 |
| Exponential | `exp(x)` | e^x | `exp(0)` = 1 |
| Absolute value | `abs(x)` | Magnitude without sign | `abs(-5)` = 5 |
| Floor | `floor(x)` | Round down to nearest integer | `floor(3.7)` = 3 |
| Ceil | `ceil(x)` | Round up to nearest integer | `ceil(3.2)` = 4 |
| Round | `round(x)` | Round to nearest integer | `round(3.5)` = 4 |
| Sign | `sign(x)` | -1, 0, or +1 | `sign(-5)` = -1 |
| To degrees | `deg(x)` | Convert radians → degrees | `deg(pi)` = 180 |
| To radians | `rad(x)` | Convert degrees → radians | `rad(180)` = π |

#### Two-argument

| Function | Syntax | Description | Example |
|---|---|---|---|
| Minimum | `min(a, b)` | Smaller of two values | `min(3, 7)` = 3 |
| Maximum | `max(a, b)` | Larger of two values | `max(3, 7)` = 7 |
| Hypotenuse | `hypot(a, b)` | √(a² + b²) | `hypot(3, 4)` = 5 |
| Arctangent 2 | `atan2(y, x)` | Angle from x-axis to point (y, x) | `atan2(1, 1)` = π/4 |
| GCD | `gcd(a, b)` | Greatest common divisor (integers) | `gcd(12, 8)` = 4 |
| LCM | `lcm(a, b)` | Least common multiple (integers) | `lcm(4, 6)` = 12 |
| Log base b | `logb(x, b)` | Logarithm of x in base b | `logb(8, 2)` = 3 |
| Combinations | `nCr(n, k)` | n! / (k! · (n-k)!) | `nCr(5, 2)` = 10 |
| Permutations | `nPr(n, k)` | n! / (n-k)! | `nPr(5, 2)` = 20 |

### Constants

| Name | Value | Description |
|---|---|---|
| `pi` | 3.14159… | Ratio of circumference to diameter |
| `e` | 2.71828… | Base of natural logarithms |
| `c` | 299 792 458 | Speed of light in vacuum (m/s) |
| `g` | 9.806 65 | Standard gravity (m/s²) |
| `h` | 6.626 070 15 × 10⁻³⁴ | Planck constant (J·s) |
| `k` | 1.380 649 × 10⁻²³ | Boltzmann constant (J/K) |
| `R` | 8.314 462 618 | Molar gas constant (J/(mol·K)) |
| `NA` | 6.022 140 76 × 10²³ | Avogadro's number (1/mol) |
| `qe` | 1.602 176 634 × 10⁻¹⁹ | Elementary charge (C) |
| `mu0` | 1.256 637 062 12 × 10⁻⁶ | Vacuum permeability (H/m) |
| `epsilon0` | 8.854 187 812 8 × 10⁻¹² | Vacuum permittivity (F/m) |

### Lambda functions & numeric methods

Define a named function, then apply numeric methods to it. This is the
power feature: you can find roots, integrate, differentiate, and sum
arbitrary expressions without re-implementing the math.

#### Defining a lambda

```rust
// Rust
let mut ctx = EvalContext::new(AngleMode::Radians);
ctx.define_lambda("f", "x", "x^2 - 4");  // f(x) = x² - 4
```

```ts
// TypeScript
const ctx = new EvalContext("rad");
ctx.defineLambda("f", "x", "x^2 - 4");
```

#### Evaluating a lambda

```rust
ctx.eval_lambda("f", 3.0);  // → 5.0  (3² - 4)
ctx.eval_lambda("f", 2.0);  // → 0.0  (2² - 4)
```

#### `solve` — Newton's method root finder

Finds a root of `f(x) = 0` near an initial guess `x0`. Uses Newton's
method (quadratic convergence) with a bisection fallback if the
derivative is too small or Newton's method diverges.

```rust
ctx.define_lambda("f", "x", "x^2 - 4");
ctx.solve("f", 3.0);   // → 2.0   (root near 3)
ctx.solve("f", -3.0);  // → -2.0  (root near -3)

ctx.define_lambda("g", "x", "x^3 - x - 2");
ctx.solve("g", 2.0);   // → 1.52138…
```

#### `integrate` — Simpson's rule numerical integration

Computes ∫ₐᵇ f(x) dx using composite Simpson's rule with 1000
subintervals. Accuracy is O(h⁴) — excellent for smooth functions.

```rust
ctx.define_lambda("f", "x", "x^2");
ctx.integrate("f", 0.0, 1.0);  // → 0.333…  (∫₀¹ x² dx = 1/3)

ctx.define_lambda("g", "x", "sin(x)");
ctx.integrate("g", 0.0, std::f64::consts::PI);  // → 2.0
```

#### `diff` — central-difference derivative

Computes f'(x) using the central-difference formula
(f(x+h) - f(x-h)) / 2h with h = 10⁻⁸. Accuracy is O(h²).

```rust
ctx.define_lambda("f", "x", "x^2");
ctx.diff("f", 3.0);  // → 6.0   (d/dx x² = 2x, at x=3)

ctx.define_lambda("g", "x", "sin(x)");
ctx.diff("g", 0.0);  // → 1.0   (d/dx sin(x) = cos(x), at x=0)
```

#### `sum` — discrete summation

Computes Σᵢ₌ₐᵇ f(i) for integer bounds a ≤ i ≤ b.

```rust
ctx.define_lambda("f", "x", "x");
ctx.sum("f", 1.0, 10.0);  // → 55.0  (1+2+…+10)

ctx.define_lambda("g", "x", "x^2");
ctx.sum("g", 1.0, 3.0);   // → 14.0  (1+4+9)
```

## Architecture

Two layers:

- **`src/calc.rs`** — pure Rust engine (no UI, no I/O, no dependencies).
  Tokenizer → shunting-yard parser → RPN evaluator. Fully unit-tested in
  isolation. Exposed as a library crate (`scientific_calculator`).
- **`web/src/calculator.ts`** — TypeScript web UI. Contains a standalone
  mirror of the Rust engine (tokenizer, shunting-yard, RPN eval, lambdas,
  numeric methods) so the web UI works without shelling out to a Rust CLI.
  Also provides DOM rendering: display, keypad, RAD/DEG toggle, keyboard input.

### Unary minus handling

A minus in value position (start of input, after an operator, or after `(`) is
unary negation. It is pushed onto the operator stack with precedence 3 (between
`* /` and `^`). In RPN it is emitted as a distinct `Neg` token (single
operand), while binary subtraction remains `Minus` (two operands).

The TypeScript mirror uses the same approach: a `{ kind: "neg" }` token is
pushed onto the operator stack and `precedence()` returns 3 for it, so the
shunting-yard pop rule correctly emits it after its operand.

### Lambda resolution

Lambdas are **not** in-expression functions. You define them on the
`EvalContext` and call them via `eval_lambda`, `solve`, `integrate`, `diff`,
or `sum`. The lambda body is parsed to RPN at definition time; at evaluation
time, the parameter variable is substituted with the argument value before
the RPN is evaluated. This avoids the complexity of encoding lambda names in
the RPN token stream.

## Web UI

The web UI is a two-column layout:

- **Left** — basic keypad (digits, `+ − × ÷ ^ ! ( )`, RAD/DEG toggle, Clear,
  keyboard input).
- **Right** — scientific panel with:
  - **Functions** — buttons for `cbrt`, `log2`, `log10`, `floor`, `ceil`,
    `round`, `sign`, `deg`, `rad`. Clicking appends e.g. `cbrt(` to the
    expression.
  - **Two-arg Functions** — `min`, `max`, `hypot`, `atan2`, `gcd`, `lcm`,
    `logb`, `nCr`, `nPr`, and `mod`.
  - **Constants** — `c`, `g`, `h`, `k`, `R`, `NA`, `qe`, `mu0`, `epsilon0`.
  - **Lambda & Numeric Methods** — inputs for name/param/body, a "Define λ"
    button, then `solve`, `integrate`, `diff`, `sum` buttons with arg inputs
    and a result display. Defined lambdas persist across button clicks.

```sh
cd scientific_calculator/web
npm install
npm run build    # bundles calculator.ts → calculator.js via esbuild
npm run serve    # serves on http://localhost:8080
```

## Test

```sh
# Rust engine (26 tests)
cargo test -p scientific_calculator

# TypeScript engine + UI state (141 tests)
cd scientific_calculator/web
npm test
```

## Using the Rust engine as a library

```rust
use scientific_calculator::{evaluate_simple, format_result, AngleMode, EvalContext};

// Simple evaluation (no lambdas).
let result = evaluate_simple("2+3*4", AngleMode::Radians).unwrap();
println!("{}", format_result(result)); // "14"

// With lambdas and numeric methods.
let mut ctx = EvalContext::new(AngleMode::Radians);
ctx.define_lambda("f", "x", "x^2 - 4").unwrap();
let root = ctx.solve("f", 3.0).unwrap();
println!("{}", format_result(root)); // "2"

let integral = ctx.integrate("f", 0.0, 2.0).unwrap();
println!("{}", format_result(integral)); // "-3.2"

let derivative = ctx.diff("f", 3.0).unwrap();
println!("{}", format_result(derivative)); // "6"

let sum = ctx.sum("f", 1.0, 10.0).unwrap();
println!("{}", format_result(sum));
```
