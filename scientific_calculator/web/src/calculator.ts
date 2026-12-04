/**
 * Scientific calculator UI — TypeScript front-end.
 *
 * The expression engine is a standalone mirror of the Rust engine (calc.rs)
 * so the web UI works without the Rust binary.
 *
 * # Expression language
 *
 * ## Operators (precedence low → high)
 * `+ -` (1), `* / mod` (2), unary minus (3), `^` (4, right-assoc), `!` (5, postfix)
 *
 * ## Functions
 *
 * ### Single-argument
 * `sin cos tan asin acos atan` — trig (RAD/DEG aware)
 * `sqrt cbrt ln log log2 log10 exp abs floor ceil round sign`
 * `deg(x)` — radians → degrees, `rad(x)` — degrees → radians
 *
 * ### Two-argument
 * `min(a,b) max(a,b) hypot(a,b) atan2(y,x) gcd(a,b) lcm(a,b)`
 * `logb(x,b)` — log of x base b, `nCr(n,k)` `nPr(n,k)`
 *
 * ## Constants
 * `pi e c g h k R NA qe mu0 epsilon0`
 * (c=light, g=gravity, h=Planck, k=Boltzmann, R=gas, NA=Avogadro,
 *  qe=elementary charge, mu0=permeability, epsilon0=permittivity)
 *
 * ## Lambda functions & numeric methods
 * Define a named function with `defineLambda`:
 * ```ts
 * ctx.defineLambda("f", "x", "x^2 - 4");
 * ctx.solve("f", 3.0);         // Newton's method → 2.0
 * ctx.integrate("f", 0.0, 2.0); // Simpson's rule → -3.2
 * ctx.diff("f", 3.0);           // central difference → 6.0
 * ctx.sum("f", 1, 10);          // Σ f(i) for i=1..=10
 * ```
 */

// ─── Expression Engine (mirror of Rust calc.rs) ─────────────────────────────

type Token =
  | { kind: "num"; value: number }
  | { kind: "const"; name: string }
  | { kind: "func"; name: string }
  | { kind: "var"; name: string }
  | { kind: "op"; op: "+" | "-" | "*" | "/" | "^" | "mod" }
  | { kind: "neg" }
  | { kind: "fact" }
  | { kind: "lparen" }
  | { kind: "rparen" }
  | { kind: "comma" };

type AngleMode = "rad" | "deg";

class CalcError extends Error {}

// ─── Constants ───────────────────────────────────────────────────────────────

const CONSTANTS: Record<string, number> = {
  pi: Math.PI,
  e: Math.E,
  c: 299_792_458.0, // speed of light (m/s)
  g: 9.806_65, // standard gravity (m/s²)
  h: 6.626_070_15e-34, // Planck constant (J·s)
  k: 1.380_649e-23, // Boltzmann constant (J/K)
  r: 8.314_462_618, // gas constant (J/(mol·K))
  na: 6.022_140_76e23, // Avogadro's number (1/mol)
  qe: 1.602_176_634e-19, // elementary charge (C)
  mu0: 1.256_637_062_12e-6, // vacuum permeability (H/m)
  epsilon0: 8.854_187_812_8e-12, // vacuum permittivity (F/m)
};

const SINGLE_ARG_FUNCS = new Set([
  "sin", "cos", "tan", "asin", "acos", "atan",
  "sqrt", "cbrt", "ln", "log", "log2", "log10",
  "exp", "abs", "floor", "ceil", "round", "sign",
  "deg", "rad",
]);

const TWO_ARG_FUNCS = new Set([
  "min", "max", "hypot", "atan2", "gcd", "lcm",
  "logb", "ncr", "npr",
]);

// ─── Lambda & Context ────────────────────────────────────────────────────────

interface Lambda {
  name: string;
  param: string;
  body: Token[];
}

class EvalContext {
  angleMode: AngleMode;
  lambdas: Map<string, Lambda>;

  constructor(mode: AngleMode = "rad") {
    this.angleMode = mode;
    this.lambdas = new Map();
  }

  /** Define a lambda: `let f(x) = <expr>`. */
  defineLambda(name: string, param: string, bodyExpr: string): void {
    const tokens = tokenize(bodyExpr);
    const rpn = toRpn(tokens);
    this.lambdas.set(name, { name, param, body: rpn });
  }

  /** Evaluate a lambda with a given argument value. */
  evalLambda(name: string, x: number): number {
    const lambda = this.lambdas.get(name);
    if (!lambda) throw new CalcError(`undefined function \`${name}\``);
    const ctx = new EvalContext(this.angleMode);
    for (const [k, v] of this.lambdas) {
      if (k !== name) ctx.lambdas.set(k, v);
    }
    const rpn: Token[] = lambda.body.map((t) => {
      if (t.kind === "var" && t.name === lambda.param) {
        return { kind: "num", value: x };
      }
      return t;
    });
    return evalRpn(rpn, ctx);
  }

  /** Find a root of f(x) = 0 near x0 using Newton's method. */
  solve(funcName: string, x0: number): number {
    let x = x0;
    const tol = 1e-12;
    const maxIter = 100;

    for (let i = 0; i < maxIter; i++) {
      const f = this.evalLambda(funcName, x);
      if (Math.abs(f) < tol) return x;
      const h = 1e-8;
      const fp = (this.evalLambda(funcName, x + h) - this.evalLambda(funcName, x - h)) / (2.0 * h);
      if (Math.abs(fp) < 1e-15) break;
      const xNew = x - f / fp;
      if (Number.isFinite(xNew) && Math.abs(xNew - x) < tol) return xNew;
      x = xNew;
    }

    // Bisection fallback.
    let lo = x0 - 1.0;
    let hi = x0 + 1.0;
    for (let i = 0; i < 200; i++) {
      const flo = this.evalLambda(funcName, lo);
      const fhi = this.evalLambda(funcName, hi);
      if (flo * fhi > 0.0) {
        lo -= 1.0;
        hi += 1.0;
        continue;
      }
      for (let j = 0; j < 200; j++) {
        const mid = (lo + hi) / 2.0;
        const fmid = this.evalLambda(funcName, mid);
        if (Math.abs(fmid) < 1e-12) return mid;
        if (flo * fmid < 0.0) {
          hi = mid;
        } else {
          lo = mid;
        }
      }
      return (lo + hi) / 2.0;
    }

    throw new CalcError("solve: no root found within search range");
  }

  /** Numerically integrate f(x) from a to b using Simpson's rule. */
  integrate(funcName: string, a: number, b: number): number {
    const n = 1000;
    const h = (b - a) / n;
    let sum = this.evalLambda(funcName, a) + this.evalLambda(funcName, b);
    for (let i = 1; i < n; i++) {
      const x = a + i * h;
      const coeff = i % 2 === 0 ? 2.0 : 4.0;
      sum += coeff * this.evalLambda(funcName, x);
    }
    return (sum * h) / 3.0;
  }

  /** Numerical derivative of f(x) at x using central differences. */
  diff(funcName: string, x: number): number {
    const h = 1e-8;
    const fp = this.evalLambda(funcName, x + h);
    const fm = this.evalLambda(funcName, x - h);
    return (fp - fm) / (2.0 * h);
  }

  /** Sum f(i) for integer i from a to b (inclusive). */
  sum(funcName: string, a: number, b: number): number {
    if (a % 1 !== 0 || b % 1 !== 0) {
      throw new CalcError("sum: bounds must be integers");
    }
    if (a > b) {
      throw new CalcError("sum: a must be ≤ b");
    }
    let total = 0.0;
    for (let i = Math.floor(a); i <= Math.floor(b); i++) {
      total += this.evalLambda(funcName, i);
    }
    return total;
  }
}

// ─── Tokenizer ───────────────────────────────────────────────────────────────

function tokenize(input: string): Token[] {
  const tokens: Token[] = [];
  let i = 0;

  while (i < input.length) {
    const c = input[i];
    if (c === " " || c === "\t") {
      i++;
    } else if (c === "+") {
      tokens.push({ kind: "op", op: "+" });
      i++;
    } else if (c === "-") {
      tokens.push({ kind: "op", op: "-" });
      i++;
    } else if (c === "*") {
      tokens.push({ kind: "op", op: "*" });
      i++;
    } else if (c === "/") {
      tokens.push({ kind: "op", op: "/" });
      i++;
    } else if (c === "^") {
      tokens.push({ kind: "op", op: "^" });
      i++;
    } else if (c === "!") {
      tokens.push({ kind: "fact" });
      i++;
    } else if (c === "(") {
      tokens.push({ kind: "lparen" });
      i++;
    } else if (c === ")") {
      tokens.push({ kind: "rparen" });
      i++;
    } else if (c === ",") {
      tokens.push({ kind: "comma" });
      i++;
    } else if (/[0-9.]/.test(c)) {
      const start = i;
      let dots = 0;
      while (i < input.length && /[0-9.]/.test(input[i])) {
        if (input[i] === ".") dots++;
        i++;
      }
      if (dots > 1) throw new CalcError(`malformed number at position ${start}`);
      const text = input.slice(start, i);
      const value = parseFloat(text);
      if (isNaN(value)) throw new CalcError(`invalid number \`${text}\``);
      tokens.push({ kind: "num", value });
    } else if (/[a-zA-Z]/.test(c)) {
      const start = i;
      while (i < input.length && /[a-zA-Z0-9_]/.test(input[i])) i++;
      const word = input.slice(start, i).toLowerCase();
      if (word in CONSTANTS) {
        tokens.push({ kind: "const", name: word });
      } else if (SINGLE_ARG_FUNCS.has(word) || TWO_ARG_FUNCS.has(word)) {
        tokens.push({ kind: "func", name: word });
      } else if (word === "mod") {
        tokens.push({ kind: "op", op: "mod" });
      } else {
        tokens.push({ kind: "var", name: word });
      }
    } else {
      throw new CalcError(`unexpected character \`${c}\``);
    }
  }

  return tokens;
}

// ─── Shunting-Yard Parser ────────────────────────────────────────────────────

function precedence(t: Token, pos: number, unary: Set<number>): number {
  if (t.kind === "neg") return 3;
  if (t.kind === "op" && (t.op === "+" || t.op === "-")) {
    return unary.has(pos) ? 3 : 1;
  }
  if (t.kind === "op" && (t.op === "*" || t.op === "/" || t.op === "mod")) return 2;
  if (t.kind === "op" && t.op === "^") return 4;
  if (t.kind === "fact") return 5;
  return 0;
}

function toRpn(tokens: Token[]): Token[] {
  const output: Token[] = [];
  const stack: { token: Token; pos: number }[] = [];
  const unary = new Set<number>();
  let expectValue = true;

  for (let pos = 0; pos < tokens.length; pos++) {
    const token = tokens[pos];

    // Unary minus detection.
    if (token.kind === "op" && token.op === "-" && expectValue) {
      stack.push({ token: { kind: "neg" }, pos });
      unary.add(pos);
      continue;
    }

    switch (token.kind) {
      case "num":
      case "const":
      case "var":
        if (!expectValue) throw new CalcError("unexpected value");
        output.push(token);
        expectValue = false;
        break;

      case "func":
        if (!expectValue) throw new CalcError("unexpected function");
        stack.push({ token, pos });
        if (tokens[pos + 1]?.kind !== "lparen") {
          throw new CalcError(`function \`${token.name}\` requires parentheses`);
        }
        break;

      case "op": {
        if (expectValue) throw new CalcError("unexpected operator");
        const prec = precedence(token, pos, unary);
        while (stack.length > 0) {
          const top = stack[stack.length - 1];
          const topPrec = precedence(top.token, top.pos, unary);
          if (topPrec === 0) break;
          const isUnary = top.token.kind === "neg";
          const shouldPop = isUnary
            ? topPrec > prec
            : token.op === "^"
              ? topPrec > prec
              : topPrec >= prec;
          if (shouldPop) {
            const popped = stack.pop()!;
            output.push(popped.token);
          } else {
            break;
          }
        }
        stack.push({ token, pos });
        expectValue = true;
        break;
      }

      case "fact":
        if (expectValue) throw new CalcError("unexpected `!`");
        output.push(token);
        break;

      case "comma": {
        if (expectValue) throw new CalcError("unexpected `,`");
        while (stack.length > 0) {
          const top = stack[stack.length - 1];
          if (top.token.kind === "lparen" || top.token.kind === "comma") break;
          const topPrec = precedence(top.token, top.pos, unary);
          if (topPrec === 0) break;
          const isUnary = top.token.kind === "neg";
          const toPush = isUnary ? { kind: "neg" as const } : top.token;
          stack.pop();
          output.push(toPush);
        }
        expectValue = true;
        break;
      }

      case "lparen":
        if (!expectValue) throw new CalcError("unexpected `(`");
        stack.push({ token, pos });
        break;

      case "rparen": {
        if (expectValue) throw new CalcError("unexpected `)`");
        let foundOpen = false;
        while (stack.length > 0) {
          const top = stack.pop()!;
          if (top.token.kind === "lparen") {
            foundOpen = true;
            break;
          }
          output.push(top.token);
        }
        if (!foundOpen) throw new CalcError("unmatched `)`");
        if (stack.length > 0 && stack[stack.length - 1].token.kind === "func") {
          output.push(stack.pop()!.token);
        }
        break;
      }

      case "neg":
        break;
    }
  }

  while (stack.length > 0) {
    const { token } = stack.pop()!;
    if (token.kind === "lparen") throw new CalcError("unmatched `(`");
    output.push(token);
  }

  return output;
}

// ─── Evaluator ───────────────────────────────────────────────────────────────

function factorial(n: number): number {
  if (n < 0 || n !== Math.floor(n)) {
    throw new CalcError("factorial needs a non-negative integer");
  }
  if (n > 170) throw new CalcError("factorial too large (max 170!)");
  let result = 1;
  for (let i = 2; i <= n; i++) result *= i;
  return result;
}

function gcd(a: number, b: number): number {
  a = Math.abs(Math.trunc(a));
  b = Math.abs(Math.trunc(b));
  while (b !== 0) {
    const r = a % b;
    a = b;
    b = r;
  }
  return a;
}

function lcm(a: number, b: number): number {
  const g = gcd(a, b);
  if (g === 0) return 0;
  return (a / g) * b;
}

function funcArity(name: string): number {
  if (TWO_ARG_FUNCS.has(name)) return 2;
  return 1;
}

function applyFunction(name: string, args: number[], mode: AngleMode): number {
  const toRad = (v: number) => (mode === "deg" ? (v * Math.PI) / 180 : v);
  const fromRad = (v: number) => (mode === "deg" ? (v * 180) / Math.PI : v);
  const x = args[0];

  switch (name) {
    // Trig.
    case "sin":
      return Math.sin(toRad(x));
    case "cos":
      return Math.cos(toRad(x));
    case "tan": {
      const t = Math.tan(toRad(x));
      return Number.isFinite(t) ? fromRad(t) : t;
    }
    case "asin":
      if (x < -1 || x > 1) throw new CalcError("asin domain is [-1, 1]");
      return fromRad(Math.asin(x));
    case "acos":
      if (x < -1 || x > 1) throw new CalcError("acos domain is [-1, 1]");
      return fromRad(Math.acos(x));
    case "atan":
      return fromRad(Math.atan(x));
    // Roots & logs.
    case "sqrt":
      if (x < 0) throw new CalcError("sqrt of negative number");
      return Math.sqrt(x);
    case "cbrt":
      return Math.cbrt(x);
    case "ln":
      if (x <= 0) throw new CalcError("ln domain is (0, ∞)");
      return Math.log(x);
    case "log":
    case "log10":
      if (x <= 0) throw new CalcError("log domain is (0, ∞)");
      return Math.log10(x);
    case "log2":
      if (x <= 0) throw new CalcError("log2 domain is (0, ∞)");
      return Math.log2(x);
    case "exp":
      return Math.exp(x);
    // Rounding & sign.
    case "abs":
      return Math.abs(x);
    case "floor":
      return Math.floor(x);
    case "ceil":
      return Math.ceil(x);
    case "round":
      return Math.round(x);
    case "sign":
      return x === 0 ? 0 : Math.sign(x);
    // Angle conversion.
    case "deg":
      return (x * 180) / Math.PI;
    case "rad":
      return (x * Math.PI) / 180;
    // Two-arg: comparison & geometry.
    case "min":
      return Math.min(args[0], args[1]);
    case "max":
      return Math.max(args[0], args[1]);
    case "hypot":
      return Math.hypot(args[0], args[1]);
    case "atan2":
      return fromRad(Math.atan2(args[0], args[1]));
    // Two-arg: number theory.
    case "gcd":
      return gcd(args[0], args[1]);
    case "lcm":
      return lcm(args[0], args[1]);
    // Two-arg: logarithm with arbitrary base.
    case "logb": {
      if (x <= 0) throw new CalcError("logb: x must be > 0");
      if (args[1] <= 0 || Math.abs(args[1] - 1.0) < 1e-15) {
        throw new CalcError("logb: base must be > 0 and ≠ 1");
      }
      return Math.log(x) / Math.log(args[1]);
    }
    // Two-arg: combinatorics.
    case "ncr": {
      const n = args[0];
      const k = args[1];
      if (n < 0 || k < 0 || k > n || n % 1 !== 0 || k % 1 !== 0) {
        throw new CalcError("nCr: need 0 ≤ k ≤ n, both integers");
      }
      let result = 1.0;
      for (let i = 0; i < k; i++) {
        result *= (n - i) / (i + 1);
      }
      return result;
    }
    case "npr": {
      const n = args[0];
      const k = args[1];
      if (n < 0 || k < 0 || k > n || n % 1 !== 0 || k % 1 !== 0) {
        throw new CalcError("nPr: need 0 ≤ k ≤ n, both integers");
      }
      let result = 1.0;
      for (let i = 0; i < k; i++) {
        result *= n - i;
      }
      return result;
    }
    default:
      throw new CalcError(`unknown function \`${name}\``);
  }
}

function evalRpn(rpn: Token[], ctx: EvalContext): number {
  const stack: number[] = [];

  for (const token of rpn) {
    switch (token.kind) {
      case "num":
        stack.push(token.value);
        break;
      case "const":
        stack.push(CONSTANTS[token.name] ?? 0.0);
        break;
      case "var":
        throw new CalcError(`undefined variable \`${token.name}\``);
      case "neg": {
        const a = stack.pop();
        if (a === undefined) throw new CalcError("missing operand");
        stack.push(-a);
        break;
      }
      case "op": {
        const b = stack.pop();
        const a = stack.pop();
        if (a === undefined || b === undefined) throw new CalcError("missing operand");
        switch (token.op) {
          case "+":
            stack.push(a + b);
            break;
          case "-":
            stack.push(a - b);
            break;
          case "*":
            stack.push(a * b);
            break;
          case "/":
            if (b === 0) throw new CalcError("division by zero");
            stack.push(a / b);
            break;
          case "^":
            stack.push(Math.pow(a, b));
            break;
          case "mod":
            if (b === 0) throw new CalcError("modulo by zero");
            stack.push(a % b);
            break;
        }
        break;
      }
      case "fact": {
        const a = stack.pop();
        if (a === undefined) throw new CalcError("missing operand");
        stack.push(factorial(a));
        break;
      }
      case "func": {
        const arity = funcArity(token.name);
        const args: number[] = [];
        for (let i = 0; i < arity; i++) {
          const v = stack.pop();
          if (v === undefined) throw new CalcError("missing operand");
          args.push(v);
        }
        args.reverse();
        stack.push(applyFunction(token.name, args, ctx.angleMode));
        break;
      }
      default:
        throw new CalcError("stray token in RPN");
    }
  }

  if (stack.length !== 1) throw new CalcError("incomplete expression");
  return stack[0];
}

function formatResult(value: number): string {
  if (Number.isNaN(value)) return "NaN";
  if (!Number.isFinite(value)) return value > 0 ? "∞" : "-∞";
  const abs = Math.abs(value);
  if (abs !== 0 && (abs >= 1e15 || abs < 1e-9)) {
    return value.toExponential();
  }
  if (Math.abs(value - Math.round(value)) < 1e-12) {
    return Math.round(value).toString();
  }
  return value.toFixed(10).replace(/0+$/, "").replace(/\.$/, "");
}

/** Evaluate a full expression string in the given context. */
function evaluate(input: string, ctx: EvalContext): number {
  const tokens = tokenize(input);
  const rpn = toRpn(tokens);
  return evalRpn(rpn, ctx);
}

/** Convenience: evaluate with a plain angle mode (no lambdas). */
function evaluateSimple(input: string, mode: AngleMode): number {
  const ctx = new EvalContext(mode);
  return evaluate(input, ctx);
}

// ─── UI State ────────────────────────────────────────────────────────────────

interface CalculatorState {
  expr: string;
  lastResult: string | null;
  angleMode: AngleMode;
  freshEntry: boolean;
}

function append(state: CalculatorState, text: string): void {
  if (state.freshEntry) {
    state.expr = "";
    state.freshEntry = false;
  }
  state.expr += text;
  state.lastResult = null;
}

function backspace(state: CalculatorState): void {
  state.expr = state.expr.slice(0, -1);
  state.lastResult = null;
}

function clear(state: CalculatorState): void {
  state.expr = "";
  state.lastResult = null;
  state.freshEntry = false;
}

function evaluateExpr(state: CalculatorState): void {
  if (state.expr.trim() === "") return;
  try {
    const value = evaluateSimple(state.expr, state.angleMode);
    const formatted = formatResult(value);
    state.lastResult = formatted;
    state.expr = formatted;
    state.freshEntry = true;
  } catch (e) {
    state.lastResult = `Error: ${e instanceof Error ? e.message : String(e)}`;
    state.freshEntry = true;
  }
}

// ─── DOM Rendering ──────────────────────────────────────────────────────────

const KEYPAD_ROWS: string[][] = [
  ["sin", "cos", "tan", "÷"],
  ["asin", "acos", "atan", "×"],
  ["sqrt", "ln", "log", "−"],
  ["exp", "abs", "!", "+"],
  ["7", "8", "9", "("],
  ["4", "5", "6", ")"],
  ["1", "2", "3", "^"],
  ["0", ".", "pi", "e"],
];

const OP_MAP: Record<string, string> = { "÷": "/", "×": "*", "−": "-" };
const IS_OP = new Set(["/", "*", "-", "+", "^", "!", "(", ")"]);

function createCalculator(container: HTMLElement): {
  state: CalculatorState;
  render: () => void;
  destroy: () => void;
} {
  const state: CalculatorState = {
    expr: "",
    lastResult: null,
    angleMode: "rad",
    freshEntry: false,
  };

  // Build DOM.
  container.innerHTML = `
    <div class="calc">
      <div class="calc-display">
        <div class="calc-last-result"></div>
        <div class="calc-expr">0</div>
      </div>
      <div class="calc-mode-row">
        <button class="calc-mode-btn">Angle: RAD</button>
        <button class="calc-clear-btn">Clear</button>
      </div>
      <div class="calc-keypad"></div>
      <button class="calc-equals">= Evaluate</button>
    </div>
  `;

  const displayEl = container.querySelector(".calc-expr")!;
  const lastResultEl = container.querySelector(".calc-last-result")!;
  const modeBtn = container.querySelector(".calc-mode-btn")!;
  const clearBtn = container.querySelector(".calc-clear-btn")!;
  const keypadEl = container.querySelector(".calc-keypad")!;
  const equalsBtn = container.querySelector(".calc-equals")!;

  // Build keypad buttons.
  for (const row of KEYPAD_ROWS) {
    const rowEl = document.createElement("div");
    rowEl.className = "calc-keypad-row";
    for (const label of row) {
      const btn = document.createElement("button");
      btn.className = `calc-btn ${IS_OP.has(OP_MAP[label] ?? label) ? "calc-btn-op" : ""}`;
      btn.textContent = label;
      btn.addEventListener("click", () => {
        append(state, OP_MAP[label] ?? label);
        render();
      });
      rowEl.appendChild(btn);
    }
    keypadEl.appendChild(rowEl);
  }

  modeBtn.addEventListener("click", () => {
    state.angleMode = state.angleMode === "rad" ? "deg" : "rad";
    render();
  });

  clearBtn.addEventListener("click", () => {
    clear(state);
    render();
  });

  equalsBtn.addEventListener("click", () => {
    evaluateExpr(state);
    render();
  });

  function onKeydown(e: KeyboardEvent) {
    if (e.ctrlKey || e.metaKey) return;
    switch (e.key) {
      case "Enter":
        e.preventDefault();
        evaluateExpr(state);
        render();
        break;
      case "Backspace":
        backspace(state);
        render();
        break;
      case "Escape":
        clear(state);
        render();
        break;
      default:
        if (/^[0-9+\-*/^().!a-zA-Z,]$/.test(e.key)) {
          append(state, e.key);
          render();
        }
    }
  }

  document.addEventListener("keydown", onKeydown);

  function render(): void {
    displayEl.textContent = state.expr === "" ? "0" : state.expr;
    lastResultEl.textContent = state.lastResult ?? "";
    modeBtn.textContent = `Angle: ${state.angleMode === "rad" ? "RAD" : "DEG"}`;
  }

  render();

  return {
    state,
    render,
    destroy: () => document.removeEventListener("keydown", onKeydown),
  };
}

// ─── Export for testing / embedding ─────────────────────────────────────────

export {
  append,
  backspace,
  clear,
  evaluateExpr,
  createCalculator,
  tokenize,
  toRpn,
  evalRpn,
  evaluate,
  evaluateSimple,
  formatResult,
  CalcError,
  EvalContext,
  CONSTANTS,
  SINGLE_ARG_FUNCS,
  TWO_ARG_FUNCS,
};

// Auto-init if running in a browser with a #calc container.
if (typeof document !== "undefined") {
  const container = document.getElementById("calc");
  if (container) {
    createCalculator(container);
  }
}
