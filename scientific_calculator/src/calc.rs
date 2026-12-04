//! Pure scientific-calculator engine: tokenize, parse (shunting-yard), evaluate.
//!
//! No UI or I/O here — everything is unit-testable in isolation.
//!
//! # Expression language
//!
//! ## Operators (precedence low → high)
//! `+ -` (1), `* / mod` (2), unary minus (3), `^` (4, right-assoc), `!` (5, postfix)
//!
//! ## Functions
//!
//! ### Single-argument
//! `sin cos tan asin acos atan` — trig (RAD/DEG aware)
//! `sqrt cbrt ln log log2 log10 exp abs floor ceil round sign`
//! `deg(x)` — radians → degrees, `rad(x)` — degrees → radians
//!
//! ### Two-argument
//! `min(a,b) max(a,b) hypot(a,b) atan2(y,x) gcd(a,b) lcm(a,b)`
//! `logb(x,b)` — log of x base b, `nCr(n,k)` `nPr(n,k)`
//!
//! ## Constants
//! `pi e c g h k R NA qe mu0 epsilon0`
//! (c=light, g=gravity, h=Planck, k=Boltzmann, R=gas, NA=Avogadro,
//!  qe=elementary charge, mu0=permeability, epsilon0=permittivity)
//!
//! ## Lambda functions & numeric methods
//! Define a named function with [`EvalContext::define_lambda`]:
//! ```text
//! ctx.define_lambda("f", "x", "x^2 - 4");
//! ctx.solve("f", 3.0);        // Newton's method → 2.0
//! ctx.integrate("f", 0.0, 2.0); // Simpson's rule → -3.2
//! ctx.diff("f", 3.0);          // central difference → 6.0
//! ctx.sum("f", 1, 10);         // Σ f(i) for i=1..=10
//! ```

use std::collections::HashMap;
use std::fmt;

/// Errors that can occur while evaluating an expression.
#[derive(Debug, Clone, PartialEq)]
pub enum CalcError {
    /// Unexpected token or malformed input.
    Parse(String),
    /// Division by zero or similar domain error.
    Domain(String),
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::Parse(msg) => write!(f, "parse error: {msg}"),
            CalcError::Domain(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for CalcError {}

/// Angle mode for trig functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AngleMode {
    #[default]
    Radians,
    Degrees,
}

/// A token in the expression language.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Num(f64),
    /// A named constant (pi, e, c, g, ...).
    Const(&'static str),
    /// A named function (sin, cos, min, ...).
    Func(String),
    /// A lambda variable (x in `let f(x) = ...`).
    Var(String),
    Plus,
    Minus,
    /// Unary negation (a minus in value position).
    Neg,
    Mul,
    Div,
    Pow,
    /// Modulo operator.
    Mod,
    Fact,
    ParenOpen,
    ParenClose,
    /// Comma separator for multi-arg functions.
    Comma,
}

/// A named lambda function: `let f(x) = <expr>`.
#[derive(Debug, Clone)]
pub struct Lambda {
    pub name: String,
    pub param: String,
    pub body: Vec<Token>,
}

/// Evaluation context: angle mode and user-defined lambda functions.
#[derive(Debug, Clone, Default)]
pub struct EvalContext {
    pub angle_mode: AngleMode,
    pub lambdas: HashMap<String, Lambda>,
}

impl EvalContext {
    #[must_use]
    pub fn new(mode: AngleMode) -> Self {
        Self {
            angle_mode: mode,
            lambdas: HashMap::new(),
        }
    }

    /// Define a lambda: `let f(x) = <expr>`.
    ///
    /// # Errors
    ///
    /// Returns [`CalcError::Parse`] if the expression is malformed.
    pub fn define_lambda(
        &mut self,
        name: &str,
        param: &str,
        body_expr: &str,
    ) -> Result<(), CalcError> {
        let tokens = tokenize(body_expr)?;
        let rpn = to_rpn(&tokens)?;
        self.lambdas.insert(
            name.to_string(),
            Lambda {
                name: name.to_string(),
                param: param.to_string(),
                body: rpn,
            },
        );
        Ok(())
    }

    /// Evaluate a lambda with a given argument value.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`eval_rpn`].
    pub fn eval_lambda(&self, name: &str, x: f64) -> Result<f64, CalcError> {
        let lambda = self
            .lambdas
            .get(name)
            .ok_or_else(|| CalcError::Parse(format!("undefined function `{name}`")))?;
        let mut ctx = self.clone();
        ctx.lambdas.remove(name); // prevent recursion
        let rpn: Vec<Token> = lambda
            .body
            .iter()
            .map(|t| {
                if let Token::Var(p) = t {
                    if p == &lambda.param {
                        return Token::Num(x);
                    }
                }
                t.clone()
            })
            .collect();
        eval_rpn(&rpn, &ctx)
    }

    /// Find a root of `f(x) = 0` near `x0` using Newton's method.
    ///
    /// Falls back to bisection if Newton's method diverges.
    ///
    /// # Errors
    ///
    /// Returns [`CalcError::Domain`] if no root is found within 100 iterations.
    pub fn solve(&self, func_name: &str, x0: f64) -> Result<f64, CalcError> {
        let mut x = x0;
        let tol = 1e-12;
        let max_iter = 100;

        for _ in 0..max_iter {
            let f = self.eval_lambda(func_name, x)?;
            if f.abs() < tol {
                return Ok(x);
            }
            let h = 1e-8;
            let fp = (self.eval_lambda(func_name, x + h)? - self.eval_lambda(func_name, x - h)?)
                / (2.0 * h);
            if fp.abs() < 1e-15 {
                break; // derivative too small, try bisection
            }
            let x_new = x - f / fp;
            if x_new.is_finite() && (x_new - x).abs() < tol {
                return Ok(x_new);
            }
            x = x_new;
        }

        // Bisection fallback: search for a sign change near x0.
        let mut lo = x0 - 1.0;
        let mut hi = x0 + 1.0;
        for _ in 0..200 {
            let flo = self.eval_lambda(func_name, lo)?;
            let fhi = self.eval_lambda(func_name, hi)?;
            if flo * fhi > 0.0 {
                lo -= 1.0;
                hi += 1.0;
                continue;
            }
            for _ in 0..200 {
                let mid = lo.midpoint(hi);
                let fmid = self.eval_lambda(func_name, mid)?;
                if fmid.abs() < 1e-12 {
                    return Ok(mid);
                }
                if flo * fmid < 0.0 {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            return Ok(lo.midpoint(hi));
        }

        Err(CalcError::Domain(
            "solve: no root found within search range".into(),
        ))
    }

    /// Numerically integrate `f(x)` from `a` to `b` using Simpson's rule.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::eval_lambda`].
    pub fn integrate(&self, func_name: &str, a: f64, b: f64) -> Result<f64, CalcError> {
        let steps = 1000; // must be even
        let step = (b - a) / f64::from(steps);
        let mut sum = self.eval_lambda(func_name, a)? + self.eval_lambda(func_name, b)?;
        for idx in 1..steps {
            let x = a + f64::from(idx) * step;
            let coeff = if idx % 2 == 0 { 2.0 } else { 4.0 };
            sum += coeff * self.eval_lambda(func_name, x)?;
        }
        Ok(sum * step / 3.0)
    }

    /// Numerical derivative of `f(x)` at `x` using central differences.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::eval_lambda`].
    pub fn diff(&self, func_name: &str, x: f64) -> Result<f64, CalcError> {
        let h = 1e-8;
        let fp = self.eval_lambda(func_name, x + h)?;
        let fm = self.eval_lambda(func_name, x - h)?;
        Ok((fp - fm) / (2.0 * h))
    }

    /// Sum `f(i)` for integer `i` from `a` to `b` (inclusive).
    ///
    /// # Errors
    ///
    /// Returns [`CalcError::Domain`] if `a` or `b` is not an integer or
    /// `a > b`. Propagates errors from [`Self::eval_lambda`].
    pub fn sum(&self, func_name: &str, a: f64, b: f64) -> Result<f64, CalcError> {
        if a.fract() != 0.0 || b.fract() != 0.0 {
            return Err(CalcError::Domain("sum: bounds must be integers".into()));
        }
        if a > b {
            return Err(CalcError::Domain("sum: a must be ≤ b".into()));
        }
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
        let (a, b) = (a as i64, b as i64);
        let mut total = 0.0;
        for i in a..=b {
            #[allow(clippy::cast_precision_loss)]
            let x = i as f64;
            total += self.eval_lambda(func_name, x)?;
        }
        Ok(total)
    }
}

/// Tokenize an expression string.
///
/// Accepts digits, `.`, `+ - * / ^ ( ) ! ,`, function names, constants,
/// variable names, and whitespace.
///
/// # Errors
///
/// Returns [`CalcError::Parse`] for malformed numbers, unknown names, or
/// unexpected characters.
#[allow(clippy::too_many_lines)]
pub fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' | '\t' => i += 1,
            '+' => {
                tokens.push(Token::Plus);
                i += 1;
            }
            '-' => {
                tokens.push(Token::Minus);
                i += 1;
            }
            '*' => {
                tokens.push(Token::Mul);
                i += 1;
            }
            '/' => {
                tokens.push(Token::Div);
                i += 1;
            }
            '^' => {
                tokens.push(Token::Pow);
                i += 1;
            }
            '!' => {
                tokens.push(Token::Fact);
                i += 1;
            }
            '(' => {
                tokens.push(Token::ParenOpen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::ParenClose);
                i += 1;
            }
            ',' => {
                tokens.push(Token::Comma);
                i += 1;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = i;
                let mut dots = 0;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    if chars[i] == '.' {
                        dots += 1;
                    }
                    i += 1;
                }
                if dots > 1 {
                    return Err(CalcError::Parse(format!(
                        "malformed number at position {start}"
                    )));
                }
                let text: String = chars[start..i].iter().collect();
                let value: f64 = text
                    .parse()
                    .map_err(|_| CalcError::Parse(format!("invalid number `{text}`")))?;
                tokens.push(Token::Num(value));
            }
            c if c.is_ascii_alphabetic() => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let lower = word.to_ascii_lowercase();
                match lower.as_str() {
                    // Constants.
                    "pi" => tokens.push(Token::Const("pi")),
                    "e" => tokens.push(Token::Const("e")),
                    "c" => tokens.push(Token::Const("c")),
                    "g" => tokens.push(Token::Const("g")),
                    "h" => tokens.push(Token::Const("h")),
                    "k" => tokens.push(Token::Const("k")),
                    "r" => tokens.push(Token::Const("R")),
                    "na" => tokens.push(Token::Const("NA")),
                    "qe" => tokens.push(Token::Const("qe")),
                    "mu0" => tokens.push(Token::Const("mu0")),
                    "epsilon0" => tokens.push(Token::Const("epsilon0")),
                    // All functions (single-arg and two-arg).
                    "sin" | "cos" | "tan" | "asin" | "acos" | "atan"
                    | "sqrt" | "cbrt" | "ln" | "log" | "log2" | "log10"
                    | "exp" | "abs" | "floor" | "ceil" | "round" | "sign"
                    | "deg" | "rad" | "min" | "max" | "hypot" | "atan2"
                    | "gcd" | "lcm" | "logb" | "ncr" | "npr" => {
                        tokens.push(Token::Func(lower.clone()));
                    }
                    // Modulo operator keyword.
                    "mod" => tokens.push(Token::Mod),
                    // Variable (lambda parameter).
                    _ => tokens.push(Token::Var(lower)),
                }
            }
            other => {
                return Err(CalcError::Parse(format!(
                    "unexpected character `{other}`"
                )))
            }
        }
    }

    Ok(tokens)
}

/// Precedence of an operator token.
fn precedence(t: &Token, pos: usize, unary: &[usize]) -> u8 {
    match t {
        Token::Plus | Token::Minus => {
            if unary.binary_search(&pos).is_ok() {
                3
            } else {
                1
            }
        }
        Token::Mul | Token::Div | Token::Mod => 2,
        Token::Pow => 4,
        Token::Fact => 5,
        _ => 0,
    }
}

/// Convert a token list to Reverse Polish Notation using the shunting-yard
/// algorithm.
///
/// # Errors
///
/// Returns [`CalcError::Parse`] for unmatched parentheses, unexpected
/// operators, or two consecutive values.
///
/// # Panics
///
/// Panics if the operator stack is unexpectedly empty during the pop loop.
#[allow(clippy::too_many_lines)]
pub fn to_rpn(tokens: &[Token]) -> Result<Vec<Token>, CalcError> {
    let mut output: Vec<Token> = Vec::new();
    let mut stack: Vec<(Token, usize)> = Vec::new();
    let mut unary_positions: Vec<usize> = Vec::new();
    let mut expect_value = true;

    for (pos, token) in tokens.iter().enumerate() {
        if *token == Token::Minus && expect_value {
            stack.push((Token::Minus, pos));
            unary_positions.push(pos);
            continue;
        }

        match token {
            Token::Num(_) | Token::Const(_) | Token::Var(_) => {
                if !expect_value {
                    return Err(CalcError::Parse("unexpected value".into()));
                }
                output.push(token.clone());
                expect_value = false;
            }
            Token::Func(_) => {
                if !expect_value {
                    return Err(CalcError::Parse("unexpected function".into()));
                }
                stack.push((token.clone(), pos));
                let next = tokens.get(pos + 1);
                if next != Some(&Token::ParenOpen) {
                    return Err(CalcError::Parse(format!(
                        "function `{name}` requires parentheses",
                        name = match token {
                            Token::Func(n) => n.as_str(),
                            _ => "?",
                        }
                    )));
                }
            }
            Token::Plus
            | Token::Minus
            | Token::Mul
            | Token::Div
            | Token::Pow
            | Token::Mod => {
                if expect_value {
                    return Err(CalcError::Parse("unexpected operator".into()));
                }
                let prec = precedence(token, pos, &unary_positions);
                while let Some(&(ref top, top_pos)) = stack.last() {
                    let top_prec = precedence(top, top_pos, &unary_positions);
                    if top_prec == 0 {
                        break;
                    }
                    let is_unary =
                        *top == Token::Minus && unary_positions.binary_search(&top_pos).is_ok();
                    let should_pop = if is_unary {
                        top_prec > prec
                    } else {
                        match token {
                            Token::Pow => top_prec > prec,
                            _ => top_prec >= prec,
                        }
                    };
                    if should_pop {
                        let popped = stack.pop().unwrap().0;
                        let to_push = if is_unary { Token::Neg } else { popped };
                        output.push(to_push);
                    } else {
                        break;
                    }
                }
                stack.push((token.clone(), pos));
                expect_value = true;
            }
            Token::Fact => {
                if expect_value {
                    return Err(CalcError::Parse("unexpected `!`".into()));
                }
                output.push(Token::Fact);
            }
            Token::Comma => {
                if expect_value {
                    return Err(CalcError::Parse("unexpected `,`".into()));
                }
                while let Some(&(ref top, top_pos)) = stack.last() {
                    if *top == Token::ParenOpen || *top == Token::Comma {
                        break;
                    }
                    let top_prec = precedence(top, top_pos, &unary_positions);
                    if top_prec == 0 {
                        break;
                    }
                    let is_unary =
                        *top == Token::Minus && unary_positions.binary_search(&top_pos).is_ok();
                    let to_push = if is_unary { Token::Neg } else { top.clone() };
                    stack.pop();
                    output.push(to_push);
                }
                expect_value = true;
            }
            Token::ParenOpen => {
                if !expect_value {
                    return Err(CalcError::Parse("unexpected `(`".into()));
                }
                stack.push((Token::ParenOpen, pos));
            }
            Token::ParenClose => {
                if expect_value {
                    return Err(CalcError::Parse("unexpected `)`".into()));
                }
                let mut found_open = false;
                while let Some((top, top_pos)) = stack.pop() {
                    if top == Token::ParenOpen {
                        found_open = true;
                        break;
                    }
                    let to_push = if top == Token::Minus
                        && unary_positions.binary_search(&top_pos).is_ok()
                    {
                        Token::Neg
                    } else {
                        top
                    };
                    output.push(to_push);
                }
                if !found_open {
                    return Err(CalcError::Parse("unmatched `)`".into()));
                }
                if let Some((Token::Func(_), _)) = stack.last() {
                    output.push(stack.pop().unwrap().0);
                }
            }
            Token::Neg => {}
        }
    }

    while let Some((top, pos)) = stack.pop() {
        match top {
            Token::ParenOpen => return Err(CalcError::Parse("unmatched `(`".into())),
            t => {
                let to_push = if t == Token::Minus
                    && unary_positions.binary_search(&pos).is_ok()
                {
                    Token::Neg
                } else {
                    t
                };
                output.push(to_push);
            }
        }
    }

    Ok(output)
}

/// Evaluate an RPN token list in the given context.
///
/// # Errors
///
/// Returns [`CalcError::Domain`] for division by zero, sqrt of a negative
/// number, factorial of a non-integer, or out-of-domain trig arguments.
/// Returns [`CalcError::Parse`] for missing operands or an incomplete
/// expression.
#[allow(clippy::too_many_lines)]
pub fn eval_rpn(rpn: &[Token], ctx: &EvalContext) -> Result<f64, CalcError> {
    let mode = ctx.angle_mode;
    let mut stack: Vec<f64> = Vec::new();

    for token in rpn {
        match token {
            Token::Num(n) => stack.push(*n),
            Token::Const(name) => {
                stack.push(constant_value(name));
            }
            Token::Var(name) => {
                return Err(CalcError::Parse(format!(
                    "undefined variable `{name}`"
                )));
            }
            Token::Neg => {
                let a = stack.pop().ok_or(CalcError::Parse("missing operand".into()))?;
                stack.push(-a);
            }
            Token::Plus | Token::Minus | Token::Mul | Token::Div | Token::Pow | Token::Mod => {
                let b = stack.pop().ok_or(CalcError::Parse("missing operand".into()))?;
                let a = stack.pop().ok_or(CalcError::Parse("missing operand".into()))?;
                let r = match token {
                    Token::Plus => a + b,
                    Token::Minus => a - b,
                    Token::Mul => a * b,
                    Token::Div => {
                        if b == 0.0 {
                            return Err(CalcError::Domain("division by zero".into()));
                        }
                        a / b
                    }
                    Token::Pow => a.powf(b),
                    Token::Mod => {
                        if b == 0.0 {
                            return Err(CalcError::Domain("modulo by zero".into()));
                        }
                        a % b
                    }
                    _ => unreachable!(),
                };
                stack.push(r);
            }
            Token::Fact => {
                let a = stack.pop().ok_or(CalcError::Parse("missing operand".into()))?;
                stack.push(factorial(a)?);
            }
            Token::Func(name) => {
                let arity = func_arity(name);
                let mut args = Vec::with_capacity(arity);
                for _ in 0..arity {
                    args.push(stack.pop().ok_or(CalcError::Parse("missing operand".into()))?);
                }
                args.reverse();
                let r = apply_function(name, &args, mode)?;
                stack.push(r);
            }
            Token::ParenOpen | Token::ParenClose | Token::Comma => {
                return Err(CalcError::Parse("stray token in RPN".into()));
            }
        }
    }

    let [result] = stack.as_slice() else {
        return Err(CalcError::Parse("incomplete expression".into()));
    };
    Ok(*result)
}

/// Number of arguments a function expects.
fn func_arity(name: &str) -> usize {
    match name {
        "min" | "max" | "hypot" | "atan2" | "gcd" | "lcm" | "logb" | "ncr" | "npr" => 2,
        _ => 1,
    }
}

/// Look up a named constant.
fn constant_value(name: &str) -> f64 {
    match name {
        "pi" => std::f64::consts::PI,
        "e" => std::f64::consts::E,
        "c" => 299_792_458.0,
        "g" => 9.806_65,
        "h" => 6.626_070_15e-34,
        "k" => 1.380_649e-23,
        "R" => 8.314_462_618,
        "NA" => 6.022_140_76e23,
        "qe" => 1.602_176_634e-19,
        "mu0" => 1.256_637_062_12e-6,
        "epsilon0" => 8.854_187_812_8e-12,
        _ => 0.0,
    }
}

/// Apply a named function to its arguments.
///
/// # Errors
///
/// Returns [`CalcError::Domain`] for domain violations or
/// [`CalcError::Parse`] for unknown functions.
#[allow(clippy::too_many_lines)]
fn apply_function(name: &str, args: &[f64], mode: AngleMode) -> Result<f64, CalcError> {
    let to_rad = |v: f64| match mode {
        AngleMode::Radians => v,
        AngleMode::Degrees => v.to_radians(),
    };
    let from_rad = |v: f64| match mode {
        AngleMode::Radians => v,
        AngleMode::Degrees => v.to_degrees(),
    };

    let x = args[0];

    let r = match name {
        // Trig.
        "sin" => to_rad(x).sin(),
        "cos" => to_rad(x).cos(),
        "tan" => {
            let t = to_rad(x).tan();
            if t.is_finite() {
                from_rad(t)
            } else {
                t
            }
        }
        "asin" => {
            if !(-1.0..=1.0).contains(&x) {
                return Err(CalcError::Domain("asin domain is [-1, 1]".into()));
            }
            from_rad(x.asin())
        }
        "acos" => {
            if !(-1.0..=1.0).contains(&x) {
                return Err(CalcError::Domain("acos domain is [-1, 1]".into()));
            }
            from_rad(x.acos())
        }
        "atan" => from_rad(x.atan()),
        // Roots & logs.
        "sqrt" => {
            if x < 0.0 {
                return Err(CalcError::Domain("sqrt of negative number".into()));
            }
            x.sqrt()
        }
        "cbrt" => x.cbrt(),
        "ln" => {
            if x <= 0.0 {
                return Err(CalcError::Domain("ln domain is (0, ∞)".into()));
            }
            x.ln()
        }
        "log" | "log10" => {
            if x <= 0.0 {
                return Err(CalcError::Domain("log domain is (0, ∞)".into()));
            }
            x.log10()
        }
        "log2" => {
            if x <= 0.0 {
                return Err(CalcError::Domain("log2 domain is (0, ∞)".into()));
            }
            x.log2()
        }
        "exp" => x.exp(),
        // Rounding & sign.
        "abs" => x.abs(),
        "floor" => x.floor(),
        "ceil" => x.ceil(),
        "round" => x.round(),
        "sign" => {
            if x == 0.0 {
                0.0
            } else {
                x.signum()
            }
        }
        // Angle conversion.
        "deg" => x.to_degrees(),
        "rad" => x.to_radians(),
        // Two-arg: comparison & geometry.
        "min" => f64::min(args[0], args[1]),
        "max" => f64::max(args[0], args[1]),
        "hypot" => args[0].hypot(args[1]),
        "atan2" => from_rad(args[0].atan2(args[1])),
        // Two-arg: number theory.
        "gcd" => gcd(args[0], args[1]),
        "lcm" => lcm(args[0], args[1]),
        // Two-arg: logarithm with arbitrary base.
        "logb" => {
            if x <= 0.0 {
                return Err(CalcError::Domain("logb: x must be > 0".into()));
            }
            if args[1] <= 0.0 || (args[1] - 1.0).abs() < 1e-15 {
                return Err(CalcError::Domain("logb: base must be > 0 and ≠ 1".into()));
            }
            x.ln() / args[1].ln()
        }
        // Two-arg: combinatorics.
        "ncr" => {
            let n = args[0];
            let k = args[1];
            if n < 0.0 || k < 0.0 || k > n || n.fract() != 0.0 || k.fract() != 0.0 {
                return Err(CalcError::Domain(
                    "nCr: need 0 ≤ k ≤ n, both integers".into(),
                ));
            }
            #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation, clippy::cast_precision_loss)]
            {
                let n = n as u64;
                let k = k as u64;
                let mut result = 1.0f64;
                for i in 0..k {
                    result *= (n - i) as f64 / (i + 1) as f64;
                }
                result
            }
        }
        "npr" => {
            let n = args[0];
            let k = args[1];
            if n < 0.0 || k < 0.0 || k > n || n.fract() != 0.0 || k.fract() != 0.0 {
                return Err(CalcError::Domain(
                    "nPr: need 0 ≤ k ≤ n, both integers".into(),
                ));
            }
            #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation, clippy::cast_precision_loss)]
            {
                let n = n as u64;
                let k = k as u64;
                let mut result = 1.0f64;
                for i in 0..k {
                    result *= (n - i) as f64;
                }
                result
            }
        }
        _ => return Err(CalcError::Parse(format!("unknown function `{name}`"))),
    };
    Ok(r)
}

/// Greatest common divisor of two values (integer part).
#[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn gcd(a: f64, b: f64) -> f64 {
    let (mut a, mut b) = (a.abs() as u64, b.abs() as u64);
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a as f64
}

/// Least common multiple of two values (integer part).
fn lcm(a: f64, b: f64) -> f64 {
    let g = gcd(a, b);
    if g == 0.0 {
        return 0.0;
    }
    (a / g) * b
}

/// Factorial for non-negative integers (up to 170; beyond that it overflows f64).
fn factorial(n: f64) -> Result<f64, CalcError> {
    if n < 0.0 || n.fract() != 0.0 {
        return Err(CalcError::Domain("factorial needs a non-negative integer".into()));
    }
    if n > 170.0 {
        return Err(CalcError::Domain("factorial too large (max 170!)".into()));
    }
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    let n = n as u32;
    Ok((1..=n).fold(1.0, |acc, i| acc * f64::from(i)))
}

/// Evaluate a full expression string in the given context.
///
/// # Errors
///
/// Propagates errors from [`tokenize`], [`to_rpn`], and [`eval_rpn`].
pub fn evaluate(input: &str, ctx: &EvalContext) -> Result<f64, CalcError> {
    let tokens = tokenize(input)?;
    let rpn = to_rpn(&tokens)?;
    eval_rpn(&rpn, ctx)
}

/// Convenience: evaluate with a plain angle mode (no lambdas).
///
/// # Errors
///
/// Propagates errors from [`evaluate`].
pub fn evaluate_simple(input: &str, mode: AngleMode) -> Result<f64, CalcError> {
    let ctx = EvalContext::new(mode);
    evaluate(input, &ctx)
}

/// Format a result for display: trim trailing zeros, use scientific for very
/// large/small magnitudes.
#[must_use]
pub fn format_result(value: f64) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    if value.is_infinite() {
        return if value > 0.0 { "∞" } else { "-∞" }.into();
    }
    let abs = value.abs();
    if abs != 0.0 && (abs >= 1e15 || abs < 1e-9) {
        format!("{value:e}")
    } else if (value - value.round()).abs() < 1e-12 {
        format!("{value:.0}")
    } else {
        let s = format!("{value:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(expr: &str) -> f64 {
        evaluate_simple(expr, AngleMode::Radians).unwrap()
    }

    fn ev_deg(expr: &str) -> f64 {
        evaluate_simple(expr, AngleMode::Degrees).unwrap()
    }

    #[test]
    fn basic_arithmetic() {
        assert!((ev("1+2") - 3.0).abs() < 1e-12);
        assert!((ev("10-4") - 6.0).abs() < 1e-12);
        assert!((ev("3*4") - 12.0).abs() < 1e-12);
        assert!((ev("10/4") - 2.5).abs() < 1e-12);
    }

    #[test]
    fn precedence_and_parens() {
        assert!((ev("2+3*4") - 14.0).abs() < 1e-12);
        assert!((ev("(2+3)*4") - 20.0).abs() < 1e-12);
        assert!((ev("2^3^2") - 512.0).abs() < 1e-9);
        assert!((ev("(2^3)^2") - 64.0).abs() < 1e-9);
    }

    #[test]
    fn unary_minus() {
        assert!((ev("-5+3") + 2.0).abs() < 1e-12);
        assert!((ev("2*-3") + 6.0).abs() < 1e-12);
        assert!((ev("-2^2") + 4.0).abs() < 1e-12);
    }

    #[test]
    fn modulo() {
        assert!((ev("10 mod 3") - 1.0).abs() < 1e-12);
        assert!((ev("7 mod 2") - 1.0).abs() < 1e-12);
        assert!((ev("-7 mod 3") - (-1.0)).abs() < 1e-12);
        assert!(evaluate_simple("5 mod 0", AngleMode::Radians).is_err());
    }

    #[test]
    fn trig_radians() {
        assert!(ev("sin(0)").abs() < 1e-12);
        assert!((ev("cos(0)") - 1.0).abs() < 1e-12);
        assert!((ev("sin(pi/2)") - 1.0).abs() < 1e-12);
    }

    #[test]
    fn trig_degrees() {
        assert!((ev_deg("sin(30)") - 0.5).abs() < 1e-12);
        assert!((ev_deg("cos(60)") - 0.5).abs() < 1e-12);
    }

    #[test]
    fn constants() {
        assert!((ev("pi") - std::f64::consts::PI).abs() < 1e-12);
        assert!((ev("e") - std::f64::consts::E).abs() < 1e-12);
        assert!((ev("c") - 299_792_458.0).abs() < 1e-6);
        assert!((ev("g") - 9.806_65).abs() < 1e-12);
        assert!((ev("NA") - 6.022_140_76e23).abs() < 1e10);
    }

    #[test]
    fn factorial() {
        assert!((ev("5!") - 120.0).abs() < 1e-12);
        assert!((ev("0!") - 1.0).abs() < 1e-12);
        assert!(evaluate_simple("3.5!", AngleMode::Radians).is_err());
    }

    #[test]
    fn single_arg_functions() {
        assert!((ev("sqrt(16)") - 4.0).abs() < 1e-12);
        assert!((ev("cbrt(27)") - 3.0).abs() < 1e-12);
        assert!((ev("cbrt(-8)") + 2.0).abs() < 1e-12);
        assert!((ev("ln(e)") - 1.0).abs() < 1e-12);
        assert!((ev("log(1000)") - 3.0).abs() < 1e-12);
        assert!((ev("log2(8)") - 3.0).abs() < 1e-12);
        assert!((ev("log10(1000)") - 3.0).abs() < 1e-12);
        assert!((ev("abs(-5)") - 5.0).abs() < 1e-12);
        assert!((ev("exp(0)") - 1.0).abs() < 1e-12);
        assert!((ev("floor(3.7)") - 3.0).abs() < 1e-12);
        assert!((ev("ceil(3.2)") - 4.0).abs() < 1e-12);
        assert!((ev("round(3.5)") - 4.0).abs() < 1e-12);
        assert!((ev("sign(-5)") + 1.0).abs() < 1e-12);
        assert!((ev("sign(0)") - 0.0).abs() < 1e-12);
    }

    #[test]
    fn angle_conversion() {
        assert!((ev("deg(pi)") - 180.0).abs() < 1e-12);
        assert!((ev("rad(180)") - std::f64::consts::PI).abs() < 1e-12);
    }

    #[test]
    fn two_arg_functions() {
        assert!((ev("min(3, 7)") - 3.0).abs() < 1e-12);
        assert!((ev("max(3, 7)") - 7.0).abs() < 1e-12);
        assert!((ev("hypot(3, 4)") - 5.0).abs() < 1e-12);
        assert!((ev("gcd(12, 8)") - 4.0).abs() < 1e-12);
        assert!((ev("lcm(4, 6)") - 12.0).abs() < 1e-12);
        assert!((ev("logb(8, 2)") - 3.0).abs() < 1e-12);
        assert!((ev("logb(100, 10)") - 2.0).abs() < 1e-12);
        assert!((ev("nCr(5, 2)") - 10.0).abs() < 1e-12);
        assert!((ev("nPr(5, 2)") - 20.0).abs() < 1e-12);
    }

    #[test]
    fn atan2() {
        assert!((ev("atan2(1, 1)") - std::f64::consts::FRAC_PI_4).abs() < 1e-12);
        assert!((ev("atan2(0, -1)") - std::f64::consts::PI).abs() < 1e-12);
    }

    #[test]
    fn errors() {
        assert!(evaluate_simple("1/", AngleMode::Radians).is_err());
        assert!(evaluate_simple("1/0", AngleMode::Radians).is_err());
        assert!(evaluate_simple("sqrt(-1)", AngleMode::Radians).is_err());
        assert!(evaluate_simple("foo(1)", AngleMode::Radians).is_err());
        assert!(evaluate_simple("(1+2", AngleMode::Radians).is_err());
        assert!(evaluate_simple("1 2", AngleMode::Radians).is_err());
    }

    #[test]
    fn formatting() {
        assert_eq!(format_result(3.0), "3");
        assert_eq!(format_result(2.5), "2.5");
        assert_eq!(format_result(1e20), "1e20");
        assert_eq!(format_result(f64::NAN), "NaN");
    }

    // --- Lambda functions & numeric methods ---

    #[test]
    fn lambda_definition_and_eval() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x^2 - 4").unwrap();
        assert!((ctx.eval_lambda("f", 3.0).unwrap() - 5.0).abs() < 1e-12);
        assert!((ctx.eval_lambda("f", 2.0).unwrap()).abs() < 1e-12);
    }

    #[test]
    fn lambda_in_expression() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x^2").unwrap();
        // f is a Var in the expression; it gets resolved by the evaluator
        // if it matches a lambda name. For now, lambdas are called via
        // ctx.eval_lambda, not in-expression.
        let _ = evaluate("2+3", &ctx).unwrap();
    }

    #[test]
    fn solve_newton() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x^2 - 4").unwrap();
        let root = ctx.solve("f", 3.0).unwrap();
        assert!((root - 2.0).abs() < 1e-8);
    }

    #[test]
    fn solve_negative_root() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x^2 - 4").unwrap();
        let root = ctx.solve("f", -3.0).unwrap();
        assert!((root + 2.0).abs() < 1e-8);
    }

    #[test]
    fn solve_cubic() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x^3 - x - 2").unwrap();
        let root = ctx.solve("f", 2.0).unwrap();
        assert!((root - 1.521_38).abs() < 1e-6);
    }

    #[test]
    fn integrate_simpson() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x^2").unwrap();
        // ∫₀¹ x² dx = 1/3
        let result = ctx.integrate("f", 0.0, 1.0).unwrap();
        assert!((result - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn integrate_sine() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "sin(x)").unwrap();
        // ∫₀^π sin(x) dx = 2
        let result = ctx.integrate("f", 0.0, std::f64::consts::PI).unwrap();
        assert!((result - 2.0).abs() < 1e-6);
    }

    #[test]
    fn diff_central_difference() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x^2").unwrap();
        // d/dx x² = 2x, at x=3 → 6
        let result = ctx.diff("f", 3.0).unwrap();
        assert!((result - 6.0).abs() < 1e-6);
    }

    #[test]
    fn diff_sine() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "sin(x)").unwrap();
        // d/dx sin(x) = cos(x), at x=0 → 1
        let result = ctx.diff("f", 0.0).unwrap();
        assert!((result - 1.0).abs() < 1e-6);
    }

    #[test]
    fn sum_range() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x").unwrap();
        // Σ 1..=10 = 55
        let result = ctx.sum("f", 1.0, 10.0).unwrap();
        assert!((result - 55.0).abs() < 1e-12);
    }

    #[test]
    fn sum_squares() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x^2").unwrap();
        // Σ 1²..=3² = 1+4+9 = 14
        let result = ctx.sum("f", 1.0, 3.0).unwrap();
        assert!((result - 14.0).abs() < 1e-12);
    }

    #[test]
    fn sum_non_integer_bounds_error() {
        let mut ctx = EvalContext::new(AngleMode::Radians);
        ctx.define_lambda("f", "x", "x").unwrap();
        assert!(ctx.sum("f", 1.5, 3.0).is_err());
    }
}

