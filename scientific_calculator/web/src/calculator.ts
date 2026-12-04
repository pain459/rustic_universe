/**
 * Scientific calculator UI — TypeScript front-end.
 *
 * The expression engine is Rust (calc.rs). In production, the Rust binary
 * exposes a CLI: `scientific_calculator_cli "expr" [rad|deg]` → result.
 * This TypeScript file provides:
 *   - A standalone JS expression evaluator (mirror of the Rust engine) so the
 *     web UI works without the Rust binary.
 *   - A `rustEval` stub that shells out to the Rust CLI when available.
 *   - DOM rendering: display, keypad, RAD/DEG toggle, keyboard input.
 */

// ─── Expression Engine (mirror of Rust calc.rs) ─────────────────────────────

type Token =
  | { kind: "num"; value: number }
  | { kind: "const"; name: "pi" | "e" }
  | { kind: "func"; name: string }
  | { kind: "op"; op: "+" | "-" | "*" | "/" | "^" }
  | { kind: "neg" }
  | { kind: "fact" }
  | { kind: "lparen" }
  | { kind: "rparen" };

type AngleMode = "rad" | "deg";

class CalcError extends Error {}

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
      while (i < input.length && /[a-zA-Z0-9]/.test(input[i])) i++;
      const word = input.slice(start, i).toLowerCase();
      if (word === "pi" || word === "e") {
        tokens.push({ kind: "const", name: word });
      } else if (
        ["sin", "cos", "tan", "asin", "acos", "atan", "sqrt", "ln", "log", "exp", "abs"].includes(word)
      ) {
        tokens.push({ kind: "func", name: word });
      } else {
        throw new CalcError(`unknown name \`${word}\``);
      }
    } else {
      throw new CalcError(`unexpected character \`${c}\``);
    }
  }
  return tokens;
}

function precedence(t: Token, pos: number, unary: Set<number>): number {
  if (t.kind === "neg") return 3;
  if (t.kind === "op" && (t.op === "+" || t.op === "-")) {
    return unary.has(pos) ? 3 : 1;
  }
  if (t.kind === "op" && (t.op === "*" || t.op === "/")) return 2;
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

    // Unary minus detection: push a neg token onto the stack.
    if (token.kind === "op" && token.op === "-" && expectValue) {
      stack.push({ token: { kind: "neg" }, pos });
      unary.add(pos);
      continue;
    }

    switch (token.kind) {
      case "num":
      case "const":
        if (!expectValue) throw new CalcError("unexpected number");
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
        // Only produced by toRpn, never tokenized.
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

function factorial(n: number): number {
  if (n < 0 || n !== Math.floor(n)) {
    throw new CalcError("factorial needs a non-negative integer");
  }
  if (n > 170) throw new CalcError("factorial too large (max 170!)");
  let result = 1;
  for (let i = 2; i <= n; i++) result *= i;
  return result;
}

function applyFunction(name: string, x: number, mode: AngleMode): number {
  const toRad = (v: number) => (mode === "deg" ? (v * Math.PI) / 180 : v);
  const fromRad = (v: number) => (mode === "deg" ? (v * 180) / Math.PI : v);

  switch (name) {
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
    case "sqrt":
      if (x < 0) throw new CalcError("sqrt of negative number");
      return Math.sqrt(x);
    case "ln":
      if (x <= 0) throw new CalcError("ln domain is (0, ∞)");
      return Math.log(x);
    case "log":
      if (x <= 0) throw new CalcError("log domain is (0, ∞)");
      return Math.log10(x);
    case "exp":
      return Math.exp(x);
    case "abs":
      return Math.abs(x);
    default:
      throw new CalcError(`unknown function \`${name}\``);
  }
}

function evalRpn(rpn: Token[], mode: AngleMode): number {
  const stack: number[] = [];

  for (const token of rpn) {
    switch (token.kind) {
      case "num":
        stack.push(token.value);
        break;
      case "const":
        stack.push(token.name === "pi" ? Math.PI : Math.E);
        break;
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
        const a = stack.pop();
        if (a === undefined) throw new CalcError("missing operand");
        stack.push(applyFunction(token.name, a, mode));
        break;
      }
      default:
        throw new CalcError("stray token");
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

function evaluate(input: string, mode: AngleMode): number {
  const tokens = tokenize(input);
  const rpn = toRpn(tokens);
  return evalRpn(rpn, mode);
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
    const value = evaluate(state.expr, state.angleMode);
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
        // Allow direct typing of digits, operators, and function names.
        if (/^[0-9+\-*/^().!a-zA-Z]$/.test(e.key)) {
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
  formatResult,
  CalcError,
};

// Auto-init if running in a browser with a #calc container.
if (typeof document !== "undefined") {
  const container = document.getElementById("calc");
  if (container) {
    createCalculator(container);
  }
}
