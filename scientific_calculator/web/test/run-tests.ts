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
  formatResult,
  tokenize,
  toRpn,
  evalRpn,
  CalcError,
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
  assertThrows(() => evaluate("1 2", "rad"), "two numbers without operator");
}
{
  assertThrows(() => tokenize("foo(1)"), "unknown name");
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
  assertClose(evaluate("1+2", "rad"), 3);
  assertClose(evaluate("10-4", "rad"), 6);
  assertClose(evaluate("3*4", "rad"), 12);
  assertClose(evaluate("10/4", "rad"), 2.5);
}
{
  assertClose(evaluate("2+3*4", "rad"), 14);
  assertClose(evaluate("(2+3)*4", "rad"), 20);
  assertClose(evaluate("2^3^2", "rad"), 512, 1e-9);
  assertClose(evaluate("(2^3)^2", "rad"), 64, 1e-9);
}
{
  assertClose(evaluate("-5+3", "rad"), -2);
  assertClose(evaluate("2*-3", "rad"), -6);
  assertClose(evaluate("-2^2", "rad"), -4);
}
{
  assertClose(evaluate("sin(0)", "rad"), 0);
  assertClose(evaluate("cos(0)", "rad"), 1);
  assertClose(evaluate("sin(pi/2)", "rad"), 1);
}
{
  assertClose(evaluate("sin(30)", "deg"), 0.5);
  assertClose(evaluate("cos(60)", "deg"), 0.5);
}
{
  assertClose(evaluate("pi", "rad"), Math.PI);
  assertClose(evaluate("e", "rad"), Math.E);
}
{
  assertClose(evaluate("5!", "rad"), 120);
  assertClose(evaluate("0!", "rad"), 1);
  assertThrows(() => evaluate("3.5!", "rad"), "factorial of non-integer");
}
{
  assertClose(evaluate("sqrt(16)", "rad"), 4);
  assertClose(evaluate("ln(e)", "rad"), 1);
  assertClose(evaluate("log(1000)", "rad"), 3);
  assertClose(evaluate("abs(-5)", "rad"), 5);
  assertClose(evaluate("exp(0)", "rad"), 1);
}
{
  assertThrows(() => evaluate("1/", "rad"), "trailing operator");
  assertThrows(() => evaluate("1/0", "rad"), "division by zero");
  assertThrows(() => evaluate("sqrt(-1)", "rad"), "sqrt of negative");
  assertThrows(() => evaluate("foo(1)", "rad"), "unknown function");
  assertThrows(() => evaluate("(1+2", "rad"), "unmatched paren");
  assertThrows(() => evaluate("1 2", "rad"), "two numbers");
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
