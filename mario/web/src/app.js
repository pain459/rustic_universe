// src/app.ts
var WORLD_WIDTH = 800;
var WORLD_HEIGHT = 400;
var GROUND_Y = 350;
var MARIO_WIDTH = 16;
var MARIO_HEIGHT = 16;
var GRAVITY = 0.2;
var GRAVITY_RELEASED = 0.6;
var JUMP_VELOCITY = -5;
var TERMINAL_VELOCITY = 4;
var BASE_SPEED = 1.1;
var RUN_SPEED = 2.5;
var SPEED_INCREMENT = 0.05;
var MAX_SPEED = 4;
var COIN_VALUE = 100;
var ENEMY_WIDTH = 16;
var ENEMY_HEIGHT = 16;
var PIPE_WIDTH = 32;
var PIPE_MIN_HEIGHT = 32;
var PIPE_MAX_HEIGHT = 80;
var GAP_MIN_WIDTH = 48;
var GAP_MAX_WIDTH = 96;
var OBSTACLE_MIN_GAP = 200;
var OBSTACLE_MAX_GAP = 400;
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
  nextRange(min, max) {
    return min + this.nextF64() * (max - min);
  }
};
function newGame(seed) {
  const state = {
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
    next_obstacle_distance: 200
  };
  return state;
}
function reset(state) {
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
}
function jump(state) {
  if (state.on_ground && !state.game_over) {
    state.mario_velocity = JUMP_VELOCITY;
    state.on_ground = false;
    state.jump_held = true;
  }
}
function releaseJump(state) {
  state.jump_held = false;
}
function update(state) {
  if (state.game_over) return;
  state.speed = Math.min(state.speed + SPEED_INCREMENT / 60, MAX_SPEED);
  state.scroll_offset += state.speed;
  state.distance += state.speed;
  if (!state.on_ground) {
    const gravity = state.jump_held && state.mario_velocity < 0 ? GRAVITY : GRAVITY_RELEASED;
    state.mario_velocity += gravity;
    if (state.mario_velocity > TERMINAL_VELOCITY) {
      state.mario_velocity = TERMINAL_VELOCITY;
    }
    state.mario_y += state.mario_velocity;
  }
  if (state.mario_y > WORLD_HEIGHT) {
    state.game_over = true;
    return;
  }
  if (state.distance >= state.next_obstacle_distance) {
    spawnObstacle(state);
    state.next_obstacle_distance = state.distance + state.rng.nextRange(OBSTACLE_MIN_GAP, OBSTACLE_MAX_GAP);
  }
  for (const coin of state.coins) coin.x -= state.speed;
  for (const enemy of state.enemies) enemy.x -= state.speed;
  for (const pipe of state.pipes) pipe.x -= state.speed;
  for (const gap of state.gaps) gap.x -= state.speed;
  state.coins = state.coins.filter((c) => c.x > -50);
  state.enemies = state.enemies.filter((e) => e.x > -50);
  state.pipes = state.pipes.filter((p) => p.x > -50);
  state.gaps = state.gaps.filter((g) => g.x > -200);
  checkCollisions(state);
}
function spawnObstacle(state) {
  const obstacleType = state.rng.nextF64();
  const x = WORLD_WIDTH + 50;
  if (obstacleType < 0.4) {
    const height = state.rng.nextRange(PIPE_MIN_HEIGHT, PIPE_MAX_HEIGHT);
    state.pipes.push({ x, height });
  } else if (obstacleType < 0.7) {
    const width = state.rng.nextRange(GAP_MIN_WIDTH, GAP_MAX_WIDTH);
    state.gaps.push({ x, width });
  } else {
    state.enemies.push({
      x,
      y: GROUND_Y - ENEMY_HEIGHT,
      width: ENEMY_WIDTH,
      height: ENEMY_HEIGHT
    });
  }
  if (state.rng.nextF64() < 0.6) {
    const coinY = GROUND_Y - 80 - state.rng.nextRange(0, 40);
    state.coins.push({ x: x + 20, y: coinY, collected: false });
  }
}
function checkCollisions(state) {
  const marioLeft = state.mario_x;
  const marioRight = state.mario_x + MARIO_WIDTH;
  const marioTop = state.mario_y;
  const marioBottom = state.mario_y + MARIO_HEIGHT;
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
  for (const pipe of state.pipes) {
    const pipeLeft = pipe.x;
    const pipeRight = pipe.x + PIPE_WIDTH;
    const pipeTop = GROUND_Y - pipe.height;
    if (marioRight > pipeLeft && marioLeft < pipeRight && marioBottom > pipeTop) {
      state.game_over = true;
      return;
    }
  }
  for (const gap of state.gaps) {
    const gapLeft = gap.x;
    const gapRight = gap.x + gap.width;
    if (marioRight > gapLeft && marioLeft < gapRight && state.on_ground) {
      state.on_ground = false;
      state.mario_velocity = 0;
    }
  }
  const overGap = state.gaps.some((gap) => {
    const gapLeft = gap.x;
    const gapRight = gap.x + gap.width;
    return marioRight > gapLeft && marioLeft < gapRight;
  });
  if (!state.on_ground && !overGap && state.mario_y >= GROUND_Y - MARIO_HEIGHT) {
    state.mario_y = GROUND_Y - MARIO_HEIGHT;
    state.mario_velocity = 0;
    state.on_ground = true;
  }
}
var MARIO_SPRITE = [
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [0, 2, 2, 2, 1, 1, 2, 0],
  [0, 2, 1, 2, 1, 1, 2, 0],
  [0, 2, 2, 2, 1, 1, 2, 0],
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [1, 1, 0, 1, 1, 0, 1, 1]
];
var GOOMBA_SPRITE = [
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [1, 1, 2, 1, 1, 2, 1, 1],
  [1, 1, 1, 1, 1, 1, 1, 1],
  [1, 1, 1, 1, 1, 1, 1, 1],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 0, 0, 1, 1, 0]
];
var COIN_SPRITE = [
  [0, 0, 1, 1, 1, 1, 0, 0],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [1, 1, 1, 2, 2, 1, 1, 1],
  [1, 1, 2, 2, 2, 2, 1, 1],
  [1, 1, 2, 2, 2, 2, 1, 1],
  [1, 1, 1, 2, 2, 1, 1, 1],
  [0, 1, 1, 1, 1, 1, 1, 0],
  [0, 0, 1, 1, 1, 1, 0, 0]
];
var PIPE_COLORS = {
  top: "#00a800",
  body: "#00d800",
  shadow: "#008000"
};
var MARIO_COLORS = {
  hat: "#f80000",
  skin: "#fcb080",
  overalls: "#0058f8"
};
var GOOMBA_COLORS = {
  body: "#a04000",
  eyes: "#000000"
};
var COIN_COLORS = {
  outer: "#f8b800",
  inner: "#f8d878"
};
function drawSprite(ctx, sprite, x, y, scale, colors) {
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
function drawMario(ctx, x, y) {
  const colors = [MARIO_COLORS.hat, MARIO_COLORS.skin, MARIO_COLORS.overalls];
  drawSprite(ctx, MARIO_SPRITE, x, y, 4, colors);
}
function drawGoomba(ctx, x, y) {
  const colors = [GOOMBA_COLORS.body, GOOMBA_COLORS.eyes];
  drawSprite(ctx, GOOMBA_SPRITE, x, y, 3, colors);
}
function drawCoin(ctx, x, y) {
  const colors = [COIN_COLORS.outer, COIN_COLORS.inner];
  drawSprite(ctx, COIN_SPRITE, x, y, 2, colors);
}
function drawPipe(ctx, x, height) {
  const pipeTop = GROUND_Y - height;
  ctx.fillStyle = PIPE_COLORS.body;
  ctx.fillRect(x, pipeTop + 10, PIPE_WIDTH, height - 10);
  ctx.fillStyle = PIPE_COLORS.top;
  ctx.fillRect(x - 4, pipeTop, PIPE_WIDTH + 8, 16);
  ctx.fillStyle = PIPE_COLORS.shadow;
  ctx.fillRect(x + PIPE_WIDTH - 8, pipeTop + 10, 8, height - 10);
}
function drawGap(ctx, x, width) {
  ctx.fillStyle = "#1a1a2e";
  ctx.fillRect(x, GROUND_Y, width, WORLD_HEIGHT - GROUND_Y);
}
function drawGround(ctx) {
  ctx.fillStyle = "#8b4513";
  ctx.fillRect(0, GROUND_Y, WORLD_WIDTH, WORLD_HEIGHT - GROUND_Y);
  ctx.fillStyle = "#228b22";
  ctx.fillRect(0, GROUND_Y, WORLD_WIDTH, 8);
}
function drawSky(ctx) {
  ctx.fillStyle = "#5c94fc";
  ctx.fillRect(0, 0, WORLD_WIDTH, GROUND_Y);
  ctx.fillStyle = "#ffffff";
  ctx.fillRect(100, 50, 60, 20);
  ctx.fillRect(120, 40, 40, 20);
  ctx.fillRect(400, 80, 80, 25);
  ctx.fillRect(420, 70, 50, 25);
  ctx.fillRect(650, 60, 70, 22);
  ctx.fillRect(670, 50, 45, 22);
}
function render(ctx, state) {
  drawSky(ctx);
  drawGround(ctx);
  for (const gap of state.gaps) {
    const screenX = gap.x - state.scroll_offset;
    if (screenX > -gap.width && screenX < WORLD_WIDTH) {
      drawGap(ctx, screenX, gap.width);
    }
  }
  for (const pipe of state.pipes) {
    const screenX = pipe.x - state.scroll_offset;
    if (screenX > -PIPE_WIDTH && screenX < WORLD_WIDTH) {
      drawPipe(ctx, screenX, pipe.height);
    }
  }
  for (const coin of state.coins) {
    if (coin.collected) continue;
    const screenX = coin.x - state.scroll_offset;
    if (screenX > -16 && screenX < WORLD_WIDTH) {
      drawCoin(ctx, screenX, coin.y);
    }
  }
  for (const enemy of state.enemies) {
    const screenX = enemy.x - state.scroll_offset;
    if (screenX > -ENEMY_WIDTH && screenX < WORLD_WIDTH) {
      drawGoomba(ctx, screenX, enemy.y);
    }
  }
  drawMario(ctx, state.mario_x, state.mario_y);
  ctx.fillStyle = "#ffffff";
  ctx.font = "bold 24px 'Inter', sans-serif";
  ctx.textAlign = "left";
  ctx.textBaseline = "top";
  ctx.fillText(`Score: ${state.score}`, 20, 20);
  ctx.fillText(`Speed: ${state.speed.toFixed(1)}`, 20, 50);
}
var BEST_KEY = "rustic_universe.mario.best";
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
    if (code === "Space" || code === "ArrowUp" || code === "KeyW") {
      e.preventDefault();
      jump(state);
    }
  }
  document.addEventListener("keydown", onKey);
  showOverlay("Mario Runner", "Press any key to start");
  function frame() {
    if (started && !state.game_over) {
      update(state);
    }
    render(ctx, state);
    scoreEl.textContent = String(state.score);
    bestEl.textContent = String(best);
    if (state.game_over && !gameOverShown) {
      gameOverShown = true;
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
  BASE_SPEED,
  COIN_VALUE,
  ENEMY_HEIGHT,
  ENEMY_WIDTH,
  GAP_MAX_WIDTH,
  GAP_MIN_WIDTH,
  GRAVITY,
  GRAVITY_RELEASED,
  GROUND_Y,
  JUMP_VELOCITY,
  MARIO_HEIGHT,
  MARIO_WIDTH,
  MAX_SPEED,
  OBSTACLE_MAX_GAP,
  OBSTACLE_MIN_GAP,
  PIPE_MAX_HEIGHT,
  PIPE_MIN_HEIGHT,
  PIPE_WIDTH,
  RUN_SPEED,
  SPEED_INCREMENT,
  TERMINAL_VELOCITY,
  WORLD_HEIGHT,
  WORLD_WIDTH,
  Xorshift128Plus,
  jump,
  newGame,
  releaseJump,
  render,
  reset,
  update
};
