// src/app.ts
var WIDTH = 400;
var HEIGHT = 600;
var DT = 1 / 120;
var GRAVITY = 1400;
var FLAP_VY = -380;
var MAX_FALL = 700;
var BIRD_X = 100;
var BIRD_R = 12;
var PIPE_W = 64;
var GAP = 160;
var PIPE_SPACING = 220;
var PIPE_SPEED = 160;
var GAP_MIN = 120;
var GAP_MAX = HEIGHT - 120;
var GROUND_H = 80;
var PARALLAX = [
  { speed: 0.15, period: 260, color: "#243447", y: 120, h: 200 },
  // far hills
  { speed: 0.35, period: 180, color: "#2c4257", y: 200, h: 160 },
  // mid hills
  { speed: 0.6, period: 120, color: "#33506b", y: 280, h: 120 }
  // near bushes
];
var MEDAL_INFO = {
  none: { label: "None", color: "#8b949e" },
  bronze: { label: "Bronze", color: "#cd7f32" },
  silver: { label: "Silver", color: "#c0c0c0" },
  gold: { label: "Gold", color: "#ffd700" },
  platinum: { label: "Platinum", color: "#e5e4e2" }
};
function medalForScore(score) {
  if (score < 10) return "none";
  if (score < 20) return "bronze";
  if (score < 30) return "silver";
  if (score < 40) return "gold";
  return "platinum";
}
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
  /** Float in [0, 1). */
  nextF64() {
    const hi = this.nextU32();
    const lo = this.nextU32();
    return (hi * 1048576 + (lo >>> 11)) / 4503599627370496;
  }
};
var Sound = class {
  ctx = null;
  master = null;
  muted = false;
  /** Lazily create the AudioContext (must follow a user gesture). */
  ensure() {
    if (typeof window === "undefined" || !("AudioContext" in window)) return null;
    if (!this.ctx) {
      const Ctor = window.AudioContext || window.webkitAudioContext;
      if (!Ctor) return null;
      this.ctx = new Ctor();
      this.master = this.ctx.createGain();
      this.master.gain.value = 0.5;
      this.master.connect(this.ctx.destination);
    }
    if (this.ctx.state === "suspended") void this.ctx.resume();
    return this.ctx;
  }
  tone(freq, dur, type, gain, slideTo) {
    if (this.muted) return;
    const ctx = this.ensure();
    if (!ctx || !this.master) return;
    const t0 = ctx.currentTime;
    const osc = ctx.createOscillator();
    const g = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(freq, t0);
    if (slideTo !== void 0) {
      osc.frequency.exponentialRampToValueAtTime(Math.max(1, slideTo), t0 + dur);
    }
    g.gain.setValueAtTime(gain, t0);
    g.gain.exponentialRampToValueAtTime(1e-4, t0 + dur);
    osc.connect(g);
    g.connect(this.master);
    osc.start(t0);
    osc.stop(t0 + dur);
  }
  flap() {
    this.tone(520, 0.09, "triangle", 0.35, 720);
  }
  score() {
    this.tone(880, 0.08, "square", 0.25);
    setTimeout(() => this.tone(1180, 0.08, "square", 0.22), 70);
  }
  hit() {
    this.tone(200, 0.25, "sawtooth", 0.4, 60);
  }
};
function newGame(seed) {
  return {
    phase: "ready",
    bird: { y: HEIGHT / 2, vy: 0 },
    pipes: [],
    score: 0,
    best: 0,
    spawn_acc: 0,
    scroll: 0,
    rng: new Xorshift128Plus(seed)
  };
}
function reset(s) {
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
function flap(s) {
  if (s.phase === "ready") {
    s.phase = "playing";
    s.bird.vy = FLAP_VY;
  } else if (s.phase === "playing") {
    s.bird.vy = FLAP_VY;
  }
}
function step(s) {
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
function checkCollision(s) {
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
function clampBird(s) {
  if (s.bird.y < BIRD_R) {
    s.bird.y = BIRD_R;
    if (s.bird.vy < 0) s.bird.vy = 0;
  }
}
var COL = {
  sky: "#1a2233",
  skyBottom: "#0f1626",
  ground: "#2d4a22",
  groundTop: "#3a5f2e",
  pipe: "#3a7d44",
  pipeEdge: "#2d5f34",
  bird: "#f5c542",
  birdWing: "#e0a82e",
  birdEye: "#1a1a1a",
  text: "#ffffff"
};
function render(ctx, s) {
  const g = ctx.createLinearGradient(0, 0, 0, HEIGHT);
  g.addColorStop(0, COL.sky);
  g.addColorStop(1, COL.skyBottom);
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, WIDTH, HEIGHT);
  for (const layer of PARALLAX) {
    const offset = -(s.scroll * layer.speed % layer.period);
    ctx.fillStyle = layer.color;
    for (let x = offset - layer.period; x < WIDTH + layer.period; x += layer.period) {
      const cx = x + layer.period / 2;
      ctx.beginPath();
      ctx.arc(cx, layer.y + layer.h, layer.period / 2, Math.PI, Math.PI * 2);
      ctx.fill();
    }
  }
  for (const p of s.pipes) {
    const gapTop = p.gap_y - GAP / 2;
    const gapBot = p.gap_y + GAP / 2;
    ctx.fillStyle = COL.pipe;
    ctx.fillRect(p.x, 0, PIPE_W, gapTop);
    ctx.fillStyle = COL.pipeEdge;
    ctx.fillRect(p.x, gapTop - 16, PIPE_W, 16);
    ctx.fillStyle = COL.pipe;
    ctx.fillRect(p.x, gapBot, PIPE_W, HEIGHT - GROUND_H - gapBot);
    ctx.fillStyle = COL.pipeEdge;
    ctx.fillRect(p.x, gapBot, PIPE_W, 16);
  }
  ctx.fillStyle = COL.ground;
  ctx.fillRect(0, HEIGHT - GROUND_H, WIDTH, GROUND_H);
  ctx.fillStyle = COL.groundTop;
  ctx.fillRect(0, HEIGHT - GROUND_H, WIDTH, 6);
  const by = s.bird.y;
  ctx.fillStyle = COL.bird;
  ctx.beginPath();
  ctx.arc(BIRD_X, by, BIRD_R, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = COL.birdWing;
  ctx.beginPath();
  ctx.ellipse(BIRD_X - 3, by + 2, 6, 4, -0.4, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = COL.birdEye;
  ctx.beginPath();
  ctx.arc(BIRD_X + 5, by - 3, 2.5, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = COL.text;
  ctx.font = "bold 48px -apple-system, sans-serif";
  ctx.textAlign = "center";
  ctx.fillText(String(s.score), WIDTH / 2, 70);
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
  const medalEl = document.getElementById("medal");
  const sound = new Sound();
  let state = newGame();
  let acc = 0;
  let last = performance.now();
  let lastScore = 0;
  let wasDead = false;
  function showOverlay(title, msg) {
    overlayTitle.textContent = title;
    overlayMsg.textContent = msg;
    overlay.classList.remove("hidden");
  }
  function hideOverlay() {
    overlay.classList.add("hidden");
  }
  function onInput() {
    if (state.phase === "dead") {
      return;
    }
    flap(state);
    sound.flap();
    if (state.phase === "playing") hideOverlay();
  }
  function onKey(e) {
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
  function restart() {
    const best = state.best;
    state = newGame();
    state.best = best;
    acc = 0;
    lastScore = 0;
    wasDead = false;
    if (medalEl) medalEl.hidden = true;
    showOverlay("Flappy Bird", "Click or press Space to flap");
  }
  function showGameOver() {
    const medal = medalForScore(state.score);
    const info = MEDAL_INFO[medal];
    if (medalEl) {
      medalEl.textContent = info.label;
      medalEl.style.color = info.color;
      medalEl.hidden = medal === "none";
    }
    showOverlay(
      "Game Over",
      `Score ${state.score} \xB7 ${info.label} \u2014 press R or click to restart`
    );
  }
  canvas.addEventListener("pointerdown", () => {
    if (state.phase === "dead") restart();
    else onInput();
  });
  document.addEventListener("keydown", onKey);
  showOverlay("Flappy Bird", "Click or press Space to flap");
  function frame(now) {
    const dt = Math.min((now - last) / 1e3, 0.1);
    last = now;
    acc += dt;
    while (acc >= DT) {
      step(state);
      clampBird(state);
      acc -= DT;
    }
    render(ctx, state);
    scoreEl.textContent = String(state.score);
    bestEl.textContent = String(state.best);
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
export {
  BIRD_R,
  BIRD_X,
  DT,
  FLAP_VY,
  GAP,
  GAP_MAX,
  GAP_MIN,
  GRAVITY,
  GROUND_H,
  HEIGHT,
  MAX_FALL,
  MEDAL_INFO,
  PARALLAX,
  PIPE_SPACING,
  PIPE_SPEED,
  PIPE_W,
  Sound,
  WIDTH,
  Xorshift128Plus,
  checkCollision,
  clampBird,
  flap,
  medalForScore,
  newGame,
  reset,
  step
};
