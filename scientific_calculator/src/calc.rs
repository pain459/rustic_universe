//! Pure scientific-calculator engine: tokenize, parse (shunting-yard), evaluate.
//!
//! No UI or I/O here — everything is unit-testable in isolation.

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
    /// A named constant (pi, e).
    Const(&'static str),
    /// A named function (sin, cos, tan, asin, acos, atan, sqrt, ln, log, exp, abs).
    Func(String),
    Plus,
    /// Binary subtraction.
    Minus,
    /// Unary negation (a minus in value position).
    Neg,
    Mul,
    Div,
    Pow,
    Fact,
    ParenOpen,
    ParenClose,
}

/// Tokenize an expression string.
///
/// Accepts digits, `.`, `+ - * / ^ ( ) !`, function names (`sin`, `cos`, ...),
/// constants (`pi`, `e`), and whitespace.
///
/// # Errors
///
/// Returns [`CalcError::Syntax`] for malformed numbers, unknown names, or
/// unexpected characters.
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
            c if c.is_ascii_digit() || c == '.' => {
                // Read a number: digits and at most one dot.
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
                // Read a word: function name or constant.
                let start = i;
                while i < chars.len() && chars[i].is_ascii_alphanumeric() {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let lower = word.to_ascii_lowercase();
                match lower.as_str() {
                    "pi" => tokens.push(Token::Const("pi")),
                    "e" => tokens.push(Token::Const("e")),
                    "sin" | "cos" | "tan" | "asin" | "acos" | "atan"
                    | "sqrt" | "ln" | "log" | "exp" | "abs" => {
                        tokens.push(Token::Func(lower.clone()));
                    }
                    _ => {
                        return Err(CalcError::Parse(format!(
                            "unknown name `{word}`"
                        )))
                    }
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

/// Convert tokens to Reverse Polish Notation using the shunting-yard algorithm.
///
/// Precedence (low → high): `+ -` (1) < `* /` (2) < unary minus (3) < `^` (4)
/// < postfix `!` (5). `^` is right-associative; binary `+ - * /` are
/// left-associative.
///
/// A minus in value position (start of input, after an operator, or after `(`)
/// is unary negation: it is pushed onto the operator stack with precedence 3.
///
/// Pop rule: when a new operator arrives, pop operators from the stack while
/// the top has *higher* precedence, or *equal-or-higher* precedence for
/// left-associative operators. A **unary** minus is the exception: it is only
/// popped by a *strictly higher*-precedence operator (e.g. `^`). This keeps it
/// on the stack until its operand has been emitted, so it is written to the
/// output immediately *after* its operand — the correct RPN order. Popping it
/// on an equal/lower-precedence operator would emit it before its operand.
/// Precedence of an operator token. A `Minus` at a position listed in
/// `unary_positions` is unary negation (precedence 3); otherwise it is binary
/// subtraction (precedence 1). Parentheses and functions return 0.
fn precedence(t: &Token, pos: usize, unary: &[usize]) -> u8 {
    match t {
        Token::Plus | Token::Minus => {
            if unary.binary_search(&pos).is_ok() {
                3 // unary minus
            } else {
                1
            }
        }
        Token::Mul | Token::Div => 2,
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
/// Returns [`CalcError::Syntax`] for unmatched parentheses, unexpected
/// operators, or two consecutive values.
///
/// # Panics
///
/// Panics if the operator stack is unexpectedly empty during the pop loop
/// (should not happen with valid token sequences).
#[allow(clippy::too_many_lines)]
pub fn to_rpn(tokens: &[Token]) -> Result<Vec<Token>, CalcError> {
    let mut output: Vec<Token> = Vec::new();
    let mut stack: Vec<(Token, usize)> = Vec::new(); // (token, input position)
    let mut unary_positions: Vec<usize> = Vec::new();

    let mut expect_value = true; // true at start and after operators/open paren

    for (pos, token) in tokens.iter().enumerate() {
        // A minus in value position is unary negation.
        if *token == Token::Minus && expect_value {
            stack.push((Token::Minus, pos));
            unary_positions.push(pos);
            // expect_value stays true: still expecting a value.
            continue;
        }

        match token {
            Token::Num(_) | Token::Const(_) => {
                if !expect_value {
                    return Err(CalcError::Parse("unexpected number".into()));
                }
                output.push(token.clone());
                expect_value = false;
            }
            Token::Func(_) => {
                if !expect_value {
                    return Err(CalcError::Parse("unexpected function".into()));
                }
                stack.push((token.clone(), pos));
                // A function must be followed by '('.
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
            Token::Plus | Token::Minus | Token::Mul | Token::Div | Token::Pow => {
                // A minus here is binary subtraction (unary was handled above).
                if expect_value {
                    return Err(CalcError::Parse("unexpected operator".into()));
                }
                let prec = precedence(token, pos, &unary_positions);
                while let Some(&(ref top, top_pos)) = stack.last() {
                    let top_prec = precedence(top, top_pos, &unary_positions);
                    if top_prec == 0 {
                        break; // open paren or function: stop popping
                    }
                    let is_unary = *top == Token::Minus
                        && unary_positions.binary_search(&top_pos).is_ok();
                    let should_pop = if is_unary {
                        // Unary minus: only a strictly higher-precedence
                        // operator (e.g. `^`) may pop it.
                        top_prec > prec
                    } else {
                        match token {
                            Token::Pow => top_prec > prec, // right-associative
                            _ => top_prec >= prec,         // left-associative
                        }
                    };
                    if should_pop {
                        let popped = stack.pop().unwrap().0;
                        // A unary minus is emitted as Neg (single-operand).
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
                output.push(Token::Fact); // postfix: emit immediately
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
                    // A unary minus is emitted as Neg (single-operand).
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
                // If a function sits on top of the popped open paren, pop it too.
                if let Some((Token::Func(_), _)) = stack.last() {
                    output.push(stack.pop().unwrap().0);
                }
            }
            // Neg is only ever produced by this function (never tokenized), so it
            // cannot appear in the input token stream.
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

/// Evaluate an RPN token list.
///
/// A `Minus` in the RPN is binary subtraction. Unary negation was resolved
/// during parsing: the unary minus is emitted to the RPN immediately after its
/// operand, so the evaluator sees the operand on the stack first.
///
/// # Errors
///
/// Returns [`CalcError::Domain`] for division by zero, sqrt of a negative
/// number, factorial of a non-integer, or out-of-domain trig arguments.
/// Returns [`CalcError::Syntax`] for missing operands or an incomplete
/// expression.
pub fn eval_rpn(rpn: &[Token], mode: AngleMode) -> Result<f64, CalcError> {
    let mut stack: Vec<f64> = Vec::new();

    for token in rpn {
        match token {
            Token::Num(n) => stack.push(*n),
            Token::Const(name) => {
                let v = match *name {
                    "pi" => std::f64::consts::PI,
                    "e" => std::f64::consts::E,
                    _ => return Err(CalcError::Parse(format!("unknown constant `{name}`"))),
                };
                stack.push(v);
            }
            Token::Neg => {
                let a = stack.pop().ok_or(CalcError::Parse("missing operand".into()))?;
                stack.push(-a);
            }
            Token::Plus | Token::Minus | Token::Mul | Token::Div | Token::Pow => {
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
                    _ => unreachable!(),
                };
                stack.push(r);
            }
            Token::Fact => {
                let a = stack.pop().ok_or(CalcError::Parse("missing operand".into()))?;
                stack.push(factorial(a)?);
            }
            Token::Func(name) => {
                let a = stack.pop().ok_or(CalcError::Parse("missing operand".into()))?;
                let r = apply_function(name, a, mode)?;
                stack.push(r);
            }
            Token::ParenOpen | Token::ParenClose => {
                return Err(CalcError::Parse("stray parenthesis".into()));
            }
        }
    }

    let [result] = stack.as_slice() else {
        return Err(CalcError::Parse("incomplete expression".into()));
    };
    Ok(*result)
}

/// Apply a named function to a value.
fn apply_function(name: &str, x: f64, mode: AngleMode) -> Result<f64, CalcError> {
    let to_rad = |v: f64| match mode {
        AngleMode::Radians => v,
        AngleMode::Degrees => v.to_radians(),
    };
    let from_rad = |v: f64| match mode {
        AngleMode::Radians => v,
        AngleMode::Degrees => v.to_degrees(),
    };

    let r = match name {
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
        "sqrt" => {
            if x < 0.0 {
                return Err(CalcError::Domain("sqrt of negative number".into()));
            }
            x.sqrt()
        }
        "ln" => {
            if x <= 0.0 {
                return Err(CalcError::Domain("ln domain is (0, ∞)".into()));
            }
            x.ln()
        }
        "log" => {
            if x <= 0.0 {
                return Err(CalcError::Domain("log domain is (0, ∞)".into()));
            }
            x.log10()
        }
        "exp" => x.exp(),
        "abs" => x.abs(),
        _ => return Err(CalcError::Parse(format!("unknown function `{name}`"))),
    };
    Ok(r)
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

/// Evaluate a full expression string.
///
/// # Errors
///
/// Propagates errors from [`tokenize`], [`to_rpn`], and [`eval_rpn`].
pub fn evaluate(input: &str, mode: AngleMode) -> Result<f64, CalcError> {
    let tokens = tokenize(input)?;
    let rpn = to_rpn(&tokens)?;
    eval_rpn(&rpn, mode)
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
        evaluate(expr, AngleMode::Radians).unwrap()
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
        assert!((ev("2^3^2") - 512.0).abs() < 1e-9); // right-assoc
        assert!((ev("(2^3)^2") - 64.0).abs() < 1e-9);
    }

    #[test]
    fn unary_minus() {
        assert!((ev("-5+3") + 2.0).abs() < 1e-12);
        assert!((ev("2*-3") + 6.0).abs() < 1e-12);
        assert!((ev("-2^2") + 4.0).abs() < 1e-12); // -2^2 = -(2^2)
    }

    #[test]
    fn trig_radians() {
        assert!(ev("sin(0)").abs() < 1e-12);
        assert!((ev("cos(0)") - 1.0).abs() < 1e-12);
        assert!((ev("sin(pi/2)") - 1.0).abs() < 1e-12);
    }

    #[test]
    fn trig_degrees() {
        let v = evaluate("sin(30)", AngleMode::Degrees).unwrap();
        assert!((v - 0.5).abs() < 1e-12);
        let v = evaluate("cos(60)", AngleMode::Degrees).unwrap();
        assert!((v - 0.5).abs() < 1e-12);
    }

    #[test]
    fn constants() {
        assert!((ev("pi") - std::f64::consts::PI).abs() < 1e-12);
        assert!((ev("e") - std::f64::consts::E).abs() < 1e-12);
    }

    #[test]
    fn factorial() {
        assert!((ev("5!") - 120.0).abs() < 1e-12);
        assert!((ev("0!") - 1.0).abs() < 1e-12);
        assert!(evaluate("3.5!", AngleMode::Radians).is_err());
    }

    #[test]
    fn functions() {
        assert!((ev("sqrt(16)") - 4.0).abs() < 1e-12);
        assert!((ev("ln(e)") - 1.0).abs() < 1e-12);
        assert!((ev("log(1000)") - 3.0).abs() < 1e-12);
        assert!((ev("abs(-5)") - 5.0).abs() < 1e-12);
        assert!((ev("exp(0)") - 1.0).abs() < 1e-12);
    }

    #[test]
    fn errors() {
        assert!(evaluate("1/", AngleMode::Radians).is_err());
        assert!(evaluate("1/0", AngleMode::Radians).is_err());
        assert!(evaluate("sqrt(-1)", AngleMode::Radians).is_err());
        assert!(evaluate("foo(1)", AngleMode::Radians).is_err());
        assert!(evaluate("(1+2", AngleMode::Radians).is_err());
        assert!(evaluate("1 2", AngleMode::Radians).is_err());
    }

    #[test]
    fn formatting() {
        assert_eq!(format_result(3.0), "3");
        assert_eq!(format_result(2.5), "2.5");
        assert_eq!(format_result(1e20), "1e20");
        assert_eq!(format_result(f64::NAN), "NaN");
    }
}




