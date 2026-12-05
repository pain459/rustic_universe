// src/app.ts
var COLS = 10;
var ROWS = 20;
var PIECE_COUNT = 7;
var Xorshift128Plus = class {
  s0;
  s1;
  constructor(seed) {
    const now = Math.floor(Date.now());
    const pid = Math.floor(Math.random() * 2147483647);
    let s0 = now * 2654435769 >>> 0;
    let s1 = pid * 2246822507 + 369238006 >>> 0;
    if (seed !== void 0) {
      s0 = seed >>> 0 || 3735928559;
      s1 = seed * 2246822507 >>> 0 || 3405691582;
    }
    if (s0 === 0) s0 = 3735928559;
    if (s1 === 0) s1 = 3405691582;
    this.s0 = s0;
    this.s1 = s1;
    for (let i = 0; i < 16; i++) this.nextU32();
  }
  nextU32() {
    let x = this.s0;
    let y = this.s1;
    this.s0 = y;
    y ^= y << 23 >>> 0;
    y ^= y >>> 17;
    y ^= x ^ x >>> 26;
    this.s1 = y >>> 0;
    return this.s0 + this.s1 >>> 0;
  }
  nextF64() {
    const hi = this.nextU32();
    const lo = this.nextU32();
    return (hi * 1048576 + (lo >>> 11)) / 4503599627370496;
  }
};
function pieceShape(kind, rot) {
  const r = rot % 4;
  const shapes = {
    I: [
      [[0, 0, 0, 0], [1, 1, 1, 1], [0, 0, 0, 0], [0, 0, 0, 0]],
      [[0, 0, 1, 0], [0, 0, 1, 0], [0, 0, 1, 0], [0, 0, 1, 0]],
      [[0, 0, 0, 0], [0, 0, 0, 0], [1, 1, 1, 1], [0, 0, 0, 0]],
      [[0, 1, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0]]
    ],
    O: [
      [[0, 1, 1, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
      [[0, 1, 1, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
      [[0, 1, 1, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
      [[0, 1, 1, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]]
    ],
    T: [
      [[0, 1, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
      [[0, 1, 0, 0], [0, 1, 1, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
      [[0, 0, 0, 0], [1, 1, 1, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
      [[0, 1, 0, 0], [1, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]]
    ],
    S: [
      [[0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
      [[0, 1, 0, 0], [0, 1, 1, 0], [0, 0, 1, 0], [0, 0, 0, 0]],
      [[0, 0, 0, 0], [0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0]],
      [[1, 0, 0, 0], [1, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]]
    ],
    Z: [
      [[1, 1, 0, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
      [[0, 0, 1, 0], [0, 1, 1, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
      [[0, 0, 0, 0], [0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0]],
      [[0, 1, 0, 0], [1, 1, 0, 0], [1, 0, 0, 0], [0, 0, 0, 0]]
    ],
    J: [
      [[1, 0, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
      [[0, 1, 1, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
      [[0, 0, 0, 0], [1, 1, 1, 0], [0, 0, 1, 0], [0, 0, 0, 0]],
      [[0, 1, 0, 0], [0, 1, 0, 0], [1, 1, 0, 0], [0, 0, 0, 0]]
    ],
    L: [
      [[0, 0, 1, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
      [[0, 1, 0, 0], [0, 1, 0, 0], [0, 1, 1, 0], [0, 0, 0, 0]],
      [[0, 0, 0, 0], [1, 1, 1, 0], [1, 0, 0, 0], [0, 0, 0, 0]],
      [[1, 1, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]]
    ]
  };
  return shapes[kind][r];
}
function pieceKindToIdx(kind) {
  const map = { I: 1, O: 2, T: 3, S: 4, Z: 5, J: 6, L: 7 };
  return map[kind];
}
function newBoard() {
  return { cells: Array.from({ length: ROWS }, () => Array(COLS).fill(0)) };
}
function inBounds(board, row, col) {
  return row >= 0 && row < ROWS && col >= 0 && col < COLS;
}
function isEmpty(board, row, col) {
  if (!inBounds(board, row, col)) return false;
  return board.cells[row][col] === 0;
}
function canPlace(board, piece) {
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
function place(board, piece) {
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
function clearLines(board) {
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
function newGame(seed) {
  const state = {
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
    rng: new Xorshift128Plus(seed)
  };
  spawnPiece(state);
  return state;
}
function spawnPiece(state) {
  const kind = state.next;
  state.next = drawNextPiece(state);
  state.current = {
    kind,
    rot: 0,
    row: 0,
    col: Math.floor((COLS - 4) / 2)
  };
  state.hold_used = false;
  state.lock_acc = 0;
}
function drawNextPiece(state) {
  const idx = Math.floor(state.rng.nextF64() * PIECE_COUNT);
  const types = ["I", "O", "T", "S", "Z", "J", "L"];
  return types[idx];
}
function moveLeft(state) {
  if (state.current) {
    const oldCol = state.current.col;
    state.current.col--;
    if (!canPlace(state.board, state.current)) {
      state.current.col = oldCol;
    }
  }
}
function moveRight(state) {
  if (state.current) {
    const oldCol = state.current.col;
    state.current.col++;
    if (!canPlace(state.board, state.current)) {
      state.current.col = oldCol;
    }
  }
}
function moveDown(state) {
  if (state.current) {
    const oldRow = state.current.row;
    state.current.row++;
    if (!canPlace(state.board, state.current)) {
      state.current.row = oldRow;
    }
  }
}
function rotateCW(state) {
  if (state.current) {
    const oldRot = state.current.rot;
    state.current.rot = (state.current.rot + 1) % 4;
    if (!canPlace(state.board, state.current)) {
      state.current.rot = oldRot;
    }
  }
}
function rotateCCW(state) {
  if (state.current) {
    const oldRot = state.current.rot;
    state.current.rot = (state.current.rot + 3) % 4;
    if (!canPlace(state.board, state.current)) {
      state.current.rot = oldRot;
    }
  }
}
function hardDrop(state) {
  if (state.current) {
    loop: for (; ; ) {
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
function holdPiece(state) {
  if (state.hold_used) return;
  if (state.current) {
    const currentKind = state.current.kind;
    if (state.hold) {
      state.current = {
        kind: state.hold,
        rot: 0,
        row: 0,
        col: Math.floor((COLS - 4) / 2)
      };
      state.hold = currentKind;
    } else {
      state.hold = currentKind;
      spawnPiece(state);
    }
    state.hold_used = true;
  }
}
function lockPiece(state) {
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
      state.current = null;
    }
  }
}
function lineScore(lines) {
  const scores = [0, 100, 300, 500, 800];
  return scores[lines] || 0;
}
function step(state) {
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
function gravityDelayFn(state) {
  const delay = 48 - (state.level - 1);
  return Math.max(1, delay);
}
function reset(state) {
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
var CELL_SIZE = 24;
var COLORS = {
  I: "#00f0f0",
  O: "#f0f000",
  T: "#a000f0",
  S: "#00f000",
  Z: "#f00000",
  J: "#0000f0",
  L: "#f0a000"
};
function render(ctx, state) {
  ctx.fillStyle = "#0f0f23";
  ctx.fillRect(0, 0, COLS * CELL_SIZE, ROWS * CELL_SIZE);
  ctx.strokeStyle = "#1a1a2e";
  ctx.lineWidth = 1;
  for (let row = 0; row <= ROWS; row++) {
    ctx.strokeRect(0, row * CELL_SIZE, COLS * CELL_SIZE, 0);
  }
  for (let col = 0; col <= COLS; col++) {
    ctx.strokeRect(col * CELL_SIZE, 0, 0, ROWS * CELL_SIZE);
  }
  for (let row = 0; row < ROWS; row++) {
    for (let col = 0; col < COLS; col++) {
      const cell = state.board.cells[row][col];
      if (cell !== 0) {
        const types = ["I", "O", "T", "S", "Z", "J", "L"];
        const kind = types[cell - 1];
        drawRetroCell(ctx, col * CELL_SIZE, row * CELL_SIZE, COLORS[kind]);
      }
    }
  }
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
function drawRetroCell(ctx, x, y, color) {
  const inset = 2;
  ctx.fillStyle = color;
  ctx.fillRect(x + inset, y + inset, CELL_SIZE - inset * 2, CELL_SIZE - inset * 2);
  ctx.fillStyle = "rgba(255, 255, 255, 0.3)";
  ctx.fillRect(x + inset, y + inset, CELL_SIZE - inset * 2, 3);
  ctx.fillRect(x + inset, y + inset, 3, CELL_SIZE - inset * 2);
  ctx.fillStyle = "rgba(0, 0, 0, 0.3)";
  ctx.fillRect(x + inset, y + CELL_SIZE - inset - 3, CELL_SIZE - inset * 2, 3);
  ctx.fillRect(x + CELL_SIZE - inset - 3, y + inset, 3, CELL_SIZE - inset * 2);
}
function init() {
  const canvas = document.getElementById("game");
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const scoreEl = document.getElementById("score");
  const linesEl = document.getElementById("lines");
  const levelEl = document.getElementById("level");
  const overlay = document.getElementById("overlay");
  const overlayTitle = document.getElementById("overlay-title");
  const overlayMsg = document.getElementById("overlay-msg");
  let state = newGame();
  let paused = false;
  let started = false;
  let last = performance.now();
  function showOverlay(title, msg) {
    overlayTitle.textContent = title;
    overlayMsg.textContent = msg;
    overlay.classList.remove("hidden");
  }
  function hideOverlay() {
    overlay.classList.add("hidden");
  }
  function onKey(e) {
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
      reset(state);
      started = true;
      hideOverlay();
    }
  }
  document.addEventListener("keydown", onKey);
  showOverlay("Tetris", "Press any key to start");
  function frame(now) {
    const dt = Math.min((now - last) / 1e3, 0.1);
    last = now;
    if (started && !paused && state.current) {
      step(state);
    }
    render(ctx, state);
    scoreEl.textContent = String(state.score);
    linesEl.textContent = String(state.lines);
    levelEl.textContent = String(state.level);
    if (!state.current && started) {
      showOverlay("Game Over", `Score ${state.score} \u2014 press R to restart`);
    }
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}
if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}
export {
  COLS,
  PIECE_COUNT,
  ROWS,
  Xorshift128Plus,
  canPlace,
  clearLines,
  hardDrop,
  holdPiece,
  inBounds,
  isEmpty,
  moveDown,
  moveLeft,
  moveRight,
  newBoard,
  newGame,
  pieceShape,
  place,
  render,
  reset,
  rotateCCW,
  rotateCW,
  step
};
