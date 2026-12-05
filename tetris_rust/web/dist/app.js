(() => {
  // src/app.ts
  var COLS = 10;
  var ROWS = 20;
  var PIECE_COUNT = 7;
  var Xorshift128Plus = class {
    s0;
    s1;
    constructor(seed) {
      const v = seed ?? BigInt(Date.now() * 1e6);
      this.s0 = v === 0n ? 0x9e3779b97f4a7c15n : v;
      this.s1 = this.s0 * 0x85ebca6bn;
      for (let i = 0; i < 16; i++) {
        this.nextU64();
      }
    }
    nextU64() {
      let x = this.s0;
      let y = this.s1;
      this.s0 = y;
      y ^= y << 23n;
      y ^= y >> 17n;
      y ^= x ^ x >> 26n;
      this.s1 = y + this.s0 & 0xffffffffffffffffn;
      return this.s1;
    }
    nextF64() {
      const top53 = Number(this.nextU64() >> 11n);
      const denom = Math.pow(2, 53);
      return top53 / denom;
    }
  };
  var PIECE_TYPES = ["I", "O", "T", "S", "Z", "J", "L"];
  function pieceTypeFromIndex(idx) {
    return PIECE_TYPES[idx] ?? "I";
  }
  function pieceTypeToIndex(kind) {
    return PIECE_TYPES.indexOf(kind);
  }
  function pieceShape(kind, rot) {
    const r = rot % 4;
    switch (kind) {
      case "I":
        return [
          [[0, 0, 0, 0], [1, 1, 1, 1], [0, 0, 0, 0], [0, 0, 0, 0]],
          [[0, 0, 1, 0], [0, 0, 1, 0], [0, 0, 1, 0], [0, 0, 1, 0]],
          [[0, 0, 0, 0], [0, 0, 0, 0], [1, 1, 1, 1], [0, 0, 0, 0]],
          [[0, 1, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0]]
        ][r];
      case "O":
        return [[0, 1, 1, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
      case "T":
        return [
          [[0, 1, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
          [[0, 1, 0, 0], [0, 1, 1, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
          [[0, 0, 0, 0], [1, 1, 1, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
          [[0, 1, 0, 0], [1, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]]
        ][r];
      case "S":
        return [
          [[0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
          [[0, 1, 0, 0], [0, 1, 1, 0], [0, 0, 1, 0], [0, 0, 0, 0]],
          [[0, 0, 0, 0], [0, 1, 1, 0], [1, 1, 0, 0], [0, 0, 0, 0]],
          [[1, 0, 0, 0], [1, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]]
        ][r];
      case "Z":
        return [
          [[1, 1, 0, 0], [0, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
          [[0, 0, 1, 0], [0, 1, 1, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
          [[0, 0, 0, 0], [1, 1, 0, 0], [0, 1, 1, 0], [0, 0, 0, 0]],
          [[0, 1, 0, 0], [1, 1, 0, 0], [1, 0, 0, 0], [0, 0, 0, 0]]
        ][r];
      case "J":
        return [
          [[1, 0, 0, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
          [[0, 1, 1, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
          [[0, 0, 0, 0], [1, 1, 1, 0], [0, 0, 1, 0], [0, 0, 0, 0]],
          [[0, 1, 0, 0], [0, 1, 0, 0], [1, 1, 0, 0], [0, 0, 0, 0]]
        ][r];
      case "L":
        return [
          [[0, 0, 1, 0], [1, 1, 1, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
          [[0, 1, 0, 0], [0, 1, 0, 0], [0, 1, 1, 0], [0, 0, 0, 0]],
          [[0, 0, 0, 0], [1, 1, 1, 0], [1, 0, 0, 0], [0, 0, 0, 0]],
          [[1, 1, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]]
        ][r];
    }
  }
  function createGameState(rng) {
    const state = {
      board: Array.from({ length: ROWS }, () => Array(COLS).fill(0)),
      current: null,
      hold: null,
      holdUsed: false,
      next: "I",
      score: 0,
      lines: 0,
      level: 1,
      gravityAcc: 0,
      lockAcc: 0,
      rng: rng ?? new Xorshift128Plus()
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
    state.holdUsed = false;
    state.lockAcc = 0;
  }
  function drawNextPiece(state) {
    const idx = Math.floor(state.rng.nextF64() * PIECE_COUNT);
    return pieceTypeFromIndex(Math.min(idx, PIECE_COUNT - 1));
  }
  function canPlace(board, piece) {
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
  function place(board, piece) {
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
  function clearLines(board) {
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
    for (let row = 0; row <= writeRow; row++) {
      board[row] = Array(COLS).fill(0);
    }
    return cleared;
  }
  function lineScore(lines) {
    switch (lines) {
      case 1:
        return 100;
      case 2:
        return 300;
      case 3:
        return 500;
      case 4:
        return 800;
      default:
        return 0;
    }
  }
  function moveLeft(state) {
    if (state.current) {
      const piece = { ...state.current, col: state.current.col - 1 };
      if (canPlace(state.board, piece)) {
        state.current = piece;
      }
    }
  }
  function moveRight(state) {
    if (state.current) {
      const piece = { ...state.current, col: state.current.col + 1 };
      if (canPlace(state.board, piece)) {
        state.current = piece;
      }
    }
  }
  function moveDown(state) {
    if (state.current) {
      const piece = { ...state.current, row: state.current.row + 1 };
      if (canPlace(state.board, piece)) {
        state.current = piece;
      }
    }
  }
  function rotateCW(state) {
    if (state.current) {
      const piece = { ...state.current, rot: (state.current.rot + 1) % 4 };
      if (canPlace(state.board, piece)) {
        state.current = piece;
      }
    }
  }
  function hardDrop(state) {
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
  function holdPiece(state) {
    if (state.holdUsed || !state.current) {
      return;
    }
    const current = state.current;
    if (state.hold) {
      state.current = {
        kind: state.hold,
        rot: 0,
        row: 0,
        col: Math.floor((COLS - 4) / 2)
      };
      state.hold = current.kind;
    } else {
      state.hold = current.kind;
      spawnPiece(state);
    }
    state.holdUsed = true;
  }
  function lockPiece(state, piece) {
    place(state.board, piece);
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
  function gravityDelay(level) {
    const delay = Math.max(1, 48 - (level - 1));
    return delay;
  }
  function step(state) {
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
  function isGameOver(state) {
    return state.current === null;
  }
  var COLORS = {
    0: "#000000",
    // Empty
    1: "#00ffff",
    // I - Cyan
    2: "#ffff00",
    // O - Yellow
    3: "#a020f0",
    // T - Purple
    4: "#00ff00",
    // S - Green
    5: "#ff0000",
    // Z - Red
    6: "#0000ff",
    // J - Blue
    7: "#ffa500"
    // L - Orange
  };
  function renderGame(canvas, state) {
    const ctx = canvas.getContext("2d");
    if (!ctx)
      return;
    const cellSize = canvas.width / COLS;
    ctx.fillStyle = "#000000";
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    for (let row = 0; row < ROWS; row++) {
      for (let col = 0; col < COLS; col++) {
        const cell = state.board[row][col];
        if (cell !== 0) {
          ctx.fillStyle = COLORS[cell];
          ctx.fillRect(col * cellSize, row * cellSize, cellSize - 1, cellSize - 1);
        }
      }
    }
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
  function renderPiece(canvas, kind) {
    const ctx = canvas.getContext("2d");
    if (!ctx)
      return;
    ctx.fillStyle = "#000000";
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    if (!kind)
      return;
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
  function updateUI(state) {
    document.getElementById("score").textContent = state.score.toString();
    document.getElementById("lines").textContent = state.lines.toString();
    document.getElementById("level").textContent = state.level.toString();
  }
  var gameState = createGameState();
  var lastTime = 0;
  var accumulator = 0;
  var STEP_TIME = 1e3 / 60;
  function gameLoop(timestamp) {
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
  function render() {
    const gameCanvas = document.getElementById("game-canvas");
    const nextCanvas = document.getElementById("next-canvas");
    const holdCanvas = document.getElementById("hold-canvas");
    renderGame(gameCanvas, gameState);
    renderPiece(nextCanvas, gameState.next);
    renderPiece(holdCanvas, gameState.hold);
    updateUI(gameState);
  }
  function handleKeyDown(event) {
    if (isGameOver(gameState)) {
      if (event.key === "Enter" || event.key === " ") {
        newGame();
      }
      return;
    }
    switch (event.key) {
      case "ArrowLeft":
        moveLeft(gameState);
        break;
      case "ArrowRight":
        moveRight(gameState);
        break;
      case "ArrowDown":
        moveDown(gameState);
        break;
      case "ArrowUp":
        rotateCW(gameState);
        break;
      case " ":
        event.preventDefault();
        hardDrop(gameState);
        break;
      case "c":
      case "C":
        holdPiece(gameState);
        break;
    }
    render();
  }
  function newGame() {
    gameState = createGameState();
    render();
  }
  document.addEventListener("DOMContentLoaded", () => {
    document.addEventListener("keydown", handleKeyDown);
    document.getElementById("new-game").addEventListener("click", newGame);
    requestAnimationFrame(gameLoop);
  });
})();
//# sourceMappingURL=app.js.map
