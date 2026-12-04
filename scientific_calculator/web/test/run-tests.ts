/**
 * Test suite for the TypeScript calculator engine and UI state.
 * Run: `npm test` (uses Node's built-in TS support via --experimental-strip-types)
 */

import {
  append,
  backspace,
  clear,
  evaluateExpr,
  evaluate,
  evaluateSimple,
  formatResult,
  tokenize,
  toRpn,
  evalRpn,
  CalcError,
  EvalContext,
  CONSTANTS,
  type CalculatorState,
} from "../src/calculator.ts";

let passed = 0;
let failed = 0;

function assert(cond: boolean, msg: string) {
  if (cond) {
    passed++;
  } else {
    failed++;
    console.error(`  FAIL: ${msg}`);
  }
}

function assertClose(a: number, b: number, tol = 1e-12) {
  assert(Math.abs(a - b) < tol, `expected ${b}, got ${a} (tol=${tol})`);
}

function assertEq(a: unknown, b: unknown, msg = "") {
  assert(a === b, `${msg || "equality"}: expected ${JSON.stringify(b)}, got ${JSON.stringify(a)}`);
}

function assertThrows(fn: () => void, msg?: string) {
  try {
    fn();
    failed++;
    console.error(`  FAIL: expected throw — ${msg ?? ""}`);
  } catch {
    passed++;
  }
}

function newCalc(): CalculatorState {
  return { expr: "", lastResult: null, angleMode: "rad", freshEntry: false };
}

function typeExpr(state: CalculatorState, expr: string) {
  for (const c of expr) {
    append(state, c);
  }
}

/** Convenience: evaluate with a plain angle mode. */
function ev(expr: string, mode: "rad" | "deg" = "rad"): number {
  return evaluateSimple(expr, mode);
}

// ─── Engine: tokenize ────────────────────────────────────────────────────────

console.log("tokenize:");
{
  const tokens = tokenize("1+2");
  assert(tokens.length === 3, `expected 3 tokens, got ${tokens.length}`);
  assertEq(tokens[0].kind, "num");
  assertEq(tokens[1].kind, "op");
  assertEq(tokens[2].kind, "num");
}
{
  const tokens = tokenize("sin(30)");
  assert(tokens.length === 4, `expected 4 tokens, got ${tokens.length}`);
  assertEq(tokens[0].kind, "func");
  assertEq(tokens[1].kind, "lparen");
  assertEq(tokens[2].kind, "num");
  assertEq(tokens[3].kind, "rparen");
}
{
  const tokens = tokenize("pi");
  assertEq(tokens[0].kind, "const");
}
{
  const tokens = tokenize("10 mod 3");
  assert(tokens.length === 3, `expected 3 tokens, got ${tokens.length}`);
  assertEq(tokens[1].kind, "op");
  assertEq((tokens[1] as { op: string }).op, "mod");
}
{
  const tokens = tokenize("min(3, 7)");
  assert(tokens.length === 6, `expected 6 tokens, got ${tokens.length}`);
  assertEq(tokens[3].kind, "comma");
}
{
  assertThrows(() => evaluateSimple("1 2", "rad"), "two numbers without operator");
}
{
  const tokens = tokenize("x");
  assertEq(tokens[0].kind, "var");
}

// ─── Engine: toRpn ──────────────────────────────────────────────────────────

console.log("toRpn:");
{
  const rpn = toRpn(tokenize("1+2"));
  assert(rpn.length === 3, `expected 3 rpn tokens, got ${rpn.length}`);
}
{
  // -5+3 → [5, neg, 3, +]
  const rpn = toRpn(tokenize("-5+3"));
  assertEq(rpn[0].kind, "num");
  assertEq(rpn[1].kind, "neg");
  assertEq(rpn[2].kind, "num");
  assertEq(rpn[3].kind, "op");
}
{
  // 2^3^2 (right-assoc) → [2, 3, 2, ^, ^]
  const rpn = toRpn(tokenize("2^3^2"));
  assertEq(rpn[0].kind, "num");
  assertEq(rpn[1].kind, "num");
  assertEq(rpn[2].kind, "num");
  assertEq(rpn[3].kind, "op");
  assertEq(rpn[4].kind, "op");
}

// ─── Engine: evaluate ───────────────────────────────────────────────────────

console.log("evaluate:");
{
  assertClose(ev("1+2"), 3);
  assertClose(ev("10-4"), 6);
  assertClose(ev("3*4"), 12);
  assertClose(ev("10/4"), 2.5);
}
{
  assertClose(ev("2+3*4"), 14);
  assertClose(ev("(2+3)*4"), 20);
  assertClose(ev("2^3^2"), 512, 1e-9);
  assertClose(ev("(2^3)^2"), 64, 1e-9);
}
{
  assertClose(ev("-5+3"), -2);
  assertClose(ev("2*-3"), -6);
  assertClose(ev("-2^2"), -4);
}

// ─── Modulo ─────────────────────────────────────────────────────────────────

console.log("modulo:");
{
  assertClose(ev("10 mod 3"), 1);
  assertClose(ev("7 mod 2"), 1);
  assertClose(ev("-7 mod 3"), -1);
  assertThrows(() => ev("5 mod 0"), "modulo by zero");
}

// ─── Trig ───────────────────────────────────────────────────────────────────

console.log("trig:");
{
  assertClose(ev("sin(0)"), 0);
  assertClose(ev("cos(0)"), 1);
  assertClose(ev("sin(pi/2)"), 1);
}
{
  assertClose(ev("sin(30)", "deg"), 0.5);
  assertClose(ev("cos(60)", "deg"), 0.5);
}

// ─── Constants ──────────────────────────────────────────────────────────────

console.log("constants:");
{
  assertClose(ev("pi"), Math.PI);
  assertClose(ev("e"), Math.E);
  assertClose(ev("c"), 299_792_458.0, 1e-6);
  assertClose(ev("g"), 9.806_65);
  assertClose(ev("NA"), 6.022_140_76e23, 1e10);
}

// ─── Factorial ──────────────────────────────────────────────────────────────

console.log("factorial:");
{
  assertClose(ev("5!"), 120);
  assertClose(ev("0!"), 1);
  assertThrows(() => ev("3.5!"), "factorial of non-integer");
}

// ─── Single-arg functions ───────────────────────────────────────────────────

console.log("single-arg functions:");
{
  assertClose(ev("sqrt(16)"), 4);
  assertClose(ev("cbrt(27)"), 3);
  assertClose(ev("cbrt(-8)"), -2);
  assertClose(ev("ln(e)"), 1);
  assertClose(ev("log(1000)"), 3);
  assertClose(ev("log2(8)"), 3);
  assertClose(ev("log10(1000)"), 3);
  assertClose(ev("abs(-5)"), 5);
  assertClose(ev("exp(0)"), 1);
  assertClose(ev("floor(3.7)"), 3);
  assertClose(ev("ceil(3.2)"), 4);
  assertClose(ev("round(3.5)"), 4);
  assertClose(ev("sign(-5)"), -1);
  assertClose(ev("sign(0)"), 0);
}

// ─── Angle conversion ───────────────────────────────────────────────────────

console.log("angle conversion:");
{
  assertClose(ev("deg(pi)"), 180);
  assertClose(ev("rad(180)"), Math.PI);
}

// ─── Two-arg functions ──────────────────────────────────────────────────────

console.log("two-arg functions:");
{
  assertClose(ev("min(3, 7)"), 3);
  assertClose(ev("max(3, 7)"), 7);
  assertClose(ev("hypot(3, 4)"), 5);
  assertClose(ev("gcd(12, 8)"), 4);
  assertClose(ev("lcm(4, 6)"), 12);
  assertClose(ev("logb(8, 2)"), 3);
  assertClose(ev("logb(100, 10)"), 2);
  assertClose(ev("ncr(5, 2)"), 10);
  assertClose(ev("npr(5, 2)"), 20);
}

// ─── atan2 ──────────────────────────────────────────────────────────────────

console.log("atan2:");
{
  assertClose(ev("atan2(1, 1)"), Math.PI / 4);
  assertClose(ev("atan2(0, -1)"), Math.PI);
}

// ─── Errors ─────────────────────────────────────────────────────────────────

console.log("errors:");
{
  assertThrows(() => ev("1/"), "trailing operator");
  assertThrows(() => ev("1/0"), "division by zero");
  assertThrows(() => ev("sqrt(-1)"), "sqrt of negative");
  assertThrows(() => ev("foo(1)"), "unknown function");
  assertThrows(() => ev("(1+2"), "unmatched paren");
  assertThrows(() => ev("1 2"), "two numbers");
}

// ─── Engine: formatResult ───────────────────────────────────────────────────

console.log("formatResult:");
{
  assertEq(formatResult(3.0), "3");
  assertEq(formatResult(2.5), "2.5");
  assertEq(formatResult(1e20), "1e+20");
  assertEq(formatResult(NaN), "NaN");
  assertEq(formatResult(Infinity), "∞");
  assertEq(formatResult(-Infinity), "-∞");
}

// ─── Lambda functions & numeric methods ─────────────────────────────────────

console.log("lambda functions:");
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "x^2 - 4");
  assertClose(ctx.evalLambda("f", 3.0), 5);
  assertClose(ctx.evalLambda("f", 2.0), 0);
}

console.log("solve:");
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "x^2 - 4");
  const root = ctx.solve("f", 3.0);
  assertClose(root, 2.0, 1e-8);
}
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "x^2 - 4");
  const root = ctx.solve("f", -3.0);
  assertClose(root, -2.0, 1e-8);
}
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "x^3 - x - 2");
  const root = ctx.solve("f", 2.0);
  assertClose(root, 1.52138, 1e-6);
}

console.log("integrate:");
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "x^2");
  const result = ctx.integrate("f", 0.0, 1.0);
  assertClose(result, 1.0 / 3.0, 1e-6);
}
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "sin(x)");
  const result = ctx.integrate("f", 0.0, Math.PI);
  assertClose(result, 2.0, 1e-6);
}

console.log("diff:");
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "x^2");
  const result = ctx.diff("f", 3.0);
  assertClose(result, 6.0, 1e-6);
}
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "sin(x)");
  const result = ctx.diff("f", 0.0);
  assertClose(result, 1.0, 1e-6);
}

console.log("sum:");
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "x");
  const result = ctx.sum("f", 1.0, 10.0);
  assertClose(result, 55.0);
}
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "x^2");
  const result = ctx.sum("f", 1.0, 3.0);
  assertClose(result, 14.0);
}
{
  const ctx = new EvalContext("rad");
  ctx.defineLambda("f", "x", "x");
  assertThrows(() => ctx.sum("f", 1.5, 3.0), "non-integer bounds");
}

// ─── UI State: append ───────────────────────────────────────────────────────

console.log("append:");
{
  const s = newCalc();
  append(s, "1");
  append(s, "+");
  append(s, "2");
  assertEq(s.expr, "1+2");
}
{
  const s = newCalc();
  append(s, "5");
  evaluateExpr(s);
  assert(s.lastResult !== null, "lastResult should be set after evaluate");
  append(s, "3");
  assertEq(s.lastResult, null, "append should clear lastResult");
}
{
  const s = newCalc();
  append(s, "9");
  evaluateExpr(s);
  assert(s.freshEntry, "freshEntry should be true after evaluate");
  append(s, "4");
  assertEq(s.expr, "4", "fresh entry should replace display");
  assert(!s.freshEntry, "freshEntry should be false after append");
}

// ─── UI State: backspace ────────────────────────────────────────────────────

console.log("backspace:");
{
  const s = newCalc();
  typeExpr(s, "123");
  backspace(s);
  assertEq(s.expr, "12");
}
{
  const s = newCalc();
  backspace(s);
  assertEq(s.expr, "");
}
{
  const s = newCalc();
  append(s, "5");
  evaluateExpr(s);
  assert(s.lastResult !== null);
  backspace(s);
  assertEq(s.lastResult, null);
}

// ─── UI State: clear ────────────────────────────────────────────────────────

console.log("clear:");
{
  const s = newCalc();
  typeExpr(s, "12+34");
  evaluateExpr(s);
  clear(s);
  assertEq(s.expr, "");
  assertEq(s.lastResult, null);
  assert(!s.freshEntry);
}

// ─── UI State: evaluateExpr ─────────────────────────────────────────────────

console.log("evaluateExpr:");
{
  const s = newCalc();
  typeExpr(s, "12+34");
  evaluateExpr(s);
  assertEq(s.expr, "46");
  assertEq(s.lastResult, "46");
  assert(s.freshEntry);
}
{
  const s = newCalc();
  evaluateExpr(s);
  assertEq(s.expr, "");
  assertEq(s.lastResult, null);
  assert(!s.freshEntry);
}
{
  const s = newCalc();
  append(s, "   ");
  evaluateExpr(s);
  assertEq(s.lastResult, null, "whitespace-only should be no-op");
}
{
  const s = newCalc();
  typeExpr(s, "1+/");
  evaluateExpr(s);
  assert(s.lastResult?.startsWith("Error:") === true, "parse error message");
  assert(s.freshEntry);
}
{
  const s = newCalc();
  typeExpr(s, "1/0");
  evaluateExpr(s);
  assert(s.lastResult?.includes("division by zero") === true, "domain error message");
}
{
  const s = newCalc();
  s.angleMode = "deg";
  typeExpr(s, "sin(30)");
  evaluateExpr(s);
  assertEq(s.expr, "0.5");
}
{
  const s = newCalc();
  assertEq(s.angleMode, "rad", "default should be rad");
  typeExpr(s, "sin(0)");
  evaluateExpr(s);
  assertEq(s.expr, "0");
}

// ─── Workflows ──────────────────────────────────────────────────────────────

console.log("workflows:");
{
  const s = newCalc();
  typeExpr(s, "2+3");
  evaluateExpr(s);
  assertEq(s.expr, "5");
  append(s, "*");
  assertEq(s.expr, "*", "fresh entry clears before appending");
  append(s, "2");
  assertEq(s.expr, "*2");
}
{
  const s = newCalc();
  typeExpr(s, "1/0");
  evaluateExpr(s);
  assert(s.lastResult?.includes("Error") === true);
  clear(s);
  assertEq(s.expr, "");
  assertEq(s.lastResult, null);
  typeExpr(s, "6*7");
  evaluateExpr(s);
  assertEq(s.expr, "42");
}
{
  const s = newCalc();
  typeExpr(s, "12+");
  backspace(s);
  assertEq(s.expr, "12");
  append(s, "*3");
  evaluateExpr(s);
  assertEq(s.expr, "36");
}

// ─── Summary ────────────────────────────────────────────────────────────────

console.log(`\n${passed} passed, ${failed} failed`);
if (failed > 0) process.exit(1);
