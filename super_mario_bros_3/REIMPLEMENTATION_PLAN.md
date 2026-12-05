# Super Mario Bros. 3 - Pure Rust Reimplementation Plan

## Goal
Reverse engineer Super Mario Bros. 3 from the NES ROM and reimplement it in pure Rust, similar to how `tetris_rust` works.

## Approach

### Phase 1: ROM Analysis (Using REA/Ghidra)
1. **Identify Key Systems**
   - Player movement and physics
   - Level structure and tile maps
   - Enemy behavior and AI
   - Collision detection
   - Item/power-up system
   - Camera/scrolling system
   - Sound/music system

2. **Extract Data**
   - Level layouts
   - Enemy positions and types
   - Item locations
   - Tile graphics (CHR data)
   - Music/sound data

3. **Document Game Logic**
   - Player states (small, super, fire, etc.)
   - Movement mechanics (running, jumping, swimming)
   - Physics (gravity, momentum, collision)
   - Enemy patterns
   - Level progression

### Phase 2: Rust Implementation
1. **Core Game Engine**
   - Game loop
   - Input handling
   - Rendering (using egui/minifb like tetris_rust)
   - Audio system

2. **Game Systems**
   - Player controller
   - Physics engine
   - Collision detection
   - Level management
   - Enemy AI
   - Item system

3. **Data Structures**
   - Level representation
   - Entity system (player, enemies, items)
   - State management

### Phase 3: Asset Extraction
1. **Graphics**
   - Extract tile sets from CHR ROM
   - Convert to Rust-compatible format
   - Implement sprite rendering

2. **Audio**
   - Extract music data
   - Implement sound effects
   - Background music playback

3. **Level Data**
   - Extract level layouts
   - Enemy spawn points
   - Item locations

## Project Structure

```
super_mario_bros_3/
├── Cargo.toml
├── src/
│   ├── main.rs           # Entry point
│   ├── lib.rs            # Library exports
│   ├── game/
│   │   ├── mod.rs        # Game module
│   │   ├── state.rs      # Game state
│   │   ├── player.rs     # Player logic
│   │   ├── physics.rs    # Physics engine
│   │   ├── collision.rs  # Collision detection
│   │   └── camera.rs     # Camera/scrolling
│   ├── levels/
│   │   ├── mod.rs        # Level module
│   │   ├── loader.rs     # Level loading
│   │   ├── tiles.rs      # Tile management
│   │   └── data.rs       # Level data
│   ├── entities/
│   │   ├── mod.rs        # Entity module
│   │   ├── enemy.rs      # Enemy logic
│   │   ├── item.rs       # Item logic
│   │   └── sprite.rs     # Sprite rendering
│   ├── audio/
│   │   ├── mod.rs        # Audio module
│   │   ├── music.rs      # Music playback
│   │   └── sfx.rs        # Sound effects
│   └── render/
│       ├── mod.rs        # Rendering module
│       ├── graphics.rs   # Graphics rendering
│       └── sprites.rs    # Sprite rendering
├── assets/
│   ├── tiles/            # Tile graphics
│   ├── sprites/          # Sprite graphics
│   ├── levels/           # Level data
│   └── audio/            # Audio data
└── docs/
    ├── analysis/         # ROM analysis notes
    └── design/           # Design documents
```

## Current Status

### ✅ Completed
- ROM loaded in REA
- Basic ROM structure identified (mapper 64, 256KB PRG, 128KB CHR)
- Reset handler located at $FF40
- Basic 6502 CPU implementation (for reference)

### 🚧 In Progress
- ROM analysis with REA
- Identifying key game systems

### 📋 Next Steps
1. Analyze reset handler to understand initialization
2. Find and document player movement code
3. Extract level data structure
4. Identify enemy types and behavior
5. Map out collision detection system
6. Begin Rust implementation

## Resources

- **ROM**: `ROMS/smb3.nes`
- **REA MCP**: Available for analysis
- **Reference**: NESdev Wiki, existing SMB3 disassemblies
- **Tetris Example**: `tetris_rust/` for architecture reference

## Notes

- This is a **reimplementation**, not an emulator
- We're extracting game logic and rewriting in Rust
- Goal: Play like the original, but in pure Rust
- Can use existing disassemblies as reference
- Focus on gameplay, not hardware accuracy