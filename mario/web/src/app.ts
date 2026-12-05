// ─── Mario Endless Runner Engine (TypeScript mirror of Rust) ─────────────────
// Mirrors the Rust engine in src/lib.rs. Same constants, same PRNG, same logic.
//
// Note: the 32-bit PRNG here shares the distribution of the Rust 64-bit
// xorshift128+, but is NOT bit-identical per seed — the exact obstacle
// positions may differ between the Rust and TypeScript engines. The rules
// and layout are identical.

// ─── Constants ───────────────────────────────────────────────────────────────

export const WORLD_WIDTH = 800;
export const WORLD_HEIGHT = 400;
export const GROUND_Y = 350;
export const MARIO_WIDTH = 16;
export const MARIO_HEIGHT = 16;
export const GRAVITY = 0.2;
export const GRAVITY_RELEASED = 0.6;
export const JUMP_VELOCITY = -5;
export const TERMINAL_VELOCITY = 4;
export const BASE_SPEED = 1.1;
export const RUN_SPEED = 2.5;
export const SPEED_INCREMENT = 0.05;
export const MAX_SPEED = 4;
export const COIN_VALUE = 100;
export const ENEMY_WIDTH = 16;
export const ENEMY_HEIGHT = 16;
export const PIPE_WIDTH = 32;
export const PIPE_MIN_HEIGHT = 32;
export const PIPE_MAX_HEIGHT = 80;
export const GAP_MIN_WIDTH = 48;
export const GAP_MAX_WIDTH = 96;
export const OBSTACLE_MIN_GAP = 200;
export const OBSTACLE_MAX_GAP = 400;

// ─── Types ───────────────────────────────────────────────────────────────────

export interface Coin {
  x: number;
  y: number;
  collected: boolean;
}

export interface Enemy {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Pipe {
  x: number;
  height: number;
}

export interface Gap {
  x: number;
  width: number;
}

export interface GameState {
  mario_x: number;
  mario_y: number;
  mario_velocity: number;
  on_ground: boolean;
  jump_held: boolean;
  speed: number;
  scroll_offset: number;
  score: number;
  distance: number;
  game_over: boolean;
  coins: Coin[];
  enemies: Enemy[];
  pipes: Pipe[];
  gaps: Gap[];
  rng: Xorshift128Plus;
  next_obstacle_distance: number;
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

  nextRange(min: number, max: number): number {
    return min + this.nextF64() * (max - min);
  }
}

// ─── Game state ──────────────────────────────────────────────────────────────

export function newGame(seed?: number): GameState {
  const state: GameState = {
    mario_x: 100,
    mario_y: GROUND_Y - MARIO_HEIGHT,
    mario_velocity: 0,
    on_ground: true,
    jump_held: false,
    speed: BASE_SPEED,
    scroll_offset: 0,
    score: 0,
    distance: 0,
    game_over: false,
    coins: [],
    enemies: [],
    pipes: [],
    gaps: [],
    rng: new Xorshift128Plus(seed),
    next_obstacle_distance: 200,
  };
  return state;
}

export function reset(state: GameState): void {
  const fresh = newGame();
  state.mario_x = fresh.mario_x;
  state.mario_y = fresh.mario_y;
  state.mario_velocity = fresh.mario_velocity;
  state.on_ground = fresh.on_ground;
  state.speed = fresh.speed;
  state.scroll_offset = fresh.scroll_offset;
  state.score = fresh.score;
  state.distance = fresh.distance;
  state.game_over = fresh.game_over;
  state.coins = [];
  state.enemies = [];
  state.pipes = [];
  state.gaps = [];
  state.next_obstacle_distance = fresh.next_obstacle_distance;
  // Keep the RNG.
}

export function jump(state: GameState): void {
  if (state.on_ground && !state.game_over) {
    state.mario_velocity = JUMP_VELOCITY;
    state.on_ground = false;
    state.jump_held = true;
  }
}

export function releaseJump(state: GameState): void {
  state.jump_held = false;
}

export function update(state: GameState): void {
  if (state.game_over) return;

  // Increase speed over time.
  state.speed = Math.min(state.speed + SPEED_INCREMENT / 60, MAX_SPEED);

  // Scroll the world.
  state.scroll_offset += state.speed;
  state.distance += state.speed;

  // Update Mario's vertical position (gravity).
  if (!state.on_ground) {
    // Use different gravity based on whether jump is held.
    const gravity = state.jump_held && state.mario_velocity < 0 ? GRAVITY : GRAVITY_RELEASED;
    state.mario_velocity += gravity;
    
    // Cap at terminal velocity.
    if (state.mario_velocity > TERMINAL_VELOCITY) {
      state.mario_velocity = TERMINAL_VELOCITY;
    }
    
    state.mario_y += state.mario_velocity;
  }

  // Check if Mario fell into a gap.
  if (state.mario_y > WORLD_HEIGHT) {
    state.game_over = true;
    return;
  }

  // Spawn new obstacles.
  if (state.distance >= state.next_obstacle_distance) {
    spawnObstacle(state);
    state.next_obstacle_distance = state.distance + state.rng.nextRange(OBSTACLE_MIN_GAP, OBSTACLE_MAX_GAP);
  }

  // Update obstacles (move them left).
  for (const coin of state.coins) coin.x -= state.speed;
  for (const enemy of state.enemies) enemy.x -= state.speed;
  for (const pipe of state.pipes) pipe.x -= state.speed;
  for (const gap of state.gaps) gap.x -= state.speed;

  // Remove off-screen obstacles.
  state.coins = state.coins.filter((c) => c.x > -50);
  state.enemies = state.enemies.filter((e) => e.x > -50);
  state.pipes = state.pipes.filter((p) => p.x > -50);
  state.gaps = state.gaps.filter((g) => g.x > -200);

  // Check collisions.
  checkCollisions(state);
}

function spawnObstacle(state: GameState): void {
  const obstacleType = state.rng.nextF64();
  const x = WORLD_WIDTH + 50;

  if (obstacleType < 0.4) {
    // Spawn a pipe.
    const height = state.rng.nextRange(PIPE_MIN_HEIGHT, PIPE_MAX_HEIGHT);
    state.pipes.push({ x, height });
  } else if (obstacleType < 0.7) {
    // Spawn a gap.
    const width = state.rng.nextRange(GAP_MIN_WIDTH, GAP_MAX_WIDTH);
    state.gaps.push({ x, width });
  } else {
    // Spawn an enemy.
    state.enemies.push({
      x,
      y: GROUND_Y - ENEMY_HEIGHT,
      width: ENEMY_WIDTH,
      height: ENEMY_HEIGHT,
    });
  }

  // Sometimes spawn coins above the obstacle.
  if (state.rng.nextF64() < 0.6) {
    const coinY = GROUND_Y - 80 - state.rng.nextRange(0, 40);
    state.coins.push({ x: x + 20, y: coinY, collected: false });
  }
}

function checkCollisions(state: GameState): void {
  const marioLeft = state.mario_x;
  const marioRight = state.mario_x + MARIO_WIDTH;
  const marioTop = state.mario_y;
  const marioBottom = state.mario_y + MARIO_HEIGHT;

  // Check coins.
  for (const coin of state.coins) {
    if (coin.collected) continue;
    const coinLeft = coin.x;
    const coinRight = coin.x + 16;
    const coinTop = coin.y;
    const coinBottom = coin.y + 16;

    if (marioRight > coinLeft && marioLeft < coinRight && marioBottom > coinTop && marioTop < coinBottom) {
      coin.collected = true;
      state.score += COIN_VALUE;
    }
  }

  // Check enemies.
  for (const enemy of state.enemies) {
    const enemyLeft = enemy.x;
    const enemyRight = enemy.x + enemy.width;
    const enemyTop = enemy.y;
    const enemyBottom = enemy.y + enemy.height;

    if (marioRight > enemyLeft && marioLeft < enemyRight && marioBottom > enemyTop && marioTop < enemyBottom) {
      state.game_over = true;
      return;
    }
  }

  // Check pipes.
  for (const pipe of state.pipes) {
    const pipeLeft = pipe.x;
    const pipeRight = pipe.x + PIPE_WIDTH;
    const pipeTop = GROUND_Y - pipe.height;

    if (marioRight > pipeLeft && marioLeft < pipeRight && marioBottom > pipeTop) {
      state.game_over = true;
      return;
    }
  }

  // Check gaps (Mario falls if not jumping over).
  for (const gap of state.gaps) {
    const gapLeft = gap.x;
    const gapRight = gap.x + gap.width;

    if (marioRight > gapLeft && marioLeft < gapRight && state.on_ground) {
      // Mario is on the ground over a gap — fall!
      state.on_ground = false;
      state.mario_velocity = 0;
    }
  }

  // Check if Mario is over a gap (if so, don't snap to ground).
  const overGap = state.gaps.some((gap) => {
    const gapLeft = gap.x;
    const gapRight = gap.x + gap.width;
    return marioRight > gapLeft && marioLeft < gapRight;
  });

  // Check if Mario landed (only if not over a gap).
  if (!state.on_ground && !overGap && state.mario_y >= GROUND_Y - MARIO_HEIGHT) {
    state.mario_y = GROUND_Y - MARIO_HEIGHT;
    state.mario_velocity = 0;
    state.on_ground = true;
  }
}

// ─── Canvas renderer ─────────────────────────────────────────────────────────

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
  stroke(): void;
  strokeStyle: string;
  lineWidth: number;
};

// Pixel art sprite data (simplified 8x8 or 16x16 grids).
// 0 = transparent, 1 = primary color, 2 = secondary color, etc.
const MARIO_SPRITE = [
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [0, 2, 2, 2, 1, 1, 2, 0],
  [0, 2, 1, 2, 1, 1, 2, 0],
  [0, 2, 2, 2, 1, 1, 2, 0],
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [1, 1, 0, 1, 1, 0, 1, 1],
];

const GOOMBA_SPRITE = [
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [1, 1, 2, 1, 1, 2, 1, 1],
  [1, 1, 1, 1, 1, 1, 1, 1],
  [1, 1, 1, 1, 1, 1, 1, 1],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 0, 0, 1, 1, 0],
];

const COIN_SPRITE = [
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [1, 1, 1, 2, 2, 1, 1, 1],
  [1, 1, 2, 2, 2, 2, 1, 1],
  [1, 1, 2, 2, 2, 2, 1, 1],
  [1, 1, 1, 2, 2, 1, 1, 1],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [0, 0, 1, 1, 1, 1, 0, 0],
];

const PIPE_COLORS = {
  top: "#00a800",
  body: "#00d800",
  shadow: "#008000",
};

const MARIO_COLORS = {
  hat: "#f80000",
  skin: "#fcb080",
  overalls: "#0058f8",
};

const GOOMBA_COLORS = {
  body: "#a04000",
  eyes: "#000000",
};

const COIN_COLORS = {
  outer: "#f8b800",
  inner: "#f8d878",
};

function drawSprite(ctx: Ctx2D, sprite: number[][], x: number, y: number, scale: number, colors: string[]): void {
  for (let row = 0; row < sprite.length; row++) {
    for (let col = 0; col < sprite[row].length; col++) {
      const pixel = sprite[row][col];
      if (pixel !== 0) {
        ctx.fillStyle = colors[pixel - 1] || "#ff00ff";
        ctx.fillRect(x + col * scale, y + row * scale, scale, scale);
      }
    }
  }
}

function drawMario(ctx: Ctx2D, x: number, y: number): void {
  const colors = [MARIO_COLORS.hat, MARIO_COLORS.skin, MARIO_COLORS.overalls];
  drawSprite(ctx, MARIO_SPRITE, x, y, 4, colors);
}

function drawGoomba(ctx: Ctx2D, x: number, y: number): void {
  const colors = [GOOMBA_COLORS.body, GOOMBA_COLORS.eyes];
  drawSprite(ctx, GOOMBA_SPRITE, x, y, 3, colors);
}

function drawCoin(ctx: Ctx2D, x: number, y: number): void {
  const colors = [COIN_COLORS.outer, COIN_COLORS.inner];
  drawSprite(ctx, COIN_SPRITE, x, y, 2, colors);
}

function drawPipe(ctx: Ctx2D, x: number, height: number): void {
  const pipeTop = GROUND_Y - height;
  // Pipe body.
  ctx.fillStyle = PIPE_COLORS.body;
  ctx.fillRect(x, pipeTop + 10, PIPE_WIDTH, height - 10);
  // Pipe top (wider).
  ctx.fillStyle = PIPE_COLORS.top;
  ctx.fillRect(x - 4, pipeTop, PIPE_WIDTH + 8, 16);
  // Shadow.
  ctx.fillStyle = PIPE_COLORS.shadow;
  ctx.fillRect(x + PIPE_WIDTH - 8, pipeTop + 10, 8, height - 10);
}

function drawGap(ctx: Ctx2D, x: number, width: number): void {
  // Draw a dark gap (void).
  ctx.fillStyle = "#1a1a2e";
  ctx.fillRect(x, GROUND_Y, width, WORLD_HEIGHT - GROUND_Y);
}

function drawGround(ctx: Ctx2D): void {
  // Ground.
  ctx.fillStyle = "#8b4513";
  ctx.fillRect(0, GROUND_Y, WORLD_WIDTH, WORLD_HEIGHT - GROUND_Y);
  // Grass top.
  ctx.fillStyle = "#228b22";
  ctx.fillRect(0, GROUND_Y, WORLD_WIDTH, 8);
}

function drawSky(ctx: Ctx2D): void {
  // Sky gradient.
  ctx.fillStyle = "#5c94fc";
  ctx.fillRect(0, 0, WORLD_WIDTH, GROUND_Y);
  // Clouds (simple rectangles).
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(100, 50, 60, 20);
  ctx.fillRect(120, 40, 40, 20);
  ctx.fillRect(400, 80, 80, 25);
  ctx.fillRect(420, 70, 50, 25);
  ctx.fillRect(650, 60, 70, 22);
  ctx.fillRect(670, 50, 45, 22);
}

export function render(ctx: Ctx2D, state: GameState): void {
  // Draw sky and ground.
  drawSky(ctx);
  drawGround(ctx);

  // Draw gaps.
  for (const gap of state.gaps) {
    const screenX = gap.x - state.scroll_offset;
    if (screenX > -gap.width && screenX < WORLD_WIDTH) {
      drawGap(ctx, screenX, gap.width);
    }
  }

  // Draw pipes.
  for (const pipe of state.pipes) {
    const screenX = pipe.x - state.scroll_offset;
    if (screenX > -PIPE_WIDTH && screenX < WORLD_WIDTH) {
      drawPipe(ctx, screenX, pipe.height);
    }
  }

  // Draw coins.
  for (const coin of state.coins) {
    if (coin.collected) continue;
    const screenX = coin.x - state.scroll_offset;
    if (screenX > -16 && screenX < WORLD_WIDTH) {
      drawCoin(ctx, screenX, coin.y);
    }
  }

  // Draw enemies.
  for (const enemy of state.enemies) {
    const screenX = enemy.x - state.scroll_offset;
    if (screenX > -ENEMY_WIDTH && screenX < WORLD_WIDTH) {
      drawGoomba(ctx, screenX, enemy.y);
    }
  }

  // Draw Mario.
  drawMario(ctx, state.mario_x, state.mario_y);

  // Draw score.
  ctx.fillStyle = "#ffffff";
  ctx.font = "bold 24px 'Inter', sans-serif";
  ctx.textAlign = "left";
  ctx.textBaseline = "top";
  ctx.fillText(`Score: ${state.score}`, 20, 20);
  ctx.fillText(`Speed: ${state.speed.toFixed(1)}`, 20, 50);
}

// ─── UI wiring (browser only) ────────────────────────────────────────────────

const BEST_KEY = "rustic_universe.mario.best";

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
    if (state.game_over) return;

    if (code === "Space" || code === "ArrowUp" || code === "KeyW") {
      e.preventDefault();
      jump(state);
    }
  }

  document.addEventListener("keydown", onKey);
  showOverlay("Mario Runner", "Press any key to start");

  function frame(): void {
    if (started && !state.game_over) {
      update(state);
    }

    render(ctx, state);
    scoreEl.textContent = String(state.score);
    bestEl.textContent = String(best);

    if (state.game_over && !gameOverShown) {
      gameOverShown = true;
      showOverlay("Game Over", `Score ${state.score} — press R to restart`);
    }

    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}

if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}