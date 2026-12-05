# Super Mario Bros. 3 - Reverse Engineering Notes

## ROM Analysis

### ROM Structure
- **Format**: iNES with mapper 64 (Tengen RAMBO-1)
- **PRG Size**: 256KB (16 banks of 16KB)
- **CHR Size**: 128KB (16 banks of 8KB)
- **Battery**: No
- **Trainer**: No

### Memory Map (Mapper 64)
- `$0000-$1FFF`: Work RAM (2KB, mirrored)
- `$2000-$3FFF`: PPU registers
- `$4000-$401F`: APU and I/O
- `$4020-$5FFF`: Expansion ROM (unused)
- `$6000-$7FFF`: Save RAM (not used, no battery)
- `$8000-$9FFF`: Switchable 8KB bank
- `$A000-$BFFF`: Switchable 8KB bank
- `$C000-$DFFF`: Switchable 8KB bank
- `$E000-$E007`: Mapper control registers
- `$E008-$FFFF`: Fixed 8KB bank (last 8KB of PRG)

### Key Addresses
- **Reset Vector**: `$FFFC-$FFFD` → `$FF40`
- **NMI Vector**: `$FFFA-$FFFB` → `$F486`
- **IRQ Vector**: `$FFFE-$FFFF` → `$F795`

### Reset Handler Analysis ($FF40)
```asm
SEI          ; Disable interrupts
CLD          ; Clear decimal mode
LDA #$00
STA $2001    ; Disable rendering
LDA #$08
STA $2000    ; PPU control
LDX #$02
WaitPPU:
LDA $2002    ; Read PPU status
BPL WaitPPU  ; Wait for VBlank
DEX
BNE WaitPPU
DEX
TXS          ; Initialize stack pointer
LDA #$40
STA $8000    ; Clear RAM
LDY #$00
STY $2005    ; Reset scroll
STY $2005
STY $A001    ; Clear some RAM
STY $E000    ; Mapper control
LDA #$0F
STA $4015    ; Stop APU channels
LDA #$00
STA $4010    ; Frame counter
LDA #$40
STA $4017    ; Delta modulation
LDA $2002    ; Clear PPU flags
; ... more initialization ...
JSR $96CE    ; Call init subroutine
; ... set up values ...
JSR $FEBF    ; Call another subroutine
JMP $841D    ; Jump to main game loop
```

## Game Systems to Reverse Engineer

### 1. Player Controller
- Movement (walking, running, swimming)
- Jumping mechanics
- State transitions (small, super, fire, etc.)
- Animation frames
- Collision with environment

### 2. Physics Engine
- Gravity
- Momentum
- Collision detection
- Platform interaction
- Water physics (swimming levels)

### 3. Level System
- Tile-based levels
- Scrolling camera
- Level transitions
- Warp zones
- Bonus games

### 4. Enemy AI
- Different enemy types
- Movement patterns
- Collision with player
- Defeat mechanics

### 5. Item System
- Power-ups (mushroom, fire flower, etc.)
- Coins
- Items (hammer suit, tanooki suit, etc.)
- Block interactions

### 6. Audio System
- Background music
- Sound effects
- Music switching between levels

## Rust Implementation Strategy

### Core Architecture
```rust
// Game state
struct GameState {
    player: Player,
    level: Level,
    entities: Vec<Entity>,
    camera: Camera,
    audio: AudioSystem,
}

// Player
struct Player {
    position: Vec2,
    velocity: Vec2,
    state: PlayerState,
    animation: Animation,
    inventory: Inventory,
}

// Level
struct Level {
    tiles: Vec<Tile>,
    width: u32,
    height: u32,
    enemies: Vec<EnemySpawn>,
    items: Vec<ItemSpawn>,
}

// Entity trait
trait Entity {
    fn update(&mut self, game_state: &mut GameState);
    fn render(&self, renderer: &mut Renderer);
}
```

### Data Extraction Plan
1. **Level Data**: Extract tile maps from CHR ROM
2. **Enemy Data**: Identify enemy types and spawn points
3. **Item Data**: Map item locations and effects
4. **Audio Data**: Extract music and sound effects
5. **Graphics**: Convert CHR tiles to Rust format

### Implementation Phases

#### Phase 1: Core Engine
- [ ] Game loop
- [ ] Input handling
- [ ] Basic rendering
- [ ] Camera system

#### Phase 2: Player
- [ ] Player movement
- [ ] Physics
- [ ] Collision detection
- [ ] State management

#### Phase 3: Levels
- [ ] Level loading
- [ ] Tile rendering
- [ ] Scrolling
- [ ] Level transitions

#### Phase 4: Entities
- [ ] Enemy system
- [ ] Item system
- [ ] Collision with entities
- [ ] AI behavior

#### Phase 5: Audio
- [ ] Music playback
- [ ] Sound effects
- [ ] Audio mixing

#### Phase 6: Polish
- [ ] UI (HUD, menus)
- [ ] Save/load
- [ ] Optimization
- [ ] Bug fixes

## Resources

### ROM Analysis Tools
- REA MCP (configured with Ghidra)
- Mesen (NES debugger)
- FCEUX (with Lua scripting)

### Reference Materials
- NESdev Wiki
- SMB3 disassembly (community)
- ROM mapping documentation
- Mapper 64 documentation

### Existing Implementations
- `tetris_rust/` - Architecture reference
- Various SMB3 clones (for reference)

## Notes

- This is a **reimplementation**, not an emulator
- Focus on gameplay accuracy, not hardware accuracy
- Can use existing disassemblies as reference
- Goal: Play like the original in pure Rust
- May need to extract assets from ROM

## Next Steps

1. Continue ROM analysis with REA
2. Identify key game functions
3. Extract level data structure
4. Begin Rust implementation
5. Iterate and test