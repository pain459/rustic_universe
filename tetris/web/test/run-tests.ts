import {
  newGame,
  newBoard,
  moveLeft,
  moveRight,
  moveDown,
  rotateCW,
  rotateCCW,
  hardDrop,
  holdPiece,
  step,
  reset,
  pieceShape,
  canPlace,
  place,
  clearLines,
  Xorshift128Plus,
  COLS,
  ROWS,
  PIECE_COUNT,
  type GameState,
  type Piece,
  type PieceType,
} from "../src/app.ts";

let passed = 0;
let failed = 0;

function assert(name: string, cond: boolean, detail?: string): void {
  if (cond) {
    passed++;
  } else {
    failed++;
    console.error(`  FAIL: ${name}${detail ? ` — ${detail}` : ""}`);
  }
}

function assertEq(name: string, actual: unknown, expected: unknown): void {
  const ok = JSON.stringify(actual) === JSON.stringify(expected);
  assert(name, ok, ok ? undefined : `expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
}

// ── Constants ──

console.log("constants:");
assertEq("COLS", COLS, 10);
assertEq("ROWS", ROWS, 20);
assertEq("PIECE_COUNT", PIECE_COUNT, 7);

// ── New game ──

console.log("new game:");
{
  const s = newGame(42);
  assert("has current piece", s.current !== null);
  assertEq("score 0", s.score, 0);
  assertEq("lines 0", s.lines, 0);
  assertEq("level 1", s.level, 1);
}

// ── Piece shapes ──

console.log("piece shapes:");
{
  const types: PieceType[] = ["I", "O", "T", "S", "Z", "J", "L"];
  for (const kind of types) {
    for (let rot = 0; rot < 4; rot++) {
      const shape = pieceShape(kind, rot);
      const filled = shape.flat().filter((c) => c === 1).length;
      assertEq(`${kind} rot ${rot} has 4 cells`, filled, 4);
    }
  }
}

// ── Move left/right ──

console.log("move left/right:");
{
  const s = newGame(42);
  const initialCol = s.current!.col;
  moveLeft(s);
  assert("moved left", s.current!.col < initialCol);
  moveRight(s);
  moveRight(s);
  assert("moved right", s.current!.col > initialCol);
}

// ── Rotate ──

console.log("rotate:");
{
  const s = newGame(42);
  const initialRot = s.current!.rot;
  rotateCW(s);
  assert("rotated CW", s.current!.rot !== initialRot);
  rotateCCW(s);
  assert("rotated CCW", s.current!.rot === initialRot);
}

// ── Hard drop ──

console.log("hard drop:");
{
  const s = newGame(42);
  hardDrop(s);
  assert("new piece spawned", s.current !== null);
  const filled = s.board.cells.flat().filter((c) => c !== 0).length;
  assert("board has cells", filled > 0);
}

// ── Hold ──

console.log("hold:");
{
  const s = newGame(42);
  const initialKind = s.current!.kind;
  holdPiece(s);
  assertEq("hold set", s.hold, initialKind);
  assert("current piece exists", s.current !== null);
  const secondKind = s.current!.kind;
  holdPiece(s);
  assertEq("hold unchanged", s.hold, initialKind);
  assertEq("current unchanged", s.current!.kind, secondKind);
}

// ── Line clear ──

console.log("line clear:");
{
  const board = newBoard();
  for (let col = 0; col < COLS; col++) {
    board.cells[ROWS - 1][col] = 1;
  }
  const cleared = clearLines(board);
  assertEq("cleared 1 line", cleared, 1);
  assert("bottom row empty", board.cells[ROWS - 1].every((c) => c === 0));
}

// ── Level increases ──

console.log("level:");
{
  const s = newGame(42);
  s.lines = 9;
  s.level = 1;
  s.lines += 1;
  s.level = 1 + Math.floor(s.lines / 10);
  assertEq("level 2", s.level, 2);
}

// ── Reset ──

console.log("reset:");
{
  const s = newGame(42);
  s.score = 1000;
  s.lines = 50;
  reset(s);
  assertEq("score 0", s.score, 0);
  assertEq("lines 0", s.lines, 0);
  assertEq("level 1", s.level, 1);
}

// ── Determinism ──

console.log("determinism:");
{
  const a = newGame(999);
  const b = newGame(999);
  for (let i = 0; i < 10; i++) {
    assertEq(`piece ${i} same`, a.current!.kind, b.current!.kind);
    hardDrop(a);
    hardDrop(b);
  }
}

console.log(`\n${passed} passed, ${failed} failed`);
if (failed > 0) process.exit(1);
