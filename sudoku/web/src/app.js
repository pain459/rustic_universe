// src/app.ts
var DIFFICULTIES = {
  easy: { label: "Easy", clues: 40 },
  medium: { label: "Medium", clues: 32 },
  hard: { label: "Hard", clues: 26 },
  expert: { label: "Expert", clues: 22 }
};
var Xorshift128Plus = class {
  s0;
  s1;
  constructor() {
    const now = Math.floor(Date.now());
    const pid = Math.floor(Math.random() * 2147483647);
    let s0 = now * 2654435769 >>> 0;
    let s1 = pid * 2246822507 + 369238006 >>> 0;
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
  nextBelow(bound) {
    if (bound === 0) return 0;
    const b = bound;
    const limit = Math.floor(4294967295 / b) * b;
    for (; ; ) {
      const r = this.nextU32();
      if (r < limit) return r % b;
    }
  }
  shuffle(items) {
    for (let i = items.length - 1; i > 0; i--) {
      const j = this.nextBelow(i + 1);
      [items[i], items[j]] = [items[j], items[i]];
    }
  }
};
var rowOf = (cell) => Math.floor(cell / 9);
var colOf = (cell) => cell % 9;
var boxOf = (cell) => Math.floor(rowOf(cell) / 3) * 3 + Math.floor(colOf(cell) / 3);
function countSolutions(grid, maxSolutions) {
  const rows = new Array(9).fill(0);
  const cols = new Array(9).fill(0);
  const boxes = new Array(9).fill(0);
  for (let i = 0; i < 81; i++) {
    const v = grid[i];
    if (v !== 0) {
      const bit = 1 << v - 1;
      rows[rowOf(i)] |= bit;
      cols[colOf(i)] |= bit;
      boxes[boxOf(i)] |= bit;
    }
  }
  let cell = 0;
  while (cell < 81 && grid[cell] !== 0) cell++;
  let count = 0;
  const solveInner = (c) => {
    let n = c;
    while (n < 81 && grid[n] !== 0) n++;
    if (n >= 81) {
      count++;
      return count >= maxSolutions;
    }
    const r = rowOf(n);
    const col = colOf(n);
    const b = boxOf(n);
    let bits = ~(rows[r] | cols[col] | boxes[b]) & 511;
    while (bits !== 0) {
      const bit = bits & -bits;
      bits ^= bit;
      const val = Math.log2(bit) + 1;
      grid[n] = val;
      rows[r] |= bit;
      cols[col] |= bit;
      boxes[b] |= bit;
      if (solveInner(n + 1)) {
        grid[n] = 0;
        rows[r] ^= bit;
        cols[col] ^= bit;
        boxes[b] ^= bit;
        return true;
      }
      grid[n] = 0;
      rows[r] ^= bit;
      cols[col] ^= bit;
      boxes[b] ^= bit;
    }
    return false;
  };
  solveInner(cell);
  return count;
}
function solveGrid(grid) {
  const g = [...grid];
  const rows = new Array(9).fill(0);
  const cols = new Array(9).fill(0);
  const boxes = new Array(9).fill(0);
  for (let i = 0; i < 81; i++) {
    const v = g[i];
    if (v !== 0) {
      const bit = 1 << v - 1;
      const r = rowOf(i);
      const c = colOf(i);
      const b = boxOf(i);
      if ((rows[r] & bit) !== 0 || (cols[c] & bit) !== 0 || (boxes[b] & bit) !== 0) {
        return null;
      }
      rows[r] |= bit;
      cols[c] |= bit;
      boxes[b] |= bit;
    }
  }
  let cell = 0;
  while (cell < 81 && g[cell] !== 0) cell++;
  const solveInplace = (c) => {
    let n = c;
    while (n < 81 && g[n] !== 0) n++;
    if (n >= 81) return true;
    const r = rowOf(n);
    const col = colOf(n);
    const b = boxOf(n);
    let bits = ~(rows[r] | cols[col] | boxes[b]) & 511;
    while (bits !== 0) {
      const bit = bits & -bits;
      bits ^= bit;
      const val = Math.log2(bit) + 1;
      g[n] = val;
      rows[r] |= bit;
      cols[col] |= bit;
      boxes[b] |= bit;
      if (solveInplace(n + 1)) return true;
      g[n] = 0;
      rows[r] ^= bit;
      cols[col] ^= bit;
      boxes[b] ^= bit;
    }
    return false;
  };
  return solveInplace(cell) ? g : null;
}
function validate(grid) {
  const errors = [];
  for (let i = 0; i < 81; i++) {
    if (grid[i] === 0) {
      errors.push(`Cell (${rowOf(i) + 1}, ${colOf(i) + 1}) is empty`);
    }
  }
  if (errors.length > 0) {
    return { valid: false, errors };
  }
  for (let r = 0; r < 9; r++) {
    const seen = /* @__PURE__ */ new Set();
    for (let c = 0; c < 9; c++) {
      const v = grid[r * 9 + c];
      if (seen.has(v)) {
        errors.push(`Row ${r + 1} has duplicate ${v}`);
      }
      seen.add(v);
    }
  }
  for (let c = 0; c < 9; c++) {
    const seen = /* @__PURE__ */ new Set();
    for (let r = 0; r < 9; r++) {
      const v = grid[r * 9 + c];
      if (seen.has(v)) {
        errors.push(`Column ${c + 1} has duplicate ${v}`);
      }
      seen.add(v);
    }
  }
  for (let br = 0; br < 3; br++) {
    for (let bc = 0; bc < 3; bc++) {
      const seen = /* @__PURE__ */ new Set();
      for (let dr = 0; dr < 3; dr++) {
        for (let dc = 0; dc < 3; dc++) {
          const v = grid[(br * 3 + dr) * 9 + (bc * 3 + dc)];
          if (seen.has(v)) {
            errors.push(`Box (${br + 1},${bc + 1}) has duplicate ${v}`);
          }
          seen.add(v);
        }
      }
    }
  }
  return { valid: errors.length === 0, errors };
}
function generateFullGrid(rng) {
  const grid = new Array(81).fill(0);
  for (const boxIdx of [0, 4, 8]) {
    const nums = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    rng.shuffle(nums);
    const br = Math.floor(boxIdx / 3) * 3;
    const bc = boxIdx % 3 * 3;
    for (let dr = 0; dr < 3; dr++) {
      for (let dc = 0; dc < 3; dc++) {
        grid[(br + dr) * 9 + (bc + dc)] = nums[dr * 3 + dc];
      }
    }
  }
  const rows = new Array(9).fill(0);
  const cols = new Array(9).fill(0);
  const boxes = new Array(9).fill(0);
  for (let i = 0; i < 81; i++) {
    const v = grid[i];
    if (v !== 0) {
      const bit = 1 << v - 1;
      rows[rowOf(i)] |= bit;
      cols[colOf(i)] |= bit;
      boxes[boxOf(i)] |= bit;
    }
  }
  const fill = (c) => {
    let n = c;
    while (n < 81 && grid[n] !== 0) n++;
    if (n >= 81) return true;
    const r = rowOf(n);
    const col = colOf(n);
    const b = boxOf(n);
    let bits = ~(rows[r] | cols[col] | boxes[b]) & 511;
    while (bits !== 0) {
      const bit = bits & -bits;
      bits ^= bit;
      grid[n] = Math.log2(bit) + 1;
      rows[r] |= bit;
      cols[col] |= bit;
      boxes[b] |= bit;
      if (fill(n + 1)) return true;
      grid[n] = 0;
      rows[r] ^= bit;
      cols[col] ^= bit;
      boxes[b] ^= bit;
    }
    return false;
  };
  let cell = 0;
  while (cell < 81 && grid[cell] !== 0) cell++;
  fill(cell);
  return grid;
}
function generate(difficulty) {
  const rng = new Xorshift128Plus();
  const targetClues = DIFFICULTIES[difficulty].clues;
  for (; ; ) {
    const solution = generateFullGrid(rng);
    const puzzle2 = [...solution];
    const cells = Array.from({ length: 81 }, (_, i) => i);
    rng.shuffle(cells);
    let clueCount = 81;
    for (const cell of cells) {
      if (clueCount <= targetClues) break;
      const saved = puzzle2[cell];
      puzzle2[cell] = 0;
      const test = [...puzzle2];
      const solutions = countSolutions(test, 2);
      if (solutions === 1) {
        clueCount--;
      } else {
        puzzle2[cell] = saved;
      }
    }
    const actualClues = puzzle2.filter((v) => v !== 0).length;
    if (actualClues <= targetClues) {
      return { grid: puzzle2, solution, difficulty };
    }
  }
}
var currentDifficulty = "easy";
var puzzle = null;
var userGrid = [];
var selectedCell = -1;
var mistakes = 0;
function newGame(difficulty) {
  currentDifficulty = difficulty;
  puzzle = generate(difficulty);
  userGrid = [...puzzle.grid];
  selectedCell = -1;
  mistakes = 0;
  renderGrid();
  updateStatus();
}
function renderGrid() {
  const board = document.getElementById("board");
  if (!board) return;
  board.innerHTML = "";
  for (let r = 0; r < 9; r++) {
    for (let c = 0; c < 9; c++) {
      const i = r * 9 + c;
      const cell = document.createElement("div");
      cell.className = "cell";
      cell.dataset.cell = String(i);
      if (c % 3 === 2 && c !== 8) cell.classList.add("border-right");
      if (r % 3 === 2 && r !== 8) cell.classList.add("border-bottom");
      const isGiven = puzzle !== null && puzzle.grid[i] !== 0;
      const value = userGrid[i];
      if (value !== 0) {
        cell.textContent = String(value);
        if (isGiven) {
          cell.classList.add("given");
        } else {
          cell.classList.add("user");
          if (puzzle !== null && value !== puzzle.solution[i]) {
            cell.classList.add("wrong");
          }
        }
      }
      if (i === selectedCell) {
        cell.classList.add("selected");
      }
      if (selectedCell >= 0) {
        const sr = rowOf(selectedCell);
        const sc = colOf(selectedCell);
        const sb = boxOf(selectedCell);
        if (r === sr || c === sc || boxOf(i) === sb) {
          cell.classList.add("peer");
        }
      }
      cell.addEventListener("click", () => {
        selectedCell = i;
        renderGrid();
      });
      board.appendChild(cell);
    }
  }
}
function updateStatus() {
  const status = document.getElementById("status");
  if (!status || !puzzle) return;
  const clues = puzzle.grid.filter((v) => v !== 0).length;
  const filled = userGrid.filter((v) => v !== 0).length;
  const empty = 81 - filled;
  let text = `${DIFFICULTIES[currentDifficulty].label} \xB7 ${clues} clues \xB7 ${empty} empty`;
  if (empty === 0) {
    const result = validate(userGrid);
    if (result.valid) {
      text = "Solved! \u{1F389}";
    } else {
      text = `Complete but invalid (${result.errors.length} errors)`;
    }
  }
  status.textContent = text;
}
function placeValue(val) {
  if (selectedCell < 0 || !puzzle) return;
  if (puzzle.grid[selectedCell] !== 0) return;
  userGrid[selectedCell] = val;
  if (val !== 0 && val !== puzzle.solution[selectedCell]) {
    mistakes++;
  }
  renderGrid();
  updateStatus();
}
function buildNumberPad(container) {
  for (let n = 1; n <= 9; n++) {
    const btn = document.createElement("button");
    btn.className = "num-btn";
    btn.textContent = String(n);
    btn.addEventListener("click", () => placeValue(n));
    container.appendChild(btn);
  }
  const erase = document.createElement("button");
  erase.className = "num-btn erase";
  erase.textContent = "\u232B";
  erase.title = "Erase";
  erase.addEventListener("click", () => placeValue(0));
  container.appendChild(erase);
}
function init() {
  const diffTabs = document.getElementById("diff-tabs");
  const numPad = document.getElementById("num-pad");
  const newGameBtn = document.getElementById("new-game");
  const solveBtn = document.getElementById("solve");
  const checkBtn = document.getElementById("check");
  const resultMsg = document.getElementById("result-msg");
  for (const [key, info] of Object.entries(DIFFICULTIES)) {
    const btn = document.createElement("button");
    btn.className = "diff-tab" + (key === currentDifficulty ? " active" : "");
    btn.textContent = info.label;
    btn.dataset.difficulty = key;
    btn.addEventListener("click", () => {
      currentDifficulty = key;
      diffTabs.querySelectorAll(".diff-tab").forEach((t) => t.classList.remove("active"));
      btn.classList.add("active");
      resultMsg.textContent = "";
      newGame(currentDifficulty);
    });
    diffTabs.appendChild(btn);
  }
  buildNumberPad(numPad);
  newGameBtn.addEventListener("click", () => {
    resultMsg.textContent = "";
    newGame(currentDifficulty);
  });
  solveBtn.addEventListener("click", () => {
    if (!puzzle) return;
    userGrid = [...puzzle.solution];
    resultMsg.textContent = "Solution revealed.";
    renderGrid();
    updateStatus();
  });
  checkBtn.addEventListener("click", () => {
    if (!puzzle) return;
    const result = validate(userGrid);
    if (userGrid.some((v) => v === 0)) {
      const empty = userGrid.filter((v) => v === 0).length;
      resultMsg.textContent = `${empty} cells still empty.`;
    } else if (result.valid) {
      resultMsg.textContent = "Correct! Well done. \u{1F389}";
    } else {
      resultMsg.textContent = `${result.errors.length} error(s): ${result.errors.slice(0, 3).join("; ")}${result.errors.length > 3 ? "\u2026" : ""}`;
    }
  });
  document.addEventListener("keydown", (e) => {
    if (selectedCell < 0) return;
    if (e.key >= "1" && e.key <= "9") {
      placeValue(parseInt(e.key, 10));
    } else if (e.key === "Backspace" || e.key === "Delete" || e.key === "0") {
      placeValue(0);
    } else if (e.key.startsWith("Arrow")) {
      e.preventDefault();
      let r = rowOf(selectedCell);
      let c = colOf(selectedCell);
      if (e.key === "ArrowUp") r = Math.max(0, r - 1);
      else if (e.key === "ArrowDown") r = Math.min(8, r + 1);
      else if (e.key === "ArrowLeft") c = Math.max(0, c - 1);
      else if (e.key === "ArrowRight") c = Math.min(8, c + 1);
      selectedCell = r * 9 + c;
      renderGrid();
    }
  });
  newGame(currentDifficulty);
}
if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}
export {
  DIFFICULTIES,
  Xorshift128Plus,
  boxOf,
  colOf,
  countSolutions,
  generate,
  generateFullGrid,
  rowOf,
  solveGrid,
  validate
};
