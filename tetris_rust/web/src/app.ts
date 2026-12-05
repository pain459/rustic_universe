// Tetris Rust - TypeScript mirror of the Rust engine
// Zero dependencies, pure TypeScript

const COLS = 10;
const ROWS = 20;
const PIECE_COUNT = 7;

// ─── PRNG ────────────────────────────────────────────────────────────────────

class Xorshift128Plus {
  private s0: bigint;
  private s1: bigint;

  constructor(seed?: bigint) {
    const v = seed ?? BigInt(Date.now() * 1e6);
    this.s0 = v === 0n ? 0x9e3779b97f4a7c15n : v;
    this.s1 = this.s0 * 0x85ebca6bn;
    // Warm up
    for (let i = 0; i < 16; i++) {
      this.nextU64();
    }
  }

  private nextU64(): bigint {
    let x = this.s0;
    let y = this.s1;
    this.s0 = y;
    y ^= y << 23n;
    y ^= y >> 17n;
    y ^= x ^ (x >> 26n);
    this.s1 = (y + this.s0) & 0xffffffffffffffffn;
    return this.s1;
  }

  nextF64(): number {
    // Use top 53 bits for uniform double in [0, 1)
    const top53 = Number(this.nextU64() >> 11n);
    const denom = Math.pow(2, 53);
    return top53 / denom;
  }
}

// ─── Piece types ─────────────────────────────────────────────────────────────

type PieceType = 'I' | 'O' | 'T' | 'S' | 'Z' | 'J' | 'L';

const PIECE_TYPES: PieceType[] = ['I', 'O', 'T', 'S', 'Z', 'J', 'L'];

function pieceTypeFromIndex(idx: number): PieceType {
  return PIECE_TYPES[idx] ?? 'I';
}

function pieceTypeToIndex(kind: PieceType): number {
  return PIECE_TYPES.indexOf(kind);
}

// ─── Piece shapes ────────────────────────────────────────────────────────────

function pieceShape(kind: PieceType, rot: number): number[][] {
  const r = rot % 4;
  switch (kind) {
    case 'I':
      return [
        [[0,0,0,0],[1,1,1,1],[0,0,0,0],[0,0,0,0]],
        [[0,0,1,0],[0,0,1,0],[0,0,1,0],[0,0,1,0]],
        [[0,0,0,0],[0,0,0,0],[1,1,1,1],[0,0,0,0]],
        [[0,1,0,0],[0,1,0,0],[0,1,0,0],[0,1,0,0]],
      ][r];
    case 'O':
      return [[0,1,1,0],[0,1,1,0],[0,0,0,0],[0,0,0,0]];
    case 'T':
      return [
        [[0,1,0,0],[1,1,1,0],[0,0,0,0],[0,0,0,0]],
        [[0,1,0,0],[0,1,1,0],[0,1,0,0],[0,0,0,0]],
        [[0,0,0,0],[1,1,1,0],[0,1,0,0],[0,0,0,0]],
        [[0,1,0,0],[1,1,0,0],[0,1,0,0],[0,0,0,0]],
      ][r];
    case 'S':
      return [
        [[0,1,1,0],[1,1,0,0],[0,0,0,0],[0,0,0,0]],
        [[0,1,0,0],[0,1,1,0],[0,0,1,0],[0,0,0,0]],
        [[0,0,0,0],[0,1,1,0],[1,1,0,0],[0,0,0,0]],
        [[1,0,0,0],[1,1,0,0],[0,1,0,0],[0,0,0,0]],
      ][r];
    case 'Z':
      return [
        [[1,1,0,0],[0,1,1,0],[0,0,0,0],[0,0,0,0]],
        [[0,0,1,0],[0,1,1,0],[0,1,0,0],[0,0,0,0]],
        [[0,0,0,0],[1,1,0,0],[0,1,1,0],[0,0,0,0]],
        [[0,1,0,0],[1,1,0,0],[1,0,0,0],[0,0,0,0]],
      ][r];
    case 'J':
      return [
        [[1,0,0,0],[1,1,1,0],[0,0,0,0],[0,0,0,0]],
        [[0,1,1,0],[0,1,0,0],[0,1,0,0],[0,0,0,0]],
        [[0,0,0,0],[1,1,1,0],[0,0,1,0],[0,0,0,0]],
        [[0,1,0,0],[0,1,0,0],[1,1,0,0],[0,0,0,0]],
      ][r];
    case 'L':
      return [
        [[0,0,1,0],[1,1,1,0],[0,0,0,0],[0,0,0,0]],
        [[0,1,0,0],[0,1,0,0],[0,1,1,0],[0,0,0,0]],
        [[0,0,0,0],[1,1,1,0],[1,0,0,0],[0,0,0,0]],
        [[1,1,0,0],[0,1,0,0],[0,1,0,0],[0,0,0,0]],
      ][r];
  }
}

// ─── Game state ──────────────────────────────────────────────────────────────

interface Piece {
  kind: PieceType;
  rot: number;
  row: number;
  col: number;
}

interface GameState {
  board: number[][];
  current: Piece | null;
  hold: PieceType | null;
  holdUsed: boolean;
  next: PieceType;
  score: number;
  lines: number;
  level: number;
  gravityAcc: number;
  lockAcc: number;
  rng: Xorshift128Plus;
}

function createGameState(rng?: Xorshift128Plus): GameState {
  const state: GameState = {
    board: Array.from({ length: ROWS }, () => Array(COLS).fill(0)),
    current: null,
    hold: null,
    holdUsed: false,
    next: 'I',
    score: 0,
    lines: 0,
    level: 1,
    gravityAcc: 0,
    lockAcc: 0,
    rng: rng ?? new Xorshift128Plus(),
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
  state.holdUsed = false;
  state.lockAcc = 0;
}

function drawNextPiece(state: GameState): PieceType {
  const idx = Math.floor(state.rng.nextF64() * PIECE_COUNT);
  return pieceTypeFromIndex(Math.min(idx, PIECE_COUNT - 1));
}

function canPlace(board: number[][], piece: Piece): boolean {
  const shape = pieceShape(piece.kind, piece.rot);
  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      if (shape[r][c] === 1) {
        const boardRow = piece.row + r;
        const boardCol = piece.col + c;
        if (boardRow >= ROWS || boardCol >= COLS) {
          return false;
        }
        if (board[boardRow][boardCol] !== 0) {
          return false;
        }
      }
    }
  }
  return true;
}

function place(board: number[][], piece: Piece): void {
  const shape = pieceShape(piece.kind, piece.rot);
  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      if (shape[r][c] === 1) {
        const boardRow = piece.row + r;
        const boardCol = piece.col + c;
        if (boardRow < ROWS && boardCol < COLS) {
          board[boardRow][boardCol] = pieceTypeToIndex(piece.kind) + 1;
        }
      }
    }
  }
}

function clearLines(board: number[][]): number {
  let cleared = 0;
  let writeRow = ROWS;

  for (let readRow = ROWS - 1; readRow >= 0; readRow--) {
    const full = board[readRow].every((cell) => cell !== 0);
    if (full) {
      cleared++;
    } else {
      writeRow--;
      if (writeRow !== readRow) {
        board[writeRow] = [...board[readRow]];
      }
    }
  }

  // Clear remaining rows at the top
  for (let row = 0; row <= writeRow; row++) {
    board[row] = Array(COLS).fill(0);
  }

  return cleared;
}

function lineScore(lines: number): number {
  switch (lines) {
    case 1: return 100;
    case 2: return 300;
    case 3: return 500;
    case 4: return 800;
    default: return 0;
  }
}

function moveLeft(state: GameState): void {
  if (state.current) {
    const piece = { ...state.current, col: state.current.col - 1 };
    if (canPlace(state.board, piece)) {
      state.current = piece;
    }
  }
}

function moveRight(state: GameState): void {
  if (state.current) {
    const piece = { ...state.current, col: state.current.col + 1 };
    if (canPlace(state.board, piece)) {
      state.current = piece;
    }
  }
}

function moveDown(state: GameState): void {
  if (state.current) {
    const piece = { ...state.current, row: state.current.row + 1 };
    if (canPlace(state.board, piece)) {
      state.current = piece;
    }
  }
}

function rotateCW(state: GameState): void {
  if (state.current) {
    const piece = { ...state.current, rot: (state.current.rot + 1) % 4 };
    if (canPlace(state.board, piece)) {
      state.current = piece;
    }
  }
}

function rotateCCW(state: GameState): void {
  if (state.current) {
    const piece = { ...state.current, rot: (state.current.rot + 3) % 4 };
    if (canPlace(state.board, piece)) {
      state.current = piece;
    }
  }
}

function hardDrop(state: GameState): void {
  if (state.current) {
    let piece = { ...state.current };
    while (true) {
      const oldRow = piece.row;
      piece.row += 1;
      if (!canPlace(state.board, piece)) {
        piece.row = oldRow;
        break;
      }
    }
    lockPiece(state, piece);
  }
}

function holdPiece(state: GameState): void {
  if (state.holdUsed || !state.current) {
    return;
  }
  
  const current = state.current;
  if (state.hold) {
    state.current = {
      kind: state.hold,
      rot: 0,
      row: 0,
      col: Math.floor((COLS - 4) / 2),
    };
    state.hold = current.kind;
  } else {
    state.hold = current.kind;
    spawnPiece(state);
  }
  state.holdUsed = true;
}

function lockPiece(state: GameState, piece: Piece): void {
  place(state.board, piece);
  const cleared = clearLines(state.board);
  if (cleared > 0) {
    state.lines += cleared;
    state.score += lineScore(cleared) * state.level;
    state.level = 1 + Math.floor(state.lines / 10);
  }
  spawnPiece(state);
  if (state.current && !canPlace(state.board, state.current)) {
    state.current = null; // Game over
  }
}

function gravityDelay(level: number): number {
  const delay = Math.max(1, 48 - (level - 1));
  return delay;
}

function step(state: GameState): void {
  if (!state.current) {
    return;
  }

  const delay = gravityDelay(state.level);
  state.gravityAcc++;
  if (state.gravityAcc >= delay) {
    state.gravityAcc = 0;
    moveDown(state);
  }

  if (state.current) {
    const testPiece = { ...state.current, row: state.current.row + 1 };
    if (canPlace(state.board, testPiece)) {
      state.lockAcc = 0;
    } else {
      state.lockAcc++;
      if (state.lockAcc >= 30) {
        lockPiece(state, state.current);
      }
    }
  }
}

function isGameOver(state: GameState): boolean {
  return state.current === null;
}

// ─── Rendering ───────────────────────────────────────────────────────────────

const COLORS: Record<number, string> = {
  0: '#000000', // Empty
  1: '#00ffff', // I - Cyan
  2: '#ffff00', // O - Yellow
  3: '#a020f0', // T - Purple
  4: '#00ff00', // S - Green
  5: '#ff0000', // Z - Red
  6: '#0000ff', // J - Blue
  7: '#ffa500', // L - Orange
};

function renderGame(canvas: HTMLCanvasElement, state: GameState): void {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  const cellSize = canvas.width / COLS;

  // Clear canvas
  ctx.fillStyle = '#000000';
  ctx.fillRect(0, 0, canvas.width, canvas.height);

  // Draw board
  for (let row = 0; row < ROWS; row++) {
    for (let col = 0; col < COLS; col++) {
      const cell = state.board[row][col];
      if (cell !== 0) {
        ctx.fillStyle = COLORS[cell];
        ctx.fillRect(col * cellSize, row * cellSize, cellSize - 1, cellSize - 1);
      }
    }
  }

  // Draw current piece
  if (state.current) {
    const shape = pieceShape(state.current.kind, state.current.rot);
    const colorIndex = pieceTypeToIndex(state.current.kind) + 1;
    ctx.fillStyle = COLORS[colorIndex];
    
    for (let r = 0; r < 4; r++) {
      for (let c = 0; c < 4; c++) {
        if (shape[r][c] === 1) {
          const boardRow = state.current.row + r;
          const boardCol = state.current.col + c;
          if (boardRow >= 0 && boardRow < ROWS && boardCol >= 0 && boardCol < COLS) {
            ctx.fillRect(boardCol * cellSize, boardRow * cellSize, cellSize - 1, cellSize - 1);
          }
        }
      }
    }
  }
}

function renderPiece(canvas: HTMLCanvasElement, kind: PieceType | null): void {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;

  ctx.fillStyle = '#000000';
  ctx.fillRect(0, 0, canvas.width, canvas.height);

  if (!kind) return;

  const shape = pieceShape(kind, 0);
  const colorIndex = pieceTypeToIndex(kind) + 1;
  ctx.fillStyle = COLORS[colorIndex];

  const cellSize = Math.min(canvas.width, canvas.height) / 4;
  const offsetX = (canvas.width - cellSize * 4) / 2;
  const offsetY = (canvas.height - cellSize * 4) / 2;

  for (let r = 0; r < 4; r++) {
    for (let c = 0; c < 4; c++) {
      if (shape[r][c] === 1) {
        ctx.fillRect(
          offsetX + c * cellSize,
          offsetY + r * cellSize,
          cellSize - 1,
          cellSize - 1
        );
      }
    }
  }
}

function updateUI(state: GameState): void {
  document.getElementById('score')!.textContent = state.score.toString();
  document.getElementById('lines')!.textContent = state.lines.toString();
  document.getElementById('level')!.textContent = state.level.toString();
}

// ─── Main game loop ──────────────────────────────────────────────────────────

let gameState: GameState = createGameState();
let lastTime = 0;
let accumulator = 0;
const STEP_TIME = 1000 / 60; // 60 FPS

function gameLoop(timestamp: number): void {
  const deltaTime = timestamp - lastTime;
  lastTime = timestamp;
  accumulator += deltaTime;

  while (accumulator >= STEP_TIME) {
    if (!isGameOver(gameState)) {
      step(gameState);
    }
    accumulator -= STEP_TIME;
  }

  render();
  requestAnimationFrame(gameLoop);
}

function render(): void {
  const gameCanvas = document.getElementById('game-canvas') as HTMLCanvasElement;
  const nextCanvas = document.getElementById('next-canvas') as HTMLCanvasElement;
  const holdCanvas = document.getElementById('hold-canvas') as HTMLCanvasElement;

  renderGame(gameCanvas, gameState);
  renderPiece(nextCanvas, gameState.next);
  renderPiece(holdCanvas, gameState.hold);
  updateUI(gameState);
}

function handleKeyDown(event: KeyboardEvent): void {
  if (isGameOver(gameState)) {
    if (event.key === 'Enter' || event.key === ' ') {
      newGame();
    }
    return;
  }

  switch (event.key) {
    case 'ArrowLeft':
      moveLeft(gameState);
      break;
    case 'ArrowRight':
      moveRight(gameState);
      break;
    case 'ArrowDown':
      moveDown(gameState);
      break;
    case 'ArrowUp':
      rotateCW(gameState);
      break;
    case ' ':
      event.preventDefault();
      hardDrop(gameState);
      break;
    case 'c':
    case 'C':
      holdPiece(gameState);
      break;
  }
  
  render();
}

function newGame(): void {
  gameState = createGameState();
  render();
}

// Initialize
document.addEventListener('DOMContentLoaded', () => {
  document.addEventListener('keydown', handleKeyDown);
  document.getElementById('new-game')!.addEventListener('click', newGame);
  
  // Start game loop
  requestAnimationFrame(gameLoop);
});