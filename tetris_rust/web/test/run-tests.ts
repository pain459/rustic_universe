// Simple test runner for tetris_rust web
// Tests the TypeScript engine logic

console.log('Running tetris_rust web tests...\n');

// Test 1: PRNG determinism
console.log('Test 1: PRNG determinism');
const seed = 42n;
const rng1 = new Xorshift128Plus(seed);
const rng2 = new Xorshift128Plus(seed);
let allMatch = true;
for (let i = 0; i < 10; i++) {
  if (rng1.nextF64() !== rng2.nextF64()) {
    allMatch = false;
    break;
  }
}
console.log(allMatch ? '✓ PASS' : '✗ FAIL');

// Test 2: Piece shapes
console.log('\nTest 2: Piece shapes');
const iShape = pieceShape('I', 0);
console.log(iShape[1][0] === 1 && iShape[1][1] === 1 && iShape[1][2] === 1 && iShape[1][3] === 1 
  ? '✓ PASS' : '✗ FAIL');

// Test 3: Board initialization
console.log('\nTest 3: Board initialization');
const state = createGameState(new Xorshift128Plus(123n));
const emptyBoard = state.board.every(row => row.every(cell => cell === 0));
console.log(emptyBoard ? '✓ PASS' : '✗ FAIL');

// Test 4: Line clearing
console.log('\nTest 4: Line clearing');
const testState = createGameState(new Xorshift128Plus(456n));
// Fill bottom row
for (let col = 0; col < COLS; col++) {
  testState.board[ROWS - 1][col] = 1;
}
const cleared = clearLines(testState.board);
console.log(cleared === 1 ? '✓ PASS' : '✗ FAIL');

// Test 5: Scoring
console.log('\nTest 5: Scoring');
console.log(lineScore(1) === 100 && lineScore(4) === 800 ? '✓ PASS' : '✗ FAIL');

console.log('\nAll tests completed!');