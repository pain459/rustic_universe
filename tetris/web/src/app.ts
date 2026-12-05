// ─── Tetris Engine (TypeScript mirror of Rust) ───────────────────────────────
// Mirrors the Rust engine in src/lib.rs. Same constants, same PRNG, same logic.

// ─── Constants ───────────────────────────────────────────────────────────────

export const COLS = 10;
export const ROWS = 20;
export const PIECE_COUNT = 7;

// ─── Types ───────────────────────────────────────────────────────────────────

export type PieceType = "I" | "O" | "T" | "S" | "Z" | "J" | "L";
export type Rotation = number;

export interface Piece {
  kind: PieceType;
  rot: Rotation;
  row: number;
  col: number;
}

export interface Board {
  cells: number[][];
}

export interface GameState {
  board: Board;
  current: Piece | null;
  hold: PieceType | null;
  hold_used: boolean;
  next: PieceType;
  score: number;
  lines: number;
  level: number;
  gravity_acc: number;
  lock_acc: number;
  rng: Xorshift128Plus;
}

// ─── PRNG (xorshift128+) ─────────────────────────────────────────────────────

export class Xorshift128Plus {
  private s0: number;
  private s1: number;

  constructor(seed?: number) {
    const now = Math.floor(Date.now());
    const pid = Math.floor(Math.random() * 0x7fffffff);
    let s0 = (now * 0x9e3779b9) >>> 0;
    let s1 = (pid * 0x85ebca6b + 0x16021ff6) >>> 0;
    if (seed !== undefined) {
      s0 = (seed >>> 0) || 0xdeadbeef;
      s1 = ((seed * 0x85ebca6b) >>> 0) || 0xcafebabe;
    }
    if (s0 === 0) s0 = 0xdeadbeef;
    if (s1 === 0) s1 = 0xcafebabe;
    this.s0 = s0;
    this.s1 = s1;
    for (let i = 0; i < 16; i++) this.nextU32();
  }

  private nextU32(): number {
    let x = this.s0;
    let y = this.s1;
    this.s0 = y;
    y ^= (y << 23) >>> 0;
    y ^= y >>> 17;
    y ^= x ^ (x >>> 26);
    this.s1 = y >>> 0;
    return (this.s0 + this.s1) >>> 0;
  }

  nextF64(): number {
    const hi = this.nextU32();
    const lo = this.nextU32();
    return (hi * 0x100000 + (lo >>> 11)) / 0x10000000000000;
  }
}

// ─── Piece shapes ────────────────────────────────────────────────────────────

export function pieceShape(kind: PieceType, rot: Rotation): number[][] {
  const r = rot % 4;
  const shapes: Record<PieceType, number[][][]> = {
    I: [
      [[0,0,0,0],[1,1,1,1],[0,0,0,0],[0,0,0,0]],
      [[0,0,1,0],[0,0,1,0],[0,0,1,0],[0,0,1,0]],
      [[0,0,0,0],[0,0,0,0],[1,1,1,1],[0,0,0,0]],
      [[0,1,0,0],[0,1,0,0],[0,1,0,0],[0,1,0,0]],
    ],
    O: [
      [[0,1,1,0],[0,1,1,0],[0,0,0,0],[0,0,0,0]],
      [[0,1,1,0],[0,1,1,0],[0,0,0,0],[0,0,0,0]],
      [[0,1,1,0],[0,1,1,0],[0,0,0,0],[0,0,0,0]],
      [[0,1,1,0],[0,1,1,0],[0,0,0,0],[0,0,0,0]],
    ],
    T: [
      [[0,1,0,0],[1,1,1,0],[0,0,0,0],[0,0,0,0]],
      [[0,1,0,0],[0,1,1,0],[0,1,0,0],[0,0,0,0]],
      [[0,0,0,0],[1,1,1,0],[0,1,0,0],[0,0,0,0]],
      [[0,1,0,0],[1,1,0,0],[0,1,0,0],[0,0,0,0]],
    ],
    S: [
      [[0,1,1,0],[1,1,0,0],[0,0,0,0],[0,0,0,0]],
      [[0,1,0,0],[0,1,1,0],[0,0,1,0],[0,0,0,0]],
      [[0,0,0,0],[0,1,1,0],[1,1,0,0],[0,0,0,0]],
      [[1,0,0,0],[1,1,0,0],[0,1,0,0],[0,0,0,0]],
    ],
    Z: [
      [[1,1,0,0],[0,1,1,0],[0,0,0,0],[0,0,0,0]],
      [[0,0,1,0],[0,1,1,0],[0,1,0,0],[0,0,0,0]],
      [[0,0,0,0],[0,1,1,0],[1,1,0,0],[0,0,0,0]],
      [[0,1,0,0],[1,1,0,0],[1,0,0,0],[0,0,0,0]],
    ],
    J: [
      [[1,0,0,0],[1,1,1,0],[0,0,0,0],[0,0,0,0]],
      [[0,1,1,0],[0,1,0,0],[0,1,0,0],[0,0,0,0]],
      [[0,0,0,0],[1,1,1,0],[0,0,1,0],[0,0,0,0]],
      [[0,1,0,0],[0,1,0,0],[1,1,0,0],[0,0,0,0]],
    ],
    L: [
      [[0,0,1,0],[1,1,1,0],[0,0,0,0],[0,0,0,0]],
      [[0,1,0,0],[0,1,0,0],[0,1,1,0],[0,0,0,0]],
      [[0,0,0,0],[1,1,1,0],[1,0,0,0],[0,0,0,0]],
      [[1,1,0,0],[0,1,0,0],[0,1,0,0],[0,0,0,0]],
    ],
  };
  return shapes[kind][r];
}

// ─── Game logic ──────────────────────────────────────────────────────────────

function pieceKindToIdx(kind: PieceType): number {
  const map: Record<PieceType, number> = { I: 1, O: 2, T: 3, S: 4, Z: 5, J: 6, L: 7 };
  return map[kind];
}

export function newBoard(): Board {
  return { cells: Array.from({ length: ROWS }, () => Array(COLS).fill(0)) };
}

export function inBounds(board: Board, row: number, col: number): boolean {
  return row >= 0 && row < ROWS && col >= 0 && col < COLS;
}

export function isEmpty(board: Board, row: number, col: number): boolean {
  if (!inBounds(board, row, col)) return false;
  return board.cells[row][col] === 0;
}

export function canPlace(board: Board, piece: Piece): boolean {
  const shape = pieceShape(piece.kind, piece.rot);
  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      if (shape[r][c] === 1) {
        const boardRow = piece.row + r;
        const boardCol = piece.col + c;
        if (!isEmpty(board, boardRow, boardCol)) return false;
      }
    }
  }
  return true;
}

export function place(board: Board, piece: Piece): void {
  const shape = pieceShape(piece.kind, piece.rot);
  const pieceIdx = pieceKindToIdx(piece.kind);
  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      if (shape[r][c] === 1) {
        const boardRow = piece.row + r;
        const boardCol = piece.col + c;
        if (inBounds(board, boardRow, boardCol)) {
          board.cells[boardRow][boardCol] = pieceIdx;
        }
      }
    }
  }
}

export function clearLines(board: Board): number {
  let cleared = 0;
  let writeRow = ROWS;
  for (let readRow = ROWS - 1; readRow >= 0; readRow--) {
    if (board.cells[readRow].every((c) => c !== 0)) {
      cleared++;
    } else {
      writeRow--;
      if (writeRow !== readRow) {
        board.cells[writeRow] = [...board.cells[readRow]];
      }
    }
  }
  for (let row = 0; row < writeRow; row++) {
    board.cells[row] = Array(COLS).fill(0);
  }
  return cleared;
}

export function newGame(seed?: number): GameState {
  const state: GameState = {
    board: newBoard(),
    current: null,
    hold: null,
    hold_used: false,
    next: "I",
    score: 0,
    lines: 0,
    level: 1,
    gravity_acc: 0,
    lock_acc: 0,
    rng: new Xorshift128Plus(seed),
  };
  spawnPiece(state);
  return state;
}

function spawnPiece(state: GameState): void {
  const kind = state.next;
  state.next = drawNextPiece(state);
  state.current = {
    kind,
    rot: 0,
    row: 0,
    col: Math.floor((COLS - 4) / 2),
  };
  state.hold_used = false;
  state.lock_acc = 0;
}

function drawNextPiece(state: GameState): PieceType {
  const idx = Math.floor(state.rng.nextF64() * PIECE_COUNT);
  const types: PieceType[] = ["I", "O", "T", "S", "Z", "J", "L"];
  return types[idx];
}

export function moveLeft(state: GameState): void {
  if (state.current) {
    const oldCol = state.current.col;
    state.current.col--;
    if (!canPlace(state.board, state.current)) {
      state.current.col = oldCol;
    }
  }
}

export function moveRight(state: GameState): void {
  if (state.current) {
    const oldCol = state.current.col;
    state.current.col++;
    if (!canPlace(state.board, state.current)) {
      state.current.col = oldCol;
    }
  }
}

export function moveDown(state: GameState): void {
  if (state.current) {
    const oldRow = state.current.row;
    state.current.row++;
    if (!canPlace(state.board, state.current)) {
      state.current.row = oldRow;
    }
  }
}

export function rotateCW(state: GameState): void {
  if (state.current) {
    const oldRot = state.current.rot;
    state.current.rot = (state.current.rot + 1) % 4;
    if (!canPlace(state.board, state.current)) {
      state.current.rot = oldRot;
    }
  }
}

export function rotateCCW(state: GameState): void {
  if (state.current) {
    const oldRot = state.current.rot;
    state.current.rot = (state.current.rot + 3) % 4;
    if (!canPlace(state.board, state.current)) {
      state.current.rot = oldRot;
    }
  }
}

export function hardDrop(state: GameState): void {
  if (state.current) {
    loop: for (;;) {
      const oldRow = state.current.row;
      state.current.row++;
      if (!canPlace(state.board, state.current)) {
        state.current.row = oldRow;
        break loop;
      }
    }
    lockPiece(state);
  }
}

export function holdPiece(state: GameState): void {
  if (state.hold_used) return;
  if (state.current) {
    const currentKind = state.current.kind;
    if (state.hold) {
      state.current = {
        kind: state.hold,
        rot: 0,
        row: 0,
        col: Math.floor((COLS - 4) / 2),
      };
      state.hold = currentKind;
    } else {
      state.hold = currentKind;
      spawnPiece(state);
    }
    state.hold_used = true;
  }
}

function lockPiece(state: GameState): void {
  if (state.current) {
    place(state.board, state.current);
    const cleared = clearLines(state.board);
    if (cleared > 0) {
      state.lines += cleared;
      state.score += lineScore(cleared) * state.level;
      state.level = 1 + Math.floor(state.lines / 10);
    }
    spawnPiece(state);
    if (state.current && !canPlace(state.board, state.current)) {
      state.current = null; // Game over.
    }
  }
}

function lineScore(lines: number): number {
  const scores = [0, 100, 300, 500, 800];
  return scores[lines] || 0;
}

export function step(state: GameState): void {
  if (!state.current) return;

  const gravityDelay = gravityDelayFn(state);
  state.gravity_acc++;
  if (state.gravity_acc >= gravityDelay) {
    state.gravity_acc = 0;
    moveDown(state);
  }

  if (state.current) {
    const testPiece = { ...state.current, row: state.current.row + 1 };
    if (canPlace(state.board, testPiece)) {
      state.lock_acc = 0;
    } else {
      state.lock_acc++;
      if (state.lock_acc >= 30) {
        lockPiece(state);
      }
    }
  }
}

function gravityDelayFn(state: GameState): number {
  const delay = 48 - (state.level - 1);
  return Math.max(1, delay);
}

export function reset(state: GameState): void {
  const rng = state.rng;
  const fresh = newGame();
  state.board = fresh.board;
  state.current = fresh.current;
  state.hold = fresh.hold;
  state.hold_used = fresh.hold_used;
  state.next = fresh.next;
  state.score = 0;
  state.lines = 0;
  state.level = 1;
  state.gravity_acc = 0;
  state.lock_acc = 0;
  state.rng = rng;
}

// ─── Canvas renderer ─────────────────────────────────────────────────────────

const CELL_SIZE = 24;
const COLORS: Record<PieceType, string> = {
  I: "#00f0f0",
  O: "#f0f000",
  T: "#a000f0",
  S: "#00f000",
  Z: "#f00000",
  J: "#0000f0",
  L: "#f0a000",
};

type Ctx2D = {
  fillRect(x: number, y: number, w: number, h: number): void;
  strokeRect(x: number, y: number, w: number, h: number): void;
  fillStyle: string;
  strokeStyle: string;
  lineWidth: number;
  font: string;
  fillText(text: string, x: number, y: number): void;
  textAlign: string;
};

export function render(ctx: Ctx2D, state: GameState): void {
  // Clear with dark background.
  ctx.fillStyle = "#0f0f23";
  ctx.fillRect(0, 0, COLS * CELL_SIZE, ROWS * CELL_SIZE);

  // Draw grid lines (subtle).
  ctx.strokeStyle = "#1a1a2e";
  ctx.lineWidth = 1;
  for (let row = 0; row <= ROWS; row++) {
    ctx.strokeRect(0, row * CELL_SIZE, COLS * CELL_SIZE, 0);
  }
  for (let col = 0; col <= COLS; col++) {
    ctx.strokeRect(col * CELL_SIZE, 0, 0, ROWS * CELL_SIZE);
  }

  // Board cells with 8-bit style (solid fill + border).
  for (let row = 0; row < ROWS; row++) {
    for (let col = 0; col < COLS; col++) {
      const cell = state.board.cells[row][col];
      if (cell !== 0) {
        const types: PieceType[] = ["I", "O", "T", "S", "Z", "J", "L"];
        const kind = types[cell - 1];
        drawRetroCell(ctx, col * CELL_SIZE, row * CELL_SIZE, COLORS[kind]);
      }
    }
  }

  // Current piece.
  if (state.current) {
    const shape = pieceShape(state.current.kind, state.current.rot);
    const color = COLORS[state.current.kind];
    for (let r = 0; r < 4; r++) {
      for (let c = 0; c < 4; c++) {
        if (shape[r][c] === 1) {
          const boardRow = state.current.row + r;
          const boardCol = state.current.col + c;
          if (inBounds(state.board, boardRow, boardCol)) {
            drawRetroCell(ctx, boardCol * CELL_SIZE, boardRow * CELL_SIZE, color);
          }
        }
      }
    }
  }
}

function drawRetroCell(ctx: Ctx2D, x: number, y: number, color: string): void {
  const inset = 2;
  // Main fill.
  ctx.fillStyle = color;
  ctx.fillRect(x + inset, y + inset, CELL_SIZE - inset * 2, CELL_SIZE - inset * 2);
  // Highlight (top-left).
  ctx.fillStyle = "rgba(255, 255, 255, 0.3)";
  ctx.fillRect(x + inset, y + inset, CELL_SIZE - inset * 2, 3);
  ctx.fillRect(x + inset, y + inset, 3, CELL_SIZE - inset * 2);
  // Shadow (bottom-right).
  ctx.fillStyle = "rgba(0, 0, 0, 0.3)";
  ctx.fillRect(x + inset, y + CELL_SIZE - inset - 3, CELL_SIZE - inset * 2, 3);
  ctx.fillRect(x + CELL_SIZE - inset - 3, y + inset, 3, CELL_SIZE - inset * 2);
}

// ─── UI wiring (browser only) ────────────────────────────────────────────────

function init(): void {
  const canvas = document.getElementById("game") as HTMLCanvasElement;
  const ctx = canvas.getContext("2d") as Ctx2D;
  if (!ctx) return;

  const scoreEl = document.getElementById("score") as HTMLSpanElement;
  const linesEl = document.getElementById("lines") as HTMLSpanElement;
  const levelEl = document.getElementById("level") as HTMLSpanElement;
  const overlay = document.getElementById("overlay") as HTMLDivElement;
  const overlayTitle = document.getElementById("overlay-title") as HTMLDivElement;
  const overlayMsg = document.getElementById("overlay-msg") as HTMLParagraphElement;

  let state = newGame();
  let paused = false;
  let started = false;
  let last = performance.now();

  function showOverlay(title: string, msg: string): void {
    overlayTitle.textContent = title;
    overlayMsg.textContent = msg;
    overlay.classList.remove("hidden");
  }
  function hideOverlay(): void {
    overlay.classList.add("hidden");
  }

  function onKey(e: KeyboardEvent): void {
    // Start game on any key if not started.
    if (!started) {
      started = true;
      hideOverlay();
      return;
    }

    if (e.code === "KeyP") {
      paused = !paused;
      if (paused) {
        showOverlay("Paused", "Press P to resume");
      } else {
        hideOverlay();
      }
      return;
    }
    if (paused) return;

    if (e.code === "ArrowLeft") moveLeft(state);
    else if (e.code === "ArrowRight") moveRight(state);
    else if (e.code === "ArrowDown") moveDown(state);
    else if (e.code === "ArrowUp") rotateCW(state);
    else if (e.code === "Space") {
      e.preventDefault();
      hardDrop(state);
    } else if (e.code === "KeyC") holdPiece(state);
    else if (e.code === "KeyR" && !state.current) {
      // Restart on R when game over.
      reset(state);
      started = true;
      hideOverlay();
    }
  }

  document.addEventListener("keydown", onKey);
  showOverlay("Tetris", "Press any key to start");

  function frame(now: number): void {
    const dt = Math.min((now - last) / 1000, 0.1);
    last = now;

    // Only step if game is started and not paused.
    if (started && !paused && state.current) {
      step(state);
    }

    render(ctx, state);
    scoreEl.textContent = String(state.score);
    linesEl.textContent = String(state.lines);
    levelEl.textContent = String(state.level);

    if (!state.current && started) {
      showOverlay("Game Over", `Score ${state.score} — press R to restart`);
    }

    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}

if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}

export type { Ctx2D };
