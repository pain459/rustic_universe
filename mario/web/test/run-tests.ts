import {
  newGame,
  reset,
  jump,
  update,
  Xorshift128Plus,
  WORLD_WIDTH,
  WORLD_HEIGHT,
  GROUND_Y,
  MARIO_WIDTH,
  MARIO_HEIGHT,
  GRAVITY,
  JUMP_VELOCITY,
  BASE_SPEED,
  MAX_SPEED,
  COIN_VALUE,
  ENEMY_WIDTH,
  ENEMY_HEIGHT,
  PIPE_WIDTH,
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

// ── Constants ──

console.log("constants:");
assertEq("WORLD_WIDTH", WORLD_WIDTH, 800);
assertEq("WORLD_HEIGHT", WORLD_HEIGHT, 400);
assertEq("GROUND_Y", GROUND_Y, 350);
assertEq("MARIO_WIDTH", MARIO_WIDTH, 24);
assertEq("MARIO_HEIGHT", MARIO_HEIGHT, 32);
assertEq("GRAVITY", GRAVITY, 0.5);
assertEq("JUMP_VELOCITY", JUMP_VELOCITY, -12);
assertEq("BASE_SPEED", BASE_SPEED, 4);
assertEq("MAX_SPEED", MAX_SPEED, 12);
assertEq("COIN_VALUE", COIN_VALUE, 100);

// ── New game ──

console.log("new game:");
{
  const s = newGame(42);
  assertEq("starts on ground", s.on_ground, true);
  assertEq("mario_y", s.mario_y, GROUND_Y - MARIO_HEIGHT);
  assertEq("score 0", s.score, 0);
  assertEq("game_over false", s.game_over, false);
  assertEq("speed", s.speed, BASE_SPEED);
}

// ── Jump ──

console.log("jump:");
{
  const s = newGame(42);
  jump(s);
  assertEq("not on ground", s.on_ground, false);
  assert("velocity negative", s.mario_velocity < 0);
}

console.log("jump only when on ground:");
{
  const s = newGame(42);
  jump(s);
  const v1 = s.mario_velocity;
  jump(s); // Should not jump again.
  assertEq("velocity unchanged", s.mario_velocity, v1);
}

// ── Gravity ──

console.log("gravity:");
{
  const s = newGame(42);
  jump(s);
  const initialY = s.mario_y;
  for (let i = 0; i < 5; i++) update(s);
  // After 5 frames, Mario should still be ascending or at peak.
  assert("ascending or at peak", s.mario_y <= initialY || s.mario_velocity < 0);
}

console.log("mario lands after jump:");
{
  const s = newGame(42);
  jump(s);
  for (let i = 0; i < 60; i++) update(s);
  assertEq("on ground", s.on_ground, true);
  assertEq("mario_y", s.mario_y, GROUND_Y - MARIO_HEIGHT);
}

// ── Speed ──

console.log("speed:");
{
  const s = newGame(42);
  const initialSpeed = s.speed;
  for (let i = 0; i < 120; i++) update(s);
  assert("speed increased", s.speed > initialSpeed);
  assert("speed capped", s.speed <= MAX_SPEED);
}

// ── Obstacles ──

console.log("obstacles spawn:");
{
  const s = newGame(42);
  for (let i = 0; i < 300; i++) update(s);
  const hasObstacles = s.pipes.length > 0 || s.enemies.length > 0 || s.gaps.length > 0;
  assert("has obstacles", hasObstacles);
}

// ── Coins ──

console.log("coins:");
{
  const s = newGame(42);
  // Manually add a coin in Mario's path.
  s.coins.push({ x: s.mario_x + 10, y: s.mario_y, collected: false });
  update(s);
  assertEq("score", s.score, COIN_VALUE);
  assertEq("coin collected", s.coins[0].collected, true);
}

// ── Collisions ──

console.log("enemy collision:");
{
  const s = newGame(42);
  // Manually add an enemy in Mario's path.
  s.enemies.push({
    x: s.mario_x,
    y: s.mario_y,
    width: ENEMY_WIDTH,
    height: ENEMY_HEIGHT,
  });
  update(s);
  assertEq("game_over", s.game_over, true);
}

console.log("pipe collision:");
{
  const s = newGame(42);
  // Manually add a pipe in Mario's path.
  s.pipes.push({ x: s.mario_x, height: 50 });
  update(s);
  assertEq("game_over", s.game_over, true);
}

console.log("falling into gap:");
{
  const s = newGame(42);
  // Manually add a gap under Mario.
  s.gaps.push({ x: s.mario_x - 10, width: 100 });
  for (let i = 0; i < 200; i++) update(s);
  assertEq("game_over", s.game_over, true);
}

// ── Reset ──

console.log("reset:");
{
  const s = newGame(42);
  s.score = 1000;
  s.distance = 500;
  reset(s);
  assertEq("score 0", s.score, 0);
  assertEq("distance 0", s.distance, 0);
  assertEq("on ground", s.on_ground, true);
  assertEq("game_over false", s.game_over, false);
}

// ── Determinism ──

console.log("determinism:");
{
  const a = newGame(999);
  const b = newGame(999);
  for (let i = 0; i < 100; i++) {
    update(a);
    update(b);
  }
  assertEq("same score", a.score, b.score);
  assertEq("same distance", a.distance, b.distance);
  assertEq("same pipes", a.pipes.length, b.pipes.length);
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

console.log(`\n${passed} passed, ${failed} failed`);
if (failed > 0) process.exit(1);