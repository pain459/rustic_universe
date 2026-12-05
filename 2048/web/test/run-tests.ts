import {
  newGame,
  reset,
  move,
  hasTile,
  hasMoves,
  emptyCount,
  slideLine,
  Xorshift128Plus,
  GRID,
  WIN_VALUE,
  type Direction,
  type GameState,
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

function stateWithBoard(board: number[][]): GameState {
  const state = newGame(1234);
  state.board = board;
  state.score = 0;
  state.won = false;
  state.game_over = false;
  return state;
}

function filledCells(state: GameState): number {
  return state.board.flat().filter((v) => v !== 0).length;
}

function fullBoard(): number[][] {
  return [
    [2, 4, 2, 4],
    [4, 2, 4, 2],
    [2, 4, 2, 4],
    [4, 2, 4, 2],
  ];
}

// ── Constants ──

console.log("constants:");
assertEq("GRID", GRID, 4);
assertEq("WIN_VALUE", WIN_VALUE, 2048);

// ── New game ──

console.log("new game:");
{
  const s = newGame(42);
  assertEq("two tiles", filledCells(s), 2);
  assertEq("score 0", s.score, 0);
  assertEq("won false", s.won, false);
  assertEq("game_over false", s.game_over, false);
  const tiles = s.board.flat().filter((v) => v !== 0);
  assert("tiles are 2 or 4", tiles.every((v) => v === 2 || v === 4));
}

// ── slideLine ──

console.log("slideLine:");
{
  const { line, points } = slideLine([2, 2, 4, 0]);
  assertEq("line", line, [4, 4, 0, 0]);
  assertEq("points", points, 4);

  const three = slideLine([2, 2, 2, 0]);
  assertEq("line", three.line, [4, 2, 0, 0]);
  assertEq("points", three.points, 4);

  const empty = slideLine([0, 0, 0, 0]);
  assertEq("line", empty.line, [0, 0, 0, 0]);
  assertEq("points", empty.points, 0);
}

// ── Moves ──

console.log("move left:");
{
  const s = stateWithBoard([
    [2, 2, 4, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
  ]);
  const moved = move(s, "left");
  assert("move happened", moved);
  assertEq("cell 0", s.board[0][0], 4);
  assertEq("cell 1", s.board[0][1], 4);
  assertEq("score 4", s.score, 4);
}

console.log("move right:");
{
  const s = stateWithBoard([
    [0, 0, 2, 2],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
  ]);
  move(s, "right");
  assertEq("cell 3", s.board[0][3], 4);
  assertEq("score 4", s.score, 4);
}

console.log("move up:");
{
  const s = stateWithBoard([
    [2, 0, 0, 0],
    [2, 0, 0, 0],
    [4, 0, 0, 0],
    [0, 0, 0, 0],
  ]);
  move(s, "up");
  assertEq("cell 0", s.board[0][0], 4);
  assertEq("cell 1", s.board[1][0], 4);
  assertEq("score 4", s.score, 4);
}

console.log("move down:");
{
  const s = stateWithBoard([
    [2, 0, 0, 0],
    [2, 0, 0, 0],
    [4, 0, 0, 0],
    [0, 0, 0, 0],
  ]);
  move(s, "down");
  assertEq("cell 3", s.board[3][0], 4);
  assertEq("cell 2", s.board[2][0], 4);
  assertEq("score 4", s.score, 4);
}

// ── No-move ──

console.log("no move:");
{
  const s = stateWithBoard(fullBoard());
  const filledBefore = filledCells(s);
  const moved = move(s, "left");
  assertEq("returned false", moved, false);
  assertEq("no new tile spawned", filledCells(s), filledBefore);
}

console.log("game over detection:");
{
  const s = stateWithBoard(fullBoard());
  assertEq("hasMoves false", hasMoves(s), false);
}

// ── Win ──

console.log("win:");
{
  const s = stateWithBoard([
    [1024, 1024, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
  ]);
  move(s, "left");
  assertEq("won true", s.won, true);
  assert("has 2048 tile", hasTile(s, 2048));
}

// ── Reset ──

console.log("reset:");
{
  const s = stateWithBoard([
    [2, 4, 8, 16],
    [32, 64, 128, 256],
    [512, 1024, 2048, 4096],
    [8192, 0, 0, 0],
  ]);
  s.score = 12345;
  s.won = true;
  reset(s);
  assertEq("two tiles", filledCells(s), 2);
  assertEq("score 0", s.score, 0);
  assertEq("won false", s.won, false);
  assertEq("game_over false", s.game_over, false);
}

// ── Spawn ──

console.log("spawn:");
{
  // Merged pair becomes one tile, and one new tile is spawned: net cell count unchanged.
  const s = stateWithBoard([
    [2, 2, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
  ]);
  const filledBefore = filledCells(s);
  move(s, "left");
  assertEq("merge + spawn = same cell count", filledCells(s), filledBefore);
  assertEq("spawned a new 2 or 4 tile", s.board.flat().filter((v) => v !== 0 && v !== 4).length, 1);
}

// ── Score accumulation ──

console.log("score:");
{
  const s = stateWithBoard([
    [2, 2, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
  ]);
  move(s, "left");
  assertEq("score 4", s.score, 4);
  move(s, "left");
  assert("score >= 4", s.score >= 4);
}

// ── emptyCount ──

console.log("emptyCount:");
{
  const s = stateWithBoard([
    [2, 2, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
  ]);
  assertEq("14 empty", emptyCount(s), 14);
}

// ── Determinism ──

console.log("determinism:");
{
  const a = newGame(999);
  const b = newGame(999);
  assertEq("same initial board", a.board, b.board);
  for (let i = 0; i < 10; i++) {
    move(a, "up");
    move(b, "up");
  }
  assertEq("same board after moves", a.board, b.board);
  assertEq("same score", a.score, b.score);
}

// ── PRNG ──

console.log("prng:");
{
  const a = new Xorshift128Plus(42);
  const b = new Xorshift128Plus(42);
  let same = true;
  for (let i = 0; i < 100; i++) {
    if (a.nextF64() !== b.nextF64()) {
      same = false;
      break;
    }
  }
  assertEq("same sequence per seed", same, true);

  const c = new Xorshift128Plus(7);
  let inRange = true;
  for (let i = 0; i < 1000; i++) {
    const v = c.nextF64();
    if (v < 0 || v >= 1) {
      inRange = false;
      break;
    }
  }
  assertEq("nextF64 in [0, 1)", inRange, true);
}

// ── hasMoves ──

console.log("hasMoves:");
{
  const s = stateWithBoard([
    [2, 4, 2, 4],
    [4, 2, 4, 2],
    [2, 4, 2, 4],
    [4, 2, 4, 0],
  ]);
  assertEq("empty cell => moves", hasMoves(s), true);

  const s2 = stateWithBoard([
    [2, 4, 2, 4],
    [4, 2, 4, 2],
    [2, 4, 2, 4],
    [4, 2, 4, 2],
  ]);
  assertEq("full alternating => no moves", hasMoves(s2), false);
}

// ── move on game-over state does nothing ──

console.log("game over guard:");
{
  const s = stateWithBoard(fullBoard());
  s.game_over = true;
  const filled = filledCells(s);
  const moved = move(s, "left");
  assertEq("returns false", moved, false);
  assertEq("board unchanged", filledCells(s), filled);
}

console.log(`\n${passed} passed, ${failed} failed`);
if (failed > 0) process.exit(1);
