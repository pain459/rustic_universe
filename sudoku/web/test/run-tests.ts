import {
  generate,
  solveGrid,
  validate,
  countSolutions,
  generateFullGrid,
  Xorshift128Plus,
  DIFFICULTIES,
  rowOf,
  colOf,
  boxOf,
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

// ── Difficulty ──

console.log("difficulty:");
assertEq("easy clues", DIFFICULTIES.easy.clues, 40);
assertEq("medium clues", DIFFICULTIES.medium.clues, 32);
assertEq("hard clues", DIFFICULTIES.hard.clues, 26);
assertEq("expert clues", DIFFICULTIES.expert.clues, 22);
assertEq("easy label", DIFFICULTIES.easy.label, "Easy");
assertEq("expert label", DIFFICULTIES.expert.label, "Expert");

// ── Grid helpers ──

console.log("grid helpers:");
assertEq("rowOf(0)", rowOf(0), 0);
assertEq("colOf(0)", colOf(0), 0);
assertEq("boxOf(0)", boxOf(0), 0);
assertEq("rowOf(80)", rowOf(80), 8);
assertEq("colOf(80)", colOf(80), 8);
assertEq("boxOf(80)", boxOf(80), 8);
assertEq("rowOf(40)", rowOf(40), 4);
assertEq("colOf(40)", colOf(40), 4);
assertEq("boxOf(40)", boxOf(40), 4);

// ── Validation ──

const VALID_GRID = [
  5, 3, 4, 6, 7, 8, 9, 1, 2,
  6, 7, 2, 1, 9, 5, 3, 4, 8,
  1, 9, 8, 3, 4, 2, 5, 6, 7,
  8, 5, 9, 7, 6, 1, 4, 2, 3,
  4, 2, 6, 8, 5, 3, 7, 9, 1,
  7, 1, 3, 9, 2, 4, 8, 5, 6,
  9, 6, 1, 5, 3, 7, 2, 8, 4,
  2, 8, 7, 4, 1, 9, 6, 3, 5,
  3, 4, 5, 2, 8, 6, 1, 7, 9,
];

console.log("validation:");
{
  const result = validate(VALID_GRID);
  assert("valid grid passes", result.valid);
  assertEq("valid grid no errors", result.errors.length, 0);
}
{
  const result = validate(new Array(81).fill(0));
  assert("empty grid fails", !result.valid);
  assert("empty grid has errors", result.errors.length > 0);
}
{
  const grid = [...VALID_GRID];
  grid[8] = 5; // duplicate 5 in row 0
  const result = validate(grid);
  assert("row duplicate fails", !result.valid);
  assert("row duplicate error", result.errors.some((e) => e.includes("Row 1")));
}
{
  const grid = [...VALID_GRID];
  grid[0] = 6; // duplicate 6 in column 0
  const result = validate(grid);
  assert("column duplicate fails", !result.valid);
  assert("column duplicate error", result.errors.some((e) => e.includes("Column 1")));
}
{
  const grid = [...VALID_GRID];
  grid[2] = 5; // duplicate 5 in box (0,0)
  const result = validate(grid);
  assert("box duplicate fails", !result.valid);
  assert("box duplicate error", result.errors.some((e) => e.includes("Box")));
}

// ── Solver ──

console.log("solver:");
{
  const puzzle = [
    5, 3, 0, 0, 7, 0, 0, 0, 0,
    6, 0, 0, 1, 9, 5, 0, 0, 0,
    0, 9, 8, 0, 0, 0, 0, 6, 0,
    8, 0, 0, 0, 6, 0, 0, 0, 3,
    4, 0, 0, 8, 0, 3, 0, 0, 1,
    7, 0, 0, 0, 2, 0, 0, 0, 6,
    0, 6, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 4, 1, 9, 0, 0, 5,
    0, 0, 0, 0, 8, 0, 0, 7, 9,
  ];
  const solution = solveGrid(puzzle);
  assert("known puzzle solves", solution !== null);
  if (solution) {
    const result = validate(solution);
    assert("solution is valid", result.valid);
  }
}
{
  const solution = solveGrid(VALID_GRID);
  assert("already-solved grid solves", solution !== null);
  assertEq("already-solved unchanged", solution, VALID_GRID);
}
{
  const grid = new Array(81).fill(0);
  grid[0] = 5;
  grid[1] = 5; // duplicate in row
  const solution = solveGrid(grid);
  assert("unsolvable returns null", solution === null);
}
{
  const grid = new Array(81).fill(0);
  const solution = solveGrid(grid);
  assert("empty grid solves", solution !== null);
  if (solution) {
    const result = validate(solution);
    assert("empty grid solution valid", result.valid);
  }
}

// ── Solution counting ──

console.log("solution counting:");
{
  const grid = new Array(81).fill(0);
  const count = countSolutions([...grid], 2);
  assert("empty grid has >1 solution", count >= 2);
}
{
  // A puzzle with multiple solutions: clear 18 cells from a solved grid
  const puzzle = generate("easy");
  const grid = [...puzzle.solution];
  for (const i of [0, 1, 2, 9, 10, 11, 18, 19, 20, 27, 28, 29, 36, 37, 38, 45, 46, 47]) {
    grid[i] = 0;
  }
  const count = countSolutions(grid, 2);
  assert("sparse grid has >1 solution", count >= 2);
}
{
  // A generated puzzle has a unique solution
  const puzzle = generate("medium");
  const count = countSolutions([...puzzle.grid], 2);
  assert("generated puzzle has exactly 1 solution", count === 1);
}

// ── Full grid generation ──

console.log("full grid:");
{
  const grid = generateFullGrid(new Xorshift128Plus());
  const result = validate(grid);
  assert("full grid is valid", result.valid);
  assertEq("full grid complete", grid.filter((v) => v !== 0).length, 81);
}

// ── Generation ──

console.log("generation:");
{
  const puzzle = generate("easy");
  assertEq("easy difficulty", puzzle.difficulty, "easy");
  const result = validate(puzzle.solution);
  assert("easy solution valid", result.valid);
  for (let i = 0; i < 81; i++) {
    if (puzzle.grid[i] !== 0) {
      assert(`easy clue ${i} matches solution`, puzzle.grid[i] === puzzle.solution[i]);
    }
  }
  const clues = puzzle.grid.filter((v) => v !== 0).length;
  assert(`easy clues in range (${clues})`, clues >= 35 && clues <= 45);
}
{
  const puzzle = generate("medium");
  assertEq("medium difficulty", puzzle.difficulty, "medium");
  const result = validate(puzzle.solution);
  assert("medium solution valid", result.valid);
  const clues = puzzle.grid.filter((v) => v !== 0).length;
  assert(`medium clues in range (${clues})`, clues >= 27 && clues <= 37);
}
{
  const puzzle = generate("hard");
  assertEq("hard difficulty", puzzle.difficulty, "hard");
  const result = validate(puzzle.solution);
  assert("hard solution valid", result.valid);
  const clues = puzzle.grid.filter((v) => v !== 0).length;
  assert(`hard clues in range (${clues})`, clues >= 21 && clues <= 31);
}
{
  const puzzle = generate("expert");
  assertEq("expert difficulty", puzzle.difficulty, "expert");
  const result = validate(puzzle.solution);
  assert("expert solution valid", result.valid);
  const clues = puzzle.grid.filter((v) => v !== 0).length;
  assert(`expert clues in range (${clues})`, clues >= 17 && clues <= 27);
}
{
  const puzzle = generate("medium");
  const solved = solveGrid(puzzle.grid);
  assert("generated puzzle solves", solved !== null);
  if (solved) {
    assertEq("generated puzzle unique solution", solved, puzzle.solution);
  }
}
{
  const p1 = generate("easy");
  const p2 = generate("easy");
  assert("different puzzles each time", JSON.stringify(p1.grid) !== JSON.stringify(p2.grid));
}
{
  for (const diff of ["easy", "medium", "hard", "expert"] as const) {
    const puzzle = generate(diff);
    const result = validate(puzzle.solution);
    assert(`${diff} solution valid`, result.valid);
    const solved = solveGrid(puzzle.grid);
    assert(`${diff} puzzle solves`, solved !== null);
    if (solved) {
      assertEq(`${diff} solution matches`, solved, puzzle.solution);
    }
  }
}

// ── Full workflow ──

console.log("full workflow:");
{
  const puzzle = generate("medium");
  const result = validate(puzzle.solution);
  assert("workflow: solution valid", result.valid);
  const solved = solveGrid(puzzle.grid);
  assert("workflow: puzzle solves", solved !== null);
  if (solved) {
    assertEq("workflow: solution matches", solved, puzzle.solution);
  }
  for (let i = 0; i < 81; i++) {
    if (puzzle.grid[i] !== 0) {
      assert(`workflow: clue ${i} matches`, puzzle.grid[i] === puzzle.solution[i]);
    }
  }
  const clues = puzzle.grid.filter((v) => v !== 0).length;
  assert("workflow: clue count sane", clues > 0 && clues < 81);
}

console.log(`\n${passed} passed, ${failed} failed`);
if (failed > 0) process.exit(1);
