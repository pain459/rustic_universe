# Super Mario Bros. 3 - Rust Reimplementation

## Project Status: 🚧 In Progress

A faithful reimplementation of Super Mario Bros. 3 for NES, reverse-engineered from the original ROM and rewritten in Rust.

## Current State

### ✅ Completed
- Project structure and architecture
- 6502 CPU module (registers, memory, basic instruction set)
- Cartridge parsing (iNES format)
- PPU stub (graphics)
- APU stub (audio)
- Input handling (controller)
- Game state management
- Sprite system stub
- Level data structures
- Audio system stub

### 🚧 In Progress
- 6502 instruction execution (compilation errors need fixing)
- Memory-mapped I/O integration
- PPU rendering pipeline
- APU sound generation
- Game logic implementation
- Level data extraction from ROM

### 📋 TODO
- Complete 6502 CPU implementation
- Implement PPU rendering
- Implement APU audio
- Extract and implement level data
- Implement sprite/enemy behavior
- Implement player physics and controls
- Add music and sound effects
- Create rendering backend (window/display)
- Add save state support

## Project Structure

```
super_mario_bros_3/
├── Cargo.toml           # Package manifest
├── src/
│   ├── lib.rs          # Library entry point
│   ├── main.rs         # Binary entry point
│   ├── cpu/
│   │   ├── mod.rs      # CPU module
│   │   ├── registers.rs # CPU registers
│   │   ├── memory.rs   # Memory management
│   │   └── instructions.rs # 6502 instructions
│   ├── ppu.rs          # PPU (graphics)
│   ├── apu.rs          # APU (audio)
│   ├── cartridge.rs    # ROM parsing
│   ├── input.rs        # Controller input
│   ├── game.rs         # Game state
│   ├── sprites.rs      # Sprite management
│   ├── levels.rs       # Level data
│   └── audio.rs        # Audio system
├── docs/               # Documentation
└── analysis/           # ROM analysis notes
```

## Building

```bash
cd super_mario_bros_3
cargo build
```

**Note**: Currently has compilation errors. The project is in early development.

## Running

```bash
cargo run -- ../ROMS/Super\ Mario\ Bros.\ 3\ \(USA\)\ \(Rev\ 1\).nes
```

## Architecture

### CPU (6502)
- Implements the MOS 6502 CPU as used in the NES
- Handles all opcodes and addressing modes
- Manages registers, stack, and interrupts

### PPU (Picture Processing Unit)
- Handles graphics rendering
- Manages VRAM, OAM, and palettes
- Renders sprites and background tiles

### APU (Audio Processing Unit)
- Generates sound and music
- Implements 2 square waves, triangle, and noise channels
- Handles audio mixing and output

### Cartridge
- Parses iNES format ROM files
- Handles mapper configuration
- Manages PRG/CHR ROM data

### Game Logic
- Player movement and physics
- Enemy behavior
- Level progression
- Collision detection
- Item and power-up system

## ROM Analysis

The original SMB3 ROM uses:
- **Mapper**: 64 (Tengen RAMBO-1)
- **PRG Size**: 256KB (16 banks of 16KB)
- **CHR Size**: 128KB (16 banks of 8KB)
- **Battery**: No
- **Bank Switching**: Yes

## Reverse Engineering Approach

1. **ROM Analysis**: Use REA/Ghidra to disassemble the 6502 code
2. **Memory Mapping**: Document RAM usage and variable locations
3. **Game Logic**: Trace through code to understand game mechanics
4. **Rust Implementation**: Rewrite each component in Rust
5. **Testing**: Verify behavior matches original game

## Resources

- [NESdev Wiki](https://www.nesdev.org/wiki/) - NES hardware documentation
- [6502 Instruction Set](http://www.6502.org/tutorials/6502opcodes.html)
- [SMB3 Disassembly](https://www.romhacking.net/) - Community disassemblies
- [REA MCP](http://127.0.0.1:8003/mcp) - Reverse engineering tools

## Contributing

This is a reverse engineering project. Contributions are welcome:
- ROM analysis and documentation
- 6502 assembly to Rust translation
- Testing and bug fixes
- Performance optimization

## License

This is a fan project for educational purposes. Super Mario Bros. 3 is a trademark of Nintendo.

## Status

**Current**: Early development phase  
**Next Steps**: Fix compilation errors, complete CPU implementation  
**Goal**: Faithful reimplementation with Rust's safety and performance benefits