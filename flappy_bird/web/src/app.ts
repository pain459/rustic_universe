// ─── Flappy Bird Engine (TypeScript mirror of Rust) ──────────────────────────
// Mirrors the Rust engine in src/lib.rs. Same constants, same xorshift128+
// PRNG, same fixed-timestep logic, so a given seed produces the same pipe
// sequence in both languages.

// ─── Constants ───────────────────────────────────────────────────────────────

export const WIDTH = 400;
export const HEIGHT = 600;
export const DT = 1 / 120;
export const GRAVITY = 1400;
export const FLAP_VY = -380;
export const MAX_FALL = 700;
export const BIRD_X = 100;
export const BIRD_R = 12;
export const PIPE_W = 64;
export const GAP = 160;
export const PIPE_SPACING = 220;
export const PIPE_SPEED = 160;
export const GAP_MIN = 120;
export const GAP_MAX = HEIGHT - 120;
export const GROUND_H = 80;

// ─── Types ───────────────────────────────────────────────────────────────────

export type Phase = "ready" | "playing" | "dead";

export interface Pipe {
  x: number;
  gap_y: number;
  scored: boolean;
}

export interface Bird {
  y: number;
  vy: number;
}

export interface GameState {
  phase: Phase;
  bird: Bird;
  pipes: Pipe[];
  score: number;
  best: number;
  spawn_acc: number;
  rng: Xorshift128Plus;
}

// ─── PRNG (xorshift128+) ─────────────────────────────────────────────────────

export class Xorshift128Plus {
  private s0: number;
  private s1: number;

  constructor(seed?: number) {
    // 32-bit seed material (JS numbers are doubles; keep values < 2^53)
    const now = Math.floor(Date.now());
    const pid = Math.floor(Math.random() * 0x7fffffff);
    let s0 = (now * 0x9e3779b9) >>> 0;
    let s1 = (pid * 0x85ebca6b + 0x16021ff6) >>> 0;
    if (seed !== undefined) {
      // Explicit seed: derive both halves from it.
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

  /** Float in [0, 1). */
  nextF64(): number {
    // Two 32-bit halves combined into a 53-bit mantissa.
    const hi = this.nextU32();
    const lo = this.nextU32();
    return (hi * 0x100000 + (lo >>> 11)) / 0x10000000000000;
  }
}

// ─── Game logic ──────────────────────────────────────────────────────────────

export function newGame(seed?: number): GameState {
  return {
    phase: "ready",
    bird: { y: HEIGHT / 2, vy: 0 },
    pipes: [],
    score: 0,
    best: 0,
    spawn_acc: 0,
    rng: new Xorshift128Plus(seed),
  };
}

export function reset(s: GameState): void {
  const best = s.best;
  const rng = s.rng;
  const fresh = newGame();
  s.phase = fresh.phase;
  s.bird = fresh.bird;
  s.pipes = [];
  s.score = 0;
  s.best = best;
  s.spawn_acc = 0;
  s.rng = rng;
}

export function flap(s: GameState): void {
  if (s.phase === "ready") {
    s.phase = "playing";
    s.bird.vy = FLAP_VY;
  } else if (s.phase === "playing") {
    s.bird.vy = FLAP_VY;
  }
  // dead: ignored
}

export function step(s: GameState): void {
  if (s.phase === "ready") {
    s.bird.y = HEIGHT / 2 + Math.sin(s.spawn_acc) * 8;
    s.spawn_acc += DT;
    return;
  }
  if (s.phase === "dead") {
    if (s.bird.y < HEIGHT - GROUND_H - BIRD_R) {
      s.bird.vy = Math.min(s.bird.vy + GRAVITY * DT, MAX_FALL);
      s.bird.y = Math.min(s.bird.y + s.bird.vy * DT, HEIGHT - GROUND_H - BIRD_R);
    }
    return;
  }
  // playing
  s.bird.vy = Math.min(s.bird.vy + GRAVITY * DT, MAX_FALL);
  s.bird.y += s.bird.vy * DT;

  s.spawn_acc += PIPE_SPEED * DT;
  if (s.spawn_acc >= PIPE_SPACING) {
    s.spawn_acc -= PIPE_SPACING;
    const gap_y = GAP_MIN + s.rng.nextF64() * (GAP_MAX - GAP_MIN);
    s.pipes.push({ x: WIDTH + PIPE_W, gap_y, scored: false });
  }

  for (const p of s.pipes) p.x -= PIPE_SPEED * DT;

  for (const p of s.pipes) {
    if (!p.scored && p.x + PIPE_W < BIRD_X) {
      p.scored = true;
      s.score += 1;
      if (s.score > s.best) s.best = s.score;
    }
  }

  s.pipes = s.pipes.filter((p) => p.x + PIPE_W > -PIPE_W);

  if (checkCollision(s)) {
    s.phase = "dead";
  }
}

export function checkCollision(s: GameState): boolean {
  const bx = BIRD_X;
  const by = s.bird.y;
  const r = BIRD_R;
  if (by + r >= HEIGHT - GROUND_H) return true;
  for (const p of s.pipes) {
    if (bx + r < p.x || bx - r > p.x + PIPE_W) continue;
    const gapTop = p.gap_y - GAP / 2;
    const gapBot = p.gap_y + GAP / 2;
    if (by - r < gapTop || by + r > gapBot) return true;
  }
  return false;
}

export function clampBird(s: GameState): void {
  if (s.bird.y < BIRD_R) {
    s.bird.y = BIRD_R;
    if (s.bird.vy < 0) s.bird.vy = 0;
  }
}

// ─── Canvas renderer ─────────────────────────────────────────────────────────

const COL = {
  sky: "#1a2233",
  skyBottom: "#0f1626",
  ground: "#2d4a22",
  groundTop: "#3a5f2e",
  pipe: "#3a7d44",
  pipeEdge: "#2d5f34",
  bird: "#f5c542",
  birdWing: "#e0a82e",
  birdEye: "#1a1a1a",
  text: "#ffffff",
};

// Minimal 2D context surface we actually use, so the module has no
// dependency on the DOM `CanvasRenderingContext2D` type (keeps the engine
// importable in Node for tests).
type Ctx2D = {
  createLinearGradient(x0: number, y0: number, x1: number, y1: number): {
    addColorStop(offset: number, color: string): void;
  };
  fillRect(x: number, y: number, w: number, h: number): void;
  beginPath(): void;
  arc(x: number, y: number, r: number, a0: number, a1: number): void;
  ellipse(
    x: number,
    y: number,
    rx: number,
    ry: number,
    rot: number,
    a0: number,
    a1: number,
  ): void;
  fill(): void;
  fillText(text: string, x: number, y: number): void;
  fillStyle: string;
  font: string;
  textAlign: string;
};

function render(
  ctx: Ctx2D,
  s: GameState,
): void {
  // Sky gradient.
  const g = ctx.createLinearGradient(0, 0, 0, HEIGHT);
  g.addColorStop(0, COL.sky);
  g.addColorStop(1, COL.skyBottom);
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, WIDTH, HEIGHT);

  // Pipes.
  for (const p of s.pipes) {
    const gapTop = p.gap_y - GAP / 2;
    const gapBot = p.gap_y + GAP / 2;
    // Top pipe.
    ctx.fillStyle = COL.pipe;
    ctx.fillRect(p.x, 0, PIPE_W, gapTop);
    ctx.fillStyle = COL.pipeEdge;
    ctx.fillRect(p.x, gapTop - 16, PIPE_W, 16);
    // Bottom pipe.
    ctx.fillStyle = COL.pipe;
    ctx.fillRect(p.x, gapBot, PIPE_W, HEIGHT - GROUND_H - gapBot);
    ctx.fillStyle = COL.pipeEdge;
    ctx.fillRect(p.x, gapBot, PIPE_W, 16);
  }

  // Ground.
  ctx.fillStyle = COL.ground;
  ctx.fillRect(0, HEIGHT - GROUND_H, WIDTH, GROUND_H);
  ctx.fillStyle = COL.groundTop;
  ctx.fillRect(0, HEIGHT - GROUND_H, WIDTH, 6);

  // Bird.
  const by = s.bird.y;
  ctx.fillStyle = COL.bird;
  ctx.beginPath();
  ctx.arc(BIRD_X, by, BIRD_R, 0, Math.PI * 2);
  ctx.fill();
  // Wing.
  ctx.fillStyle = COL.birdWing;
  ctx.beginPath();
  ctx.ellipse(BIRD_X - 3, by + 2, 6, 4, -0.4, 0, Math.PI * 2);
  ctx.fill();
  // Eye.
  ctx.fillStyle = COL.birdEye;
  ctx.beginPath();
  ctx.arc(BIRD_X + 5, by - 3, 2.5, 0, Math.PI * 2);
  ctx.fill();

  // Score (large, top-center).
  ctx.fillStyle = COL.text;
  ctx.font = "bold 48px -apple-system, sans-serif";
  ctx.textAlign = "center";
  ctx.fillText(String(s.score), WIDTH / 2, 70);
}

// ─── UI wiring (browser only) ────────────────────────────────────────────────

function init(): void {
  const canvas = document.getElementById("game") as HTMLCanvasElement;
  const ctx = canvas.getContext("2d");
  if (!ctx) return;

  const scoreEl = document.getElementById("score") as HTMLSpanElement;
  const bestEl = document.getElementById("best") as HTMLSpanElement;
  const overlay = document.getElementById("overlay") as HTMLDivElement;
  const overlayTitle = document.getElementById("overlay-title") as HTMLDivElement;
  const overlayMsg = document.getElementById("overlay-msg") as HTMLParagraphElement;

  let state = newGame();
  let acc = 0;
  let last = performance.now();

  function showOverlay(title: string, msg: string): void {
    overlayTitle.textContent = title;
    overlayMsg.textContent = msg;
    overlay.classList.remove("hidden");
  }
  function hideOverlay(): void {
    overlay.classList.add("hidden");
  }

  function onInput(): void {
    if (state.phase === "dead") {
      // Require R or a click to restart; a stray flap shouldn't instantly restart.
      return;
    }
    flap(state);
    if (state.phase === "playing") hideOverlay();
  }

  function onKey(e: KeyboardEvent): void {
    if (e.code === "Space" || e.code === "ArrowUp" || e.code === "KeyW") {
      e.preventDefault();
      if (state.phase === "dead") {
        restart();
      } else {
        onInput();
      }
    } else if (e.code === "KeyR") {
      restart();
    }
  }

  function restart(): void {
    const best = state.best;
    state = newGame();
    state.best = best;
    acc = 0;
    showOverlay("Flappy Bird", "Click or press Space to flap");
  }

  canvas.addEventListener("pointerdown", () => {
    if (state.phase === "dead") restart();
    else onInput();
  });
  document.addEventListener("keydown", onKey);

  // Initial overlay.
  showOverlay("Flappy Bird", "Click or press Space to flap");

  function frame(now: number): void {
    const dt = Math.min((now - last) / 1000, 0.1); // clamp long frames
    last = now;
    acc += dt;
    // Fixed-timestep accumulation.
    while (acc >= DT) {
      step(state);
      clampBird(state);
      acc -= DT;
    }
    render(ctx, state);
    scoreEl.textContent = String(state.score);
    bestEl.textContent = String(state.best);

    if (state.phase === "dead") {
      showOverlay("Game Over", `Score ${state.score} — press R or click to restart`);
    }
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}

if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}

// (Functions above are already `export`ed at their definitions; the Ctx2D
// type is exported via `export type` below for consumers.)
export type { Ctx2D };
