// ─── 2048 Engine (TypeScript mirror of Rust) ─────────────────────────────────
// Mirrors the Rust engine in src/lib.rs. Same constants, same PRNG, same logic.
//
// Note: the 32-bit PRNG here shares the distribution of the Rust 64-bit
// xorshift128+, but is NOT bit-identical per seed — the exact spawn positions
// may differ between the Rust and TypeScript engines. The rules and layout
// are identical.

// ─── Constants ───────────────────────────────────────────────────────────────

export const GRID = 4;
export const WIN_VALUE = 2048;

// ─── Types ───────────────────────────────────────────────────────────────────

export type Direction = "up" | "down" | "left" | "right";

export interface GameState {
  board: number[][]; // [row][col], 0 = empty
  score: number;
  won: boolean;
  game_over: boolean;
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
    const x = this.s0;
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

// ─── Sliding ─────────────────────────────────────────────────────────────────

export function slideLine(line: number[]): { line: number[]; points: number } {
  const vals: number[] = [];
  for (const v of line) {
    if (v !== 0) vals.push(v);
  }

  const out = new Array(GRID).fill(0);
  let points = 0;
  let idx = 0;
  let i = 0;
  while (i < vals.length) {
    if (i + 1 < vals.length && vals[i] === vals[i + 1]) {
      const merged = vals[i] * 2;
      out[idx] = merged;
      points += merged;
      idx++;
      i += 2;
    } else {
      out[idx] = vals[i];
      idx++;
      i++;
    }
  }
  return { line: out, points };
}

// ─── Game state ──────────────────────────────────────────────────────────────

export function newGame(seed?: number): GameState {
  const state: GameState = {
    board: [
      [0, 0, 0, 0],
      [0, 0, 0, 0],
      [0, 0, 0, 0],
      [0, 0, 0, 0],
    ],
    score: 0,
    won: false,
    game_over: false,
    rng: new Xorshift128Plus(seed),
  };
  spawnTile(state);
  spawnTile(state);
  return state;
}

export function reset(state: GameState): void {
  state.board = [
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
  ];
  state.score = 0;
  state.won = false;
  state.game_over = false;
  spawnTile(state);
  spawnTile(state);
}

function spawnTile(state: GameState): void {
  const empty: [number, number][] = [];
  for (let row = 0; row < GRID; row++) {
    for (let col = 0; col < GRID; col++) {
      if (state.board[row][col] === 0) empty.push([row, col]);
    }
  }
  if (empty.length === 0) return;
  let idx = Math.floor(state.rng.nextF64() * empty.length);
  idx = Math.min(idx, empty.length - 1);
  const [row, col] = empty[idx];
  const value = state.rng.nextF64() < 0.9 ? 2 : 4;
  state.board[row][col] = value;
}

export function move(state: GameState, direction: Direction): boolean {
  if (state.game_over) return false;

  const before = state.board.map((row) => row.slice());
  let points = 0;

  if (direction === "left") {
    for (let row = 0; row < GRID; row++) {
      const { line, points: p } = slideLine(state.board[row]);
      points += p;
      state.board[row] = line;
    }
  } else if (direction === "right") {
    for (let row = 0; row < GRID; row++) {
      const line = state.board[row].slice().reverse();
      const { line: newLine, points: p } = slideLine(line);
      points += p;
      const out = new Array(GRID).fill(0);
      for (let i = 0; i < GRID; i++) out[GRID - 1 - i] = newLine[i];
      state.board[row] = out;
    }
  } else if (direction === "up") {
    for (let col = 0; col < GRID; col++) {
      const line: number[] = [];
      for (let row = 0; row < GRID; row++) line[row] = state.board[row][col];
      const { line: newLine, points: p } = slideLine(line);
      points += p;
      for (let row = 0; row < GRID; row++) state.board[row][col] = newLine[row];
    }
  } else {
    // down
    for (let col = 0; col < GRID; col++) {
      const line: number[] = [];
      for (let row = 0; row < GRID; row++) line[row] = state.board[row][col];
      line.reverse();
      const { line: newLine, points: p } = slideLine(line);
      points += p;
      const out = new Array(GRID).fill(0);
      for (let i = 0; i < GRID; i++) out[GRID - 1 - i] = newLine[i];
      for (let row = 0; row < GRID; row++) state.board[row][col] = out[row];
    }
  }

  const unchanged = state.board.every(
    (row, r) => row.every((v, c) => v === before[r][c])
  );
  if (unchanged) return false;

  state.score += points;
  spawnTile(state);
  state.won = state.won || hasTile(state, WIN_VALUE);
  state.game_over = !hasMoves(state);
  return true;
}

export function hasTile(state: GameState, value: number): boolean {
  return state.board.some((row) => row.some((v) => v === value));
}

export function hasMoves(state: GameState): boolean {
  for (let row = 0; row < GRID; row++) {
    for (let col = 0; col < GRID; col++) {
      const v = state.board[row][col];
      if (v === 0) return true;
      if (col + 1 < GRID && state.board[row][col + 1] === v) return true;
      if (row + 1 < GRID && state.board[row + 1][col] === v) return true;
    }
  }
  return false;
}

export function emptyCount(state: GameState): number {
  let count = 0;
  for (const row of state.board) {
    for (const v of row) {
      if (v === 0) count++;
    }
  }
  return count;
}

// ─── Canvas renderer ─────────────────────────────────────────────────────────

export const CELL = 100;
export const GAP = 12;
export const PAD = 12;
export const CANVAS = PAD * 2 + CELL * GRID + GAP * (GRID - 1);

const TILE_STYLES: Record<number, { bg: string; fg: string }> = {
  2: { bg: "#eee4da", fg: "#776e65" },
  4: { bg: "#ede0c8", fg: "#776e65" },
  8: { bg: "#f2b179", fg: "#f9f6f2" },
  16: { bg: "#f59563", fg: "#f9f6f2" },
  32: { bg: "#f67c5f", fg: "#f9f6f2" },
  64: { bg: "#f65e3b", fg: "#f9f6f2" },
  128: { bg: "#edcf72", fg: "#f9f6f2" },
  256: { bg: "#edcc61", fg: "#f9f6f2" },
  512: { bg: "#edc850", fg: "#f9f6f2" },
  1024: { bg: "#edc53f", fg: "#f9f6f2" },
  2048: { bg: "#edc22e", fg: "#f9f6f2" },
};
const FALLBACK_STYLE = { bg: "#3c3a32", fg: "#f9f6f2" };

export type Ctx2D = {
  fillRect(x: number, y: number, w: number, h: number): void;
  fillStyle: string;
  font: string;
  textAlign: string;
  textBaseline: string;
  fillText(text: string, x: number, y: number): void;
  beginPath(): void;
  moveTo(x: number, y: number): void;
  lineTo(x: number, y: number): void;
  arc(x: number, y: number, r: number, startAngle: number, endAngle: number): void;
  closePath(): void;
  fill(): void;
};

function fontSizeFor(value: number): number {
  if (value < 100) return 42;
  if (value < 1000) return 36;
  if (value < 10000) return 30;
  return 24;
}

function drawTile(ctx: Ctx2D, x: number, y: number, value: number): void {
  const style = TILE_STYLES[value] ?? FALLBACK_STYLE;
  const radius = 6;

  // Rounded rectangle.
  ctx.fillStyle = style.bg;
  ctx.beginPath();
  ctx.moveTo(x + radius, y);
  ctx.lineTo(x + CELL - radius, y);
  ctx.arc(x + CELL - radius, y + radius, radius, -Math.PI / 2, 0);
  ctx.lineTo(x + CELL, y + CELL - radius);
  ctx.arc(x + CELL - radius, y + CELL - radius, radius, 0, Math.PI / 2);
  ctx.lineTo(x + radius, y + CELL);
  ctx.arc(x + radius, y + CELL - radius, radius, Math.PI / 2, Math.PI);
  ctx.lineTo(x, y + radius);
  ctx.arc(x + radius, y + radius, radius, Math.PI, Math.PI * 1.5);
  ctx.closePath();
  ctx.fill();

  // Value text.
  ctx.fillStyle = style.fg;
  ctx.font = `700 ${fontSizeFor(value)}px 'Inter', -apple-system, sans-serif`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(String(value), x + CELL / 2, y + CELL / 2 + 2);
}

function drawEmptyCell(ctx: Ctx2D, x: number, y: number): void {
  const radius = 6;
  ctx.fillStyle = "#cdc1b4";
  ctx.beginPath();
  ctx.moveTo(x + radius, y);
  ctx.lineTo(x + CELL - radius, y);
  ctx.arc(x + CELL - radius, y + radius, radius, -Math.PI / 2, 0);
  ctx.lineTo(x + CELL, y + CELL - radius);
  ctx.arc(x + CELL - radius, y + CELL - radius, radius, 0, Math.PI / 2);
  ctx.lineTo(x + radius, y + CELL);
  ctx.arc(x + radius, y + CELL - radius, radius, Math.PI / 2, Math.PI);
  ctx.lineTo(x, y + radius);
  ctx.arc(x + radius, y + radius, radius, Math.PI, Math.PI * 1.5);
  ctx.closePath();
  ctx.fill();
}

export function render(ctx: Ctx2D, state: GameState): void {
  ctx.fillStyle = "#bbada0";
  ctx.fillRect(0, 0, CANVAS, CANVAS);

  for (let row = 0; row < GRID; row++) {
    for (let col = 0; col < GRID; col++) {
      const x = PAD + col * (CELL + GAP);
      const y = PAD + row * (CELL + GAP);
      const value = state.board[row][col];
      if (value !== 0) {
        drawTile(ctx, x, y, value);
      } else {
        drawEmptyCell(ctx, x, y);
      }
    }
  }
}

// ─── UI wiring (browser only) ────────────────────────────────────────────────

const BEST_KEY = "rustic_universe.2048.best";

function loadBest(): number {
  try {
    const v = window.localStorage.getItem(BEST_KEY);
    return v ? parseInt(v, 10) || 0 : 0;
  } catch {
    return 0;
  }
}

function saveBest(value: number): void {
  try {
    window.localStorage.setItem(BEST_KEY, String(value));
  } catch {
    // storage unavailable — ignore
  }
}

function init(): void {
  const canvas = document.getElementById("game") as HTMLCanvasElement;
  const ctx = canvas.getContext("2d") as Ctx2D | null;
  if (!ctx) return;

  const scoreEl = document.getElementById("score") as HTMLSpanElement;
  const bestEl = document.getElementById("best") as HTMLSpanElement;
  const overlay = document.getElementById("overlay") as HTMLDivElement;
  const overlayTitle = document.getElementById("overlay-title") as HTMLDivElement;
  const overlayMsg = document.getElementById("overlay-msg") as HTMLParagraphElement;

  let state = newGame();
  let best = loadBest();
  let started = false;
  let winDismissed = false;
  let gameOverShown = false;

  function showOverlay(title: string, msg: string): void {
    overlayTitle.textContent = title;
    overlayMsg.textContent = msg;
    overlay.classList.remove("hidden");
  }
  function hideOverlay(): void {
    overlay.classList.add("hidden");
  }

  function restart(): void {
    reset(state);
    winDismissed = false;
    gameOverShown = false;
    started = true;
    hideOverlay();
    updateBest();
  }

  function updateBest(): void {
    if (state.score > best) {
      best = state.score;
      saveBest(best);
    }
    bestEl.textContent = String(best);
  }

  function onKey(e: KeyboardEvent): void {
    if (!started) {
      started = true;
      hideOverlay();
      return;
    }

    const code = e.code;
    if (code === "KeyR") {
      e.preventDefault();
      restart();
      return;
    }
    if (state.game_over) return; // game over: only R (handled above) works

    if (state.won && !winDismissed) {
      // Win overlay is showing: Enter dismisses it, anything else ignores
      if (code === "Enter" || code === "Space" || code === "KeyN") {
        e.preventDefault();
        winDismissed = true;
        hideOverlay();
      }
      return;
    }

    let direction: Direction | null = null;
    if (code === "ArrowUp" || code === "KeyW") direction = "up";
    else if (code === "ArrowDown" || code === "KeyS") direction = "down";
    else if (code === "ArrowLeft" || code === "KeyA") direction = "left";
    else if (code === "ArrowRight" || code === "KeyD") direction = "right";

    if (direction) {
      e.preventDefault();
      move(state, direction);
      updateBest();
      if (state.won && !winDismissed && !gameOverShown) {
        showOverlay("You Win!", "Press Enter to keep going, or R to restart");
      } else if (state.game_over) {
        gameOverShown = true;
        showOverlay("Game Over", `Score ${state.score} — press R to restart`);
      } else {
        hideOverlay();
      }
    }
  }

  document.addEventListener("keydown", onKey);
  showOverlay("2048", "Press any key to start");

  function frame(): void {
    render(ctx, state);
    scoreEl.textContent = String(state.score);
    bestEl.textContent = String(best);
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}

if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}
