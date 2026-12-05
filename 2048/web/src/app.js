// src/app.ts
var GRID = 4;
var WIN_VALUE = 2048;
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
    const x = this.s0;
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
function slideLine(line) {
  const vals = [];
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
function newGame(seed) {
  const state = {
    board: [
      [0, 0, 0, 0],
      [0, 0, 0, 0],
      [0, 0, 0, 0],
      [0, 0, 0, 0]
    ],
    score: 0,
    won: false,
    game_over: false,
    rng: new Xorshift128Plus(seed)
  };
  spawnTile(state);
  spawnTile(state);
  return state;
}
function reset(state) {
  state.board = [
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [0, 0, 0, 0]
  ];
  state.score = 0;
  state.won = false;
  state.game_over = false;
  spawnTile(state);
  spawnTile(state);
}
function spawnTile(state) {
  const empty = [];
  for (let row2 = 0; row2 < GRID; row2++) {
    for (let col2 = 0; col2 < GRID; col2++) {
      if (state.board[row2][col2] === 0) empty.push([row2, col2]);
    }
  }
  if (empty.length === 0) return;
  let idx = Math.floor(state.rng.nextF64() * empty.length);
  idx = Math.min(idx, empty.length - 1);
  const [row, col] = empty[idx];
  const value = state.rng.nextF64() < 0.9 ? 2 : 4;
  state.board[row][col] = value;
}
function move(state, direction) {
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
      const line = [];
      for (let row = 0; row < GRID; row++) line[row] = state.board[row][col];
      const { line: newLine, points: p } = slideLine(line);
      points += p;
      for (let row = 0; row < GRID; row++) state.board[row][col] = newLine[row];
    }
  } else {
    for (let col = 0; col < GRID; col++) {
      const line = [];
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
function hasTile(state, value) {
  return state.board.some((row) => row.some((v) => v === value));
}
function hasMoves(state) {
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
function emptyCount(state) {
  let count = 0;
  for (const row of state.board) {
    for (const v of row) {
      if (v === 0) count++;
    }
  }
  return count;
}
var CELL = 76;
var GAP = 12;
var PAD = 10;
var CANVAS = PAD * 2 + CELL * GRID + GAP * (GRID - 1);
var TILE_STYLES = {
  2: { bg: "#3b4256", fg: "#e8e6e3" },
  4: { bg: "#4a5568", fg: "#e8e6e3" },
  8: { bg: "#0f7b6c", fg: "#e8fff8" },
  16: { bg: "#0aa39a", fg: "#062520" },
  32: { bg: "#00f0f0", fg: "#062520" },
  64: { bg: "#00c853", fg: "#063018" },
  128: { bg: "#f0e000", fg: "#3d2f00" },
  256: { bg: "#ff9f00", fg: "#3d2400" },
  512: { bg: "#f00000", fg: "#ffffff" },
  1024: { bg: "#a000f0", fg: "#ffffff" },
  2048: { bg: "#ffffff", fg: "#0f0f23" }
};
var FALLBACK_STYLE = { bg: "#ff2ea6", fg: "#ffffff" };
function fontSizeFor(value) {
  if (value < 100) return 28;
  if (value < 1e3) return 22;
  if (value < 1e4) return 18;
  return 15;
}
function drawTile(ctx, x, y, value) {
  const style = TILE_STYLES[value] ?? FALLBACK_STYLE;
  const inset = 2;
  ctx.fillStyle = style.bg;
  ctx.fillRect(x + inset, y + inset, CELL - inset * 2, CELL - inset * 2);
  ctx.fillStyle = "rgba(255, 255, 255, 0.35)";
  ctx.fillRect(x + inset, y + inset, CELL - inset * 2, 4);
  ctx.fillRect(x + inset, y + inset, 4, CELL - inset * 2);
  ctx.fillStyle = "rgba(0, 0, 0, 0.35)";
  ctx.fillRect(x + inset, y + CELL - inset - 4, CELL - inset * 2, 4);
  ctx.fillRect(x + CELL - inset - 4, y + inset, 4, CELL - inset * 2);
  ctx.fillStyle = style.fg;
  ctx.font = fontSizeFor(value) + "px 'Press Start 2P', monospace";
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(String(value), x + CELL / 2, y + CELL / 2 + 2);
}
function drawEmptyCell(ctx, x, y) {
  ctx.fillStyle = "#26263a";
  ctx.fillRect(x + 2, y + 2, CELL - 4, CELL - 4);
}
function render(ctx, state) {
  ctx.fillStyle = "#0f0f23";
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
var BEST_KEY = "rustic_universe.2048.best";
function loadBest() {
  try {
    const v = window.localStorage.getItem(BEST_KEY);
    return v ? parseInt(v, 10) || 0 : 0;
  } catch {
    return 0;
  }
}
function saveBest(value) {
  try {
    window.localStorage.setItem(BEST_KEY, String(value));
  } catch {
  }
}
function init() {
  const canvas = document.getElementById("game");
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const scoreEl = document.getElementById("score");
  const bestEl = document.getElementById("best");
  const overlay = document.getElementById("overlay");
  const overlayTitle = document.getElementById("overlay-title");
  const overlayMsg = document.getElementById("overlay-msg");
  let state = newGame();
  let best = loadBest();
  let started = false;
  let winDismissed = false;
  let gameOverShown = false;
  function showOverlay(title, msg) {
    overlayTitle.textContent = title;
    overlayMsg.textContent = msg;
    overlay.classList.remove("hidden");
  }
  function hideOverlay() {
    overlay.classList.add("hidden");
  }
  function restart() {
    reset(state);
    winDismissed = false;
    gameOverShown = false;
    started = true;
    hideOverlay();
    updateBest();
  }
  function updateBest() {
    if (state.score > best) {
      best = state.score;
      saveBest(best);
    }
    bestEl.textContent = String(best);
  }
  function onKey(e) {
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
    if (state.game_over) return;
    if (state.won && !winDismissed) {
      if (code === "Enter" || code === "Space" || code === "KeyN") {
        e.preventDefault();
        winDismissed = true;
        hideOverlay();
      }
      return;
    }
    let direction = null;
    if (code === "ArrowUp" || code === "KeyW") direction = "up";
    else if (code === "ArrowDown" || code === "KeyS") direction = "down";
    else if (code === "ArrowLeft" || code === "KeyA") direction = "left";
    else if (code === "ArrowRight" || code === "KeyD") direction = "right";
    if (direction) {
      e.preventDefault();
      move(state, direction);
      updateBest();
      if (state.won && !winDismissed && !gameOverShown) {
        showOverlay("YOU WIN!", "ENTER KEEP GOING \xB7 R RESTART");
      } else if (state.game_over) {
        gameOverShown = true;
        showOverlay("GAME OVER", `SCORE ${state.score} \u2014 PRESS R TO RESTART`);
      } else {
        hideOverlay();
      }
    }
  }
  document.addEventListener("keydown", onKey);
  showOverlay("2048", "PRESS ANY KEY TO START");
  function frame() {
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
export {
  CANVAS,
  CELL,
  GAP,
  GRID,
  PAD,
  WIN_VALUE,
  Xorshift128Plus,
  emptyCount,
  hasMoves,
  hasTile,
  move,
  newGame,
  render,
  reset,
  slideLine
};
