import {
  newGame,
  reset,
  flap,
  step,
  clampBird,
  checkCollision,
  Xorshift128Plus,
  WIDTH,
  HEIGHT,
  DT,
  GRAVITY,
  FLAP_VY,
  MAX_FALL,
  BIRD_X,
  BIRD_R,
  PIPE_W,
  GAP,
  PIPE_SPACING,
  PIPE_SPEED,
  GAP_MIN,
  GAP_MAX,
  GROUND_H,
  PARALLAX,
  MEDAL_INFO,
  medalForScore,
  type GameState,
  type Pipe,
  type Medal,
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

const near = (a: number, b: number, eps = 1e-9): boolean => Math.abs(a - b) < eps;

function stateWithSeed(seed: number): GameState {
  return newGame(seed);
}

/** Run a state for `steps` ticks, auto-flapping to keep the bird alive. */
function runAlive(s: GameState, steps: number): void {
  if (s.phase === "ready") flap(s);
  for (let i = 0; i < steps; i++) {
    if (s.phase === "playing" && s.bird.vy > 0 && s.bird.y > HEIGHT / 2 + 40) {
      flap(s);
    }
    step(s);
    clampBird(s);
    if (s.phase !== "playing") break;
  }
}

// ── Constants ──

console.log("constants:");
assertEq("WIDTH", WIDTH, 400);
assertEq("HEIGHT", HEIGHT, 600);
assertEq("DT", DT, 1 / 120);
assertEq("GRAVITY", GRAVITY, 1400);
assertEq("FLAP_VY", FLAP_VY, -380);
assertEq("MAX_FALL", MAX_FALL, 700);
assertEq("BIRD_X", BIRD_X, 100);
assertEq("BIRD_R", BIRD_R, 12);
assertEq("PIPE_W", PIPE_W, 64);
assertEq("GAP", GAP, 160);
assertEq("PIPE_SPACING", PIPE_SPACING, 220);
assertEq("PIPE_SPEED", PIPE_SPEED, 160);
assertEq("GAP_MIN", GAP_MIN, 120);
assertEq("GAP_MAX", GAP_MAX, HEIGHT - 120);
assertEq("GROUND_H", GROUND_H, 80);

// ── New game ──

console.log("new game:");
{
  const s = stateWithSeed(42);
  assertEq("starts ready", s.phase, "ready");
  assertEq("score 0", s.score, 0);
  assertEq("no pipes", s.pipes.length, 0);
  assert("bird centered", near(s.bird.y, HEIGHT / 2));
}

// ── Flap ──

console.log("flap:");
{
  const s = stateWithSeed(42);
  assertEq("ready before", s.phase, "ready");
  flap(s);
  assertEq("playing after", s.phase, "playing");
  assert("vy = FLAP_VY", near(s.bird.vy, FLAP_VY));
}

// ── Gravity ──

console.log("gravity:");
{
  const s = stateWithSeed(42);
  flap(s);
  for (let i = 0; i < 30; i++) {
    step(s);
    clampBird(s);
  }
  const yMid = s.bird.y;
  for (let i = 0; i < 30; i++) {
    step(s);
    clampBird(s);
    if (s.phase !== "playing") break;
  }
  assert("bird falls after flap decays", s.bird.y > yMid);
}

// ── Fall to ground ──

console.log("fall to ground:");
{
  const s = stateWithSeed(42);
  flap(s);
  for (let i = 0; i < 1200; i++) {
    if (s.phase === "dead") break;
    step(s);
    clampBird(s);
  }
  assertEq("dies on ground", s.phase, "dead");
}

// ── Pipes spawn & scroll ──

console.log("pipes:");
{
  const s = stateWithSeed(42);
  flap(s);
  for (let i = 0; i < 240; i++) {
    step(s);
    clampBird(s);
    if (s.phase !== "playing") break;
  }
  if (s.phase === "playing") {
    assert("pipes spawned", s.pipes.length > 0);
    for (const p of s.pipes) {
      assert("pipe x in range", p.x <= WIDTH + PIPE_W + 1 && p.x > -PIPE_W * 2);
    }
  }
}

// ── Gap bounds ──

console.log("gap bounds:");
{
  const rng = new Xorshift128Plus(1234);
  let ok = true;
  for (let i = 0; i < 100; i++) {
    const gapY = GAP_MIN + rng.nextF64() * (GAP_MAX - GAP_MIN);
    if (gapY < GAP_MIN - 1e-9 || gapY > GAP_MAX + 1e-9) ok = false;
  }
  assert("gap_y within bounds", ok);
}

// ── Scoring ──

console.log("scoring:");
{
  const s = stateWithSeed(42);
  s.phase = "playing";
  s.bird = { y: 300, vy: 0 };
  s.pipes.push({ x: BIRD_X - PIPE_W - 1, gap_y: 300, scored: false } as Pipe);
  const before = s.score;
  step(s);
  assertEq("score increments", s.score, before + 1);
}

// ── Collision: pipe ──

console.log("collision pipe:");
{
  const s = stateWithSeed(42);
  s.phase = "playing";
  s.bird = { y: 500, vy: 0 };
  s.pipes.push({ x: BIRD_X, gap_y: 100, scored: false } as Pipe);
  step(s);
  assertEq("pipe kills", s.phase, "dead");
}

// ── Collision: ground ──

console.log("collision ground:");
{
  const s = stateWithSeed(42);
  s.phase = "playing";
  s.bird = { y: HEIGHT - GROUND_H - BIRD_R + 5, vy: 100 };
  s.pipes = [];
  step(s);
  assertEq("ground kills", s.phase, "dead");
}

// ── Reset keeps best ──

console.log("reset:");
{
  const s = stateWithSeed(42);
  s.best = 7;
  s.score = 3;
  reset(s);
  assertEq("ready after reset", s.phase, "ready");
  assertEq("score 0", s.score, 0);
  assertEq("best kept", s.best, 7);
  assertEq("no pipes", s.pipes.length, 0);
}

// ── Flap in dead ignored ──

console.log("flap in dead:");
{
  const s = stateWithSeed(42);
  s.phase = "dead";
  const vyBefore = s.bird.vy;
  flap(s);
  assertEq("still dead", s.phase, "dead");
  assert("vy unchanged", near(s.bird.vy, vyBefore));
}

// ── Determinism ──

console.log("determinism:");
{
  const a = stateWithSeed(999);
  const b = stateWithSeed(999);
  runAlive(a, 600);
  runAlive(b, 600);
  assertEq("same pipe count", a.pipes.length, b.pipes.length);
  assert("pipes spawned", a.pipes.length > 0);
  let same = true;
  for (let i = 0; i < a.pipes.length; i++) {
    if (!near(a.pipes[i].gap_y, b.pipes[i].gap_y)) same = false;
  }
  assert("same gap_y sequence", same);
}

// ── Different seeds differ ──

console.log("different seeds:");
{
  const a = stateWithSeed(1);
  const b = stateWithSeed(2);
  runAlive(a, 600);
  runAlive(b, 600);
  let same = a.pipes.length === b.pipes.length;
  if (same) {
    for (let i = 0; i < a.pipes.length; i++) {
      if (!near(a.pipes[i].gap_y, b.pipes[i].gap_y)) {
        same = false;
        break;
      }
    }
  }
  assert("different layouts", !same);
}

// ── Max fall cap ──

console.log("max fall:");
{
  const s = stateWithSeed(42);
  s.phase = "playing";
  s.bird = { y: 100, vy: 0 };
  s.pipes = [];
  for (let i = 0; i < 600; i++) {
    step(s);
    if (s.phase !== "playing") break;
  }
  if (s.phase === "playing") {
    assert("vy capped", s.bird.vy <= MAX_FALL + 1e-9);
  }
}

// ── Ceiling clamp ──

console.log("ceiling clamp:");
{
  const s = stateWithSeed(42);
  s.phase = "playing";
  s.bird = { y: 5, vy: -500 };
  s.pipes = [];
  step(s);
  clampBird(s);
  assert("bird below ceiling", s.bird.y >= BIRD_R - 1e-9);
}

// ── checkCollision direct ──

console.log("checkCollision:");
{
  const s = stateWithSeed(42);
  s.phase = "playing";
  s.bird = { y: 300, vy: 0 };
  s.pipes = [];
  assert("no collision in open sky", checkCollision(s) === false);
  s.bird = { y: HEIGHT - GROUND_H, vy: 0 };
  assert("ground collision", checkCollision(s) === true);
}

// ── Medal tiers ──

console.log("medals:");
{
  const tiers: Array<[number, Medal]> = [
    [0, "none"],
    [9, "none"],
    [10, "bronze"],
    [19, "bronze"],
    [20, "silver"],
    [29, "silver"],
    [30, "gold"],
    [39, "gold"],
    [40, "platinum"],
    [100, "platinum"],
  ];
  for (const [score, expected] of tiers) {
    assertEq(`medal for ${score}`, medalForScore(score), expected);
  }
  assertEq("bronze label", MEDAL_INFO.bronze.label, "Bronze");
  assertEq("gold color", MEDAL_INFO.gold.color, "#ffd700");
  assertEq("platinum color", MEDAL_INFO.platinum.color, "#e5e4e2");
}

// ── Parallax ──

console.log("parallax:");
{
  assert("three layers", PARALLAX.length === 3);
  // Speeds must increase far→near for a correct depth effect.
  assert(
    "layer speeds increase",
    PARALLAX[0].speed < PARALLAX[1].speed && PARALLAX[1].speed < PARALLAX[2].speed,
  );
  // The scroll counter advances while playing and resets on new games.
  const s = stateWithSeed(42);
  assertEq("scroll starts at 0", s.scroll, 0);
  flap(s);
  const before = s.scroll;
  step(s);
  assert("scroll advances while playing", s.scroll > before);
  const fresh = stateWithSeed(42);
  assertEq("scroll 0 in fresh game", fresh.scroll, 0);
}

console.log(`\n${passed} passed, ${failed} failed`);
if (failed > 0) process.exit(1);
