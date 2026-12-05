# NES Reverse Engineering Plan

## 🎯 Goal
Set up tools and analyze NES games to understand their mechanics, extract assets, and potentially create hacks or reimplementations.

---

## 📋 Phase 1: Tool Setup (30-60 minutes)

### 1.1 Automated Setup Script

Create a setup script that installs all necessary tools:

```bash
#!/bin/bash
# nes_tools_setup.sh - Automated NES reverse engineering tool setup

set -e

echo "🎮 NES Reverse Engineering Tool Setup"
echo "====================================="

# Create tools directory
mkdir -p ~/nes_tools
cd ~/nes_tools

# 1. Mesen (NES Debugger)
echo "📥 Downloading Mesen..."
if [[ "$OSTYPE" == "darwin"* ]]; then
    # macOS
    brew install --cask mesen 2>/dev/null || {
        echo "Installing via direct download..."
        wget https://github.com/SourMesen/Mesen/releases/download/2.0.1/Mesen_2.0.1_macOS.zip
        unzip Mesen_2.0.1_macOS.zip -d mesen
    }
elif [[ "$OSTYPE" == "linux"* ]]; then
    # Linux
    wget https://github.com/SourMesen/Mesen/releases/download/2.0.1/Mesen_2.0.1_Linux.zip
    unzip Mesen_2.0.1_Linux.zip -d mesen
    chmod +x mesen/Mesen
else
    echo "Windows: Download from https://www.mesen.ca/"
fi

# 2. Ghidra (Disassembler)
echo "📥 Downloading Ghidra..."
GHIDRA_VERSION="11.0"
wget https://github.com/NationalSecurityAgency/ghidra/releases/download/Ghidra_${GHIDRA_VERSION}_build/ghidra_${GHIDRA_VERSION}_PUBLIC_20240611.zip
unzip ghidra_${GHIDRA_VERSION}_PUBLIC_20240611.zip -d ghidra

# 3. Python Tools
echo "📥 Installing Python tools..."
pip3 install pyines construct pillow numpy matplotlib

# 4. NES-specific tools
echo "📥 Setting up NES analysis tools..."
mkdir -p scripts
cat > scripts/rom_analyzer.py << 'EOF'
#!/usr/bin/env python3
"""NES ROM Analyzer - Extract and analyze NES ROM data"""

import sys
from pathlib import Path

try:
    import pyines
except ImportError:
    print("Install pyines: pip install pyines")
    sys.exit(1)

def analyze_rom(rom_path):
    """Analyze NES ROM and extract information"""
    rom = pyines.NESRom(rom_path)
    
    print(f"📁 ROM: {rom_path}")
    print(f"🎮 Mapper: {rom.mapper}")
    print(f"💾 PRG Banks: {rom.prg_banks}")
    print(f"🎨 CHR Banks: {rom.chr_banks}")
    print(f"🔧 Battery Backup: {rom.battery}")
    print(f"📐 Trainer: {rom.trainer}")
    
    # Extract CHR data
    if rom.chr_banks > 0:
        chr_data = rom.get_chr()
        chr_path = rom_path.with_suffix('.chr')
        chr_path.write_bytes(chr_data)
        print(f"✅ Extracted CHR to: {chr_path}")
    
    # Extract PRG data
    prg_data = rom.get_prg()
    prg_path = rom_path.with_suffix('.prg')
    prg_path.write_bytes(prg_data)
    print(f"✅ Extracted PRG to: {prg_path}")

if __name__ == "__main__":
    if len(sys.argv) != 2:
        print("Usage: python rom_analyzer.py <rom_file>")
        sys.exit(1)
    
    analyze_rom(Path(sys.argv[1]))
EOF

chmod +x scripts/rom_analyzer.py

# 5. Tile viewer script
cat > scripts/tile_viewer.py << 'EOF'
#!/usr/bin/env python3
"""NES Tile Viewer - Visualize CHR data as tiles"""

import sys
from pathlib import Path
from PIL import Image
import numpy as np

def load_chr_data(chr_path):
    """Load CHR data from file"""
    with open(chr_path, 'rb') as f:
        return f.read()

def extract_tile(chr_data, tile_index):
    """Extract a single 8x8 tile from CHR data"""
    tile_data = chr_data[tile_index * 16:(tile_index + 1) * 16]
    
    # Convert to 8x8 grid
    tile = np.zeros((8, 8), dtype=np.uint8)
    for y in range(8):
        low_byte = tile_data[y]
        high_byte = tile_data[y + 8]
        for x in range(8):
            bit = 7 - x
            color = ((high_byte >> bit) & 1) << 1 | ((low_byte >> bit) & 1)
            tile[y, x] = color
    
    return tile

def create_tile_sheet(chr_path, output_path, tiles_per_row=16):
    """Create a tile sheet from CHR data"""
    chr_data = load_chr_data(chr_path)
    num_tiles = len(chr_data) // 16
    
    tiles_per_row = min(tiles_per_row, num_tiles)
    tiles_per_col = (num_tiles + tiles_per_row - 1) // tiles_per_row
    
    # Create image (each tile is 8x8, scale up for visibility)
    scale = 4
    img_width = tiles_per_row * 8 * scale
    img_height = tiles_per_col * 8 * scale
    
    img = Image.new('RGB', (img_width, img_height), (0, 0, 0))
    
    for i in range(num_tiles):
        tile = extract_tile(chr_data, i)
        row = i // tiles_per_row
        col = i % tiles_per_row
        
        # Scale tile and paste
        tile_img = Image.fromarray(tile * 85)  # Scale colors
        tile_img = tile_img.resize((8 * scale, 8 * scale), Image.NEAREST)
        
        # Convert to RGB
        tile_rgb = Image.new('RGB', tile_img.size)
        for y in range(tile_img.size[1]):
            for x in range(tile_img.size[0]):
                color_idx = tile_img.getpixel((x, y))
                # NES palette (simplified)
                colors = [
                    (0, 0, 0), (255, 255, 255), (255, 100, 100), (100, 255, 100),
                    (100, 100, 255), (255, 255, 100), (255, 100, 255), (100, 255, 255)
                ]
                tile_rgb.putpixel((x, y), colors[color_idx % len(colors)])
        
        img.paste(tile_rgb, (col * 8 * scale, row * 8 * scale))
    
    img.save(output_path)
    print(f"✅ Tile sheet saved to: {output_path}")

if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("Usage: python tile_viewer.py <chr_file> [output.png]")
        sys.exit(1)
    
    chr_path = Path(sys.argv[1])
    output_path = Path(sys.argv[2]) if len(sys.argv) > 2 else chr_path.with_suffix('.png')
    
    create_tile_sheet(chr_path, output_path)
EOF

chmod +x scripts/tile_viewer.py

echo ""
echo "✅ Setup complete!"
echo ""
echo "📁 Tools installed in: ~/nes_tools"
echo "🎮 Mesen: ~/nes_tools/mesen/Mesen"
echo "🔧 Ghidra: ~/nes_tools/ghidra/ghidraRun"
echo "🐍 Python scripts: ~/nes_tools/scripts/"
echo ""
echo "Next steps:"
echo "1. Add ROM files to ~/nes_tools/roms/"
echo "2. Run: python ~/nes_tools/scripts/rom_analyzer.py <rom_file>"
echo "3. Open Mesen for debugging"
echo "4. Open Ghidra for disassembly"
```

### 1.2 Manual Setup (Alternative)

If you prefer manual installation:

**Mesen:**
```bash
# macOS
brew install --cask mesen

# Linux
wget https://github.com/SourMesen/Mesen/releases/download/2.0.1/Mesen_2.0.1_Linux.zip
unzip Mesen_2.0.1_Linux.zip
cd Mesen_2.0.1_Linux
chmod +x Mesen
./Mesen
```

**Ghidra:**
```bash
# Download from https://ghidra-sre.org/
wget https://github.com/NationalSecurityAgency/ghidra/releases/download/Ghidra_11.0_build/ghidra_11.0_PUBLIC_20240611.zip
unzip ghidra_11.0_PUBLIC_20240611.zip
cd ghidra_11.0_PUBLIC
./ghidraRun
```

**Python Tools:**
```bash
pip3 install pyines construct pillow numpy matplotlib
```

---

## 📋 Phase 2: Get ROM Files (5-10 minutes)

### 2.1 Legal Sources

**Option 1: Homebrew ROMs (Completely Legal)**
- https://www.nesdev.org/wiki/Homebrew
- https://www.smfcentral.com/ (Super Mario Forever community)
- https://opengameart.org/ (Open source game assets)

**Option 2: Public Domain ROMs**
- https://www.retrogames.cc/nes.html
- https://www.emuparadise.me/ (Check legality in your region)

**Option 3: Your Own ROMs**
- Dump your own cartridges (if you own them)
- Use a cartridge dumper like:
  - Retrode 2 ($100-150)
  - EverDrive N8 Pro ($150-200)

### 2.2 Recommended Starting ROMs

**Simple Games (Good for Learning):**
1. **Super Mario Bros.** - Classic, well-documented
2. **Ice Climber** - Simple mechanics
3. **Donkey Kong** - Basic platformer
4. **Tetris** - Puzzle game logic

**Medium Complexity:**
1. **The Legend of Zelda** - Complex inventory system
2. **Metroid** - Exploration and progression
3. **Mega Man 2** - Boss patterns and weapons

**Advanced:**
1. **Castlevania** - Complex physics and AI
2. **Contra** - Multiple weapons and enemies
3. **Ninja Gaiden** - Precise timing and patterns

---

## 📋 Phase 3: Analysis Workflow (Ongoing)

### 3.1 Basic Analysis Steps

**Step 1: ROM Analysis**
```bash
cd ~/nes_tools
python scripts/rom_analyzer.py roms/super_mario_bros.nes
```

This extracts:
- CHR data (graphics)
- PRG data (code)
- Mapper information
- Bank structure

**Step 2: Visualize Graphics**
```bash
python scripts/tile_viewer.py roms/super_mario_bros.chr tiles.png
```

This creates a tile sheet showing all graphics.

**Step 3: Debug with Mesen**
```bash
~/nes_tools/mesen/Mesen roms/super_mario_bros.nes
```

In Mesen:
1. **Memory Viewer**: Watch RAM changes
2. **Debugger**: Set breakpoints, trace execution
3. **PPU Viewer**: See graphics rendering
4. **Trace Logger**: Record execution for analysis

**Step 4: Disassemble with Ghidra**
```bash
~/nes_tools/ghidra/ghidraRun
```

In Ghidra:
1. Create new project
2. Import ROM file
3. Configure 6502 processor
4. Auto-analyze
5. Explore disassembly

### 3.2 Common Analysis Tasks

**Finding Game Logic:**
1. Use Mesen to watch RAM during gameplay
2. Identify variables (health, score, position)
3. Set breakpoints on RAM writes
4. Trace code execution
5. Document findings

**Extracting Sound:**
1. Use Mesen's APU viewer
2. Record sound registers during gameplay
3. Identify music driver patterns
4. Extract note data
5. Convert to MIDI or sheet music

**Understanding Level Data:**
1. Find level layout in ROM
2. Identify tile mappings
3. Extract enemy positions
4. Document object placement
5. Create level editor

---

## 📋 Phase 4: Learning Resources (As Needed)

### 4.1 Quick Reference

**6502 Assembly Basics:**
```
LDA #value    ; Load immediate value into A
LDX #value    ; Load immediate value into X
STA $address  ; Store A to memory
STX $address  ; Store X to memory
JSR $address  ; Jump to subroutine
RTS           ; Return from subroutine
BEQ label     ; Branch if equal
BNE label     ; Branch if not equal
CMP #value    ; Compare A with value
```

**NES Memory Map:**
```
$0000-$07FF: RAM (2KB)
$0800-$1FFF: Mirrors of RAM
$2000-$2007: PPU registers
$4000-$4017: APU and I/O
$4020-$5FFF: Cartridge RAM/ROM
$6000-$7FFF: Save RAM (battery)
$8000-$FFFF: Cartridge ROM
```

**PPU Registers:**
```
$2000: Control (name table, sprite size)
$2001: Mask (rendering enable)
$2002: Status (VBlank, sprite 0 hit)
$2003: RAM address
$2004: RAM data
$2005: Scroll position
$2006: Address latch
$2007: Data read/write
```

### 4.2 Documentation Links

- **NESdev Wiki**: https://www.nesdev.org/wiki/
- **6502 Instruction Set**: http://www.6502.org/tutorials/6502opcodes.html
- **PPU Documentation**: https://www.nesdev.org/wiki/PPU
- **APU Documentation**: https://www.nesdev.org/wiki/APU
- **Mapper Documentation**: https://www.nesdev.org/wiki/Mapper_60/70

### 4.3 Tutorial Videos

- **Mesen Debugging Tutorial**: Search YouTube for "Mesen NES debugging"
- **Ghidra 6502 Analysis**: Search YouTube for "Ghidra NES reverse engineering"
- **6502 Assembly Tutorial**: Search YouTube for "6502 assembly for beginners"

---

## 📋 Phase 5: Project Ideas

### 5.1 Beginner Projects

1. **Extract All Graphics from a Game**
   - Use tile viewer
   - Organize into categories
   - Create sprite sheet

2. **Document Game Mechanics**
   - Watch gameplay in Mesen
   - Identify variables
   - Document behavior

3. **Create a Cheat Table**
   - Find memory addresses
   - Create GameShark codes
   - Test in emulator

### 5.2 Intermediate Projects

1. **Reimplement Game Logic in Rust**
   - Analyze original code
   - Write equivalent Rust code
   - Test for accuracy

2. **Create a ROM Hack**
   - Modify game data
   - Change level layouts
   - Add new features

3. **Build a Level Editor**
   - Extract level data
   - Create visual editor
   - Export modified ROM

### 5.3 Advanced Projects

1. **Create a New Game**
   - Use existing engine
   - Design new levels
   - Add original content

2. **Port a Game to Another Platform**
   - Analyze original code
   - Rewrite for target platform
   - Preserve gameplay

3. **Build a ROM Analysis Tool**
   - Automate common tasks
   - Create GUI
   - Share with community

---

## 🚀 Quick Start Guide

### For Immediate Analysis (30 minutes)

1. **Run setup script:**
   ```bash
   curl -o setup.sh https://your-server.com/nes_tools_setup.sh
   chmod +x setup.sh
   ./setup.sh
   ```

2. **Download a ROM:**
   ```bash
   # Example: Super Mario Bros (homebrew or public domain)
   wget https://example.com/super_mario_bros.nes
   ```

3. **Analyze the ROM:**
   ```bash
   cd ~/nes_tools
   python scripts/rom_analyzer.py super_mario_bros.nes
   python scripts/tile_viewer.py super_mario_bros.chr tiles.png
   ```

4. **Open in debugger:**
   ```bash
   ~/nes_tools/mesen/Mesen super_mario_bros.nes
   ```

### For Deep Analysis (Weeks)

1. **Learn 6502 basics** (20-40 hours)
2. **Read NES hardware docs** (10-20 hours)
3. **Analyze a game step-by-step** (ongoing)
4. **Document findings** (ongoing)

---

## 📁 Repository Structure

```
rustic_universe/
├── tetris_rust/           # Existing Tetris game
├── nes_tools/             # NES reverse engineering tools
│   ├── mesen/            # Mesen emulator
│   ├── ghidra/           # Ghidra disassembler
│   ├── scripts/          # Python analysis scripts
│   │   ├── rom_analyzer.py
│   │   ├── tile_viewer.py
│   │   └── sound_extractor.py
│   └── roms/             # ROM files (not in git)
├── nes_analysis/          # Analysis results
│   ├── super_mario_bros/
│   ├── zelda/
│   └── metroid/
└── NES_REVERSE_ENGINEERING_PLAN.md
```

---

## 🎯 Next Steps

1. **Choose a game to analyze**
2. **Run the setup script**
3. **Extract and analyze the ROM**
4. **Document findings**
5. **Share results**

---

## 💡 Tips for Success

1. **Start simple**: Begin with easy games like Ice Climber
2. **Document everything**: Keep notes on findings
3. **Use version control**: Track your analysis progress
4. **Ask for help**: Join NESdev community
5. **Have fun**: Reverse engineering is learning!

---

## 🔗 Useful Links

- **NESdev Wiki**: https://www.nesdev.org/wiki/
- **Mesen**: https://www.mesen.ca/
- **Ghidra**: https://ghidra-sre.org/
- **ROM Hacking**: https://www.romhacking.net/
- **NES Emulators**: https://www.emulator-zone.com/

---

**Ready to start? Run the setup script and begin analyzing!** 🎮🔧🚀