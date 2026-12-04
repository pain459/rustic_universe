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

// Parallax background layers (far → near). Each scrolls at a fraction of
// PIPE_SPEED and wraps at its own period.
export const PARALLAX = [
  { speed: 0.15, period: 260, color: "#243447", y: 120, h: 200 }, // far hills
  { speed: 0.35, period: 180, color: "#2c4257", y: 200, h: 160 }, // mid hills
  { speed: 0.6, period: 120, color: "#33506b", y: 280, h: 120 }, // near bushes
];

// ─── Medal tiers ─────────────────────────────────────────────────────────────

export type Medal = "none" | "bronze" | "silver" | "gold" | "platinum";

export const MEDAL_INFO: Record<Medal, { label: string; color: string }> = {
  none: { label: "None", color: "#8b949e" },
  bronze: { label: "Bronze", color: "#cd7f32" },
  silver: { label: "Silver", color: "#c0c0c0" },
  gold: { label: "Gold", color: "#ffd700" },
  platinum: { label: "Platinum", color: "#e5e4e2" },
};

export function medalForScore(score: number): Medal {
  if (score < 10) return "none";
  if (score < 20) return "bronze";
  if (score < 30) return "silver";
  if (score < 40) return "gold";
  return "platinum";
}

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
  /** Total world distance scrolled (px); drives the parallax background. */
  scroll: number;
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

// ─── Sound (Web Audio, synthesized — no asset files) ─────────────────────────

export class Sound {
  private ctx: AudioContext | null = null;
  private master: GainNode | null = null;
  muted = false;

  /** Lazily create the AudioContext (must follow a user gesture). */
  private ensure(): AudioContext | null {
    if (typeof window === "undefined" || !("AudioContext" in window)) return null;
    if (!this.ctx) {
      const Ctor =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext?: typeof AudioContext })
          .webkitAudioContext;
      if (!Ctor) return null;
      this.ctx = new Ctor();
      this.master = this.ctx.createGain();
      this.master.gain.value = 0.5;
      this.master.connect(this.ctx.destination);
    }
    if (this.ctx.state === "suspended") void this.ctx.resume();
    return this.ctx;
  }

  private tone(
    freq: number,
    dur: number,
    type: OscillatorType,
    gain: number,
    slideTo?: number,
  ): void {
    if (this.muted) return;
    const ctx = this.ensure();
    if (!ctx || !this.master) return;
    const t0 = ctx.currentTime;
    const osc = ctx.createOscillator();
    const g = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(freq, t0);
    if (slideTo !== undefined) {
      osc.frequency.exponentialRampToValueAtTime(Math.max(1, slideTo), t0 + dur);
    }
    g.gain.setValueAtTime(gain, t0);
    g.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
    osc.connect(g);
    g.connect(this.master);
    osc.start(t0);
    osc.stop(t0 + dur);
  }

  flap(): void {
    this.tone(520, 0.09, "triangle", 0.35, 720);
  }

  score(): void {
    this.tone(880, 0.08, "square", 0.25);
    // A short second blip for a "ding-ding".
    setTimeout(() => this.tone(1180, 0.08, "square", 0.22), 70);
  }

  hit(): void {
    this.tone(200, 0.25, "sawtooth", 0.4, 60);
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
    scroll: 0,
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
  s.scroll = 0;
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
  s.scroll += PIPE_SPEED * DT;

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

  // Parallax hill layers (far → near), tiled and offset by the world scroll.
  for (const layer of PARALLAX) {
    const offset = -((s.scroll * layer.speed) % layer.period);
    ctx.fillStyle = layer.color;
    for (let x = offset - layer.period; x < WIDTH + layer.period; x += layer.period) {
      // A simple rounded hill: a wide, flat-topped bump per period.
      const cx = x + layer.period / 2;
      ctx.beginPath();
      ctx.arc(cx, layer.y + layer.h, layer.period / 2, Math.PI, Math.PI * 2);
      ctx.fill();
    }
  }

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
  const medalEl = document.getElementById("medal") as HTMLSpanElement | null;

  const sound = new Sound();
  let state = newGame();
  let acc = 0;
  let last = performance.now();
  let lastScore = 0;
  let wasDead = false;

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
    sound.flap();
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
    } else if (e.code === "KeyM") {
      sound.muted = !sound.muted;
    }
  }

  function restart(): void {
    const best = state.best;
    state = newGame();
    state.best = best;
    acc = 0;
    lastScore = 0;
    wasDead = false;
    if (medalEl) medalEl.hidden = true;
    showOverlay("Flappy Bird", "Click or press Space to flap");
  }

  function showGameOver(): void {
    const medal = medalForScore(state.score);
    const info = MEDAL_INFO[medal];
    if (medalEl) {
      medalEl.textContent = info.label;
      medalEl.style.color = info.color;
      medalEl.hidden = medal === "none";
    }
    showOverlay(
      "Game Over",
      `Score ${state.score} · ${info.label} — press R or click to restart`,
    );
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

    // Sound cues + game-over overlay, both on the death transition.
    if (state.score > lastScore) sound.score();
    lastScore = state.score;
    if (state.phase === "dead" && !wasDead) {
      sound.hit();
      showGameOver();
    }
    wasDead = state.phase === "dead";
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
