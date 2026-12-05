#!/bin/bash
# nes_tools_setup.sh - Automated NES reverse engineering tool setup
# This script installs all necessary tools for NES game analysis

set -e

echo "🎮 NES Reverse Engineering Tool Setup"
echo "====================================="
echo ""

# Detect OS
if [[ "$OSTYPE" == "darwin"* ]]; then
    OS="macos"
elif [[ "$OSTYPE" == "linux"* ]]; then
    OS="linux"
else
    OS="windows"
fi

echo "Detected OS: $OS"
echo ""

# Create tools directory
TOOLS_DIR="$HOME/nes_tools"
mkdir -p "$TOOLS_DIR"
cd "$TOOLS_DIR"

echo "📁 Tools directory: $TOOLS_DIR"
echo ""

# 1. Mesen (NES Debugger)
echo "1️⃣  Installing Mesen..."
if [[ "$OS" == "macos" ]]; then
    if command -v brew &> /dev/null; then
        echo "   Installing via Homebrew..."
        brew install --cask mesen 2>/dev/null || echo "   Mesen already installed or installation failed"
    else
        echo "   Downloading Mesen for macOS..."
        wget -q --show-progress https://github.com/SourMesen/Mesen/releases/download/2.0.1/Mesen_2.0.1_macOS.zip
        unzip -q Mesen_2.0.1_macOS.zip -d mesen
        rm Mesen_2.0.1_macOS.zip
    fi
elif [[ "$OS" == "linux" ]]; then
    echo "   Downloading Mesen for Linux..."
    wget -q --show-progress https://github.com/SourMesen/Mesen/releases/download/2.0.1/Mesen_2.0.1_Linux.zip
    unzip -q Mesen_2.0.1_Linux.zip -d mesen
    chmod +x mesen/Mesen
    rm Mesen_2.0.1_Linux.zip
else
    echo "   Windows: Please download Mesen from https://www.mesen.ca/"
fi

echo "✅ Mesen installation complete"
echo ""

# 2. Ghidra (Disassembler)
echo "2️⃣  Installing Ghidra..."
GHIDRA_VERSION="11.0"
GHIDRA_URL="https://github.com/NationalSecurityAgency/ghidra/releases/download/Ghidra_${GHIDRA_VERSION}_build/ghidra_${GHIDRA_VERSION}_PUBLIC_20240611.zip"

if command -v java &> /dev/null; then
    echo "   Java found: $(java -version 2>&1 | head -1)"
    echo "   Downloading Ghidra..."
    wget -q --show-progress "$GHIDRA_URL"
    unzip -q ghidra_${GHIDRA_VERSION}_PUBLIC_20240611.zip -d ghidra
    rm ghidra_${GHIDRA_VERSION}_PUBLIC_20240611.zip
    echo "✅ Ghidra installation complete"
else
    echo "⚠️  Java not found. Please install Java 11 or higher:"
    echo "   macOS: brew install openjdk@11"
    echo "   Linux: sudo apt install openjdk-11-jdk"
    echo "   Then run this script again"
fi

echo ""

# 3. Python Tools
echo "3️⃣  Installing Python tools..."
if command -v pip3 &> /dev/null; then
    echo "   Installing Python packages..."
    pip3 install -q pyines construct pillow numpy matplotlib
    echo "✅ Python tools installation complete"
else
    echo "⚠️  pip3 not found. Please install Python 3 and pip"
fi

echo ""

# 4. Create analysis scripts
echo "4️⃣  Creating analysis scripts..."
mkdir -p scripts

# ROM Analyzer
cat > scripts/rom_analyzer.py << 'EOF'
#!/usr/bin/env python3
"""
NES ROM Analyzer
Extracts and analyzes NES ROM data including CHR, PRG, and mapper information
"""

import sys
from pathlib import Path

try:
    import pyines
except ImportError:
    print("❌ Error: pyines not installed")
    print("Install with: pip3 install pyines")
    sys.exit(1)

def analyze_rom(rom_path):
    """Analyze NES ROM and extract information"""
    print(f"\n📁 Analyzing ROM: {rom_path}")
    print("=" * 50)
    
    try:
        rom = pyines.NESRom(rom_path)
    except Exception as e:
        print(f"❌ Error reading ROM: {e}")
        sys.exit(1)
    
    # Print ROM information
    print(f"\n📊 ROM Information:")
    print(f"  Mapper: {rom.mapper}")
    print(f"  PRG Banks: {rom.prg_banks}")
    print(f"  CHR Banks: {rom.chr_banks}")
    print(f"  Battery Backup: {'Yes' if rom.battery else 'No'}")
    print(f"  Trainer: {'Yes' if rom.trainer else 'No'}")
    print(f"  Four Score: {'Yes' if rom.four_score else 'No'}")
    
    # Extract CHR data
    if rom.chr_banks > 0:
        print(f"\n🎨 Extracting CHR data...")
        try:
            chr_data = rom.get_chr()
            chr_path = rom_path.with_suffix('.chr')
            chr_path.write_bytes(chr_data)
            print(f"  ✅ Saved to: {chr_path}")
            print(f"  Size: {len(chr_data)} bytes")
        except Exception as e:
            print(f"  ❌ Error extracting CHR: {e}")
    
    # Extract PRG data
    print(f"\n💾 Extracting PRG data...")
    try:
        prg_data = rom.get_prg()
        prg_path = rom_path.with_suffix('.prg')
        prg_path.write_bytes(prg_data)
        print(f"  ✅ Saved to: {prg_path}")
        print(f"  Size: {len(prg_data)} bytes")
    except Exception as e:
        print(f"  ❌ Error extracting PRG: {e}")
    
    print(f"\n✅ Analysis complete!")
    print(f"\nNext steps:")
    print(f"  1. View graphics: python tile_viewer.py {rom_path.with_suffix('.chr')}")
    print(f"  2. Debug with Mesen: mesen {rom_path}")
    print(f"  3. Disassemble with Ghidra: ghidra {rom_path}")

if __name__ == "__main__":
    if len(sys.argv) != 2:
        print("Usage: python rom_analyzer.py <rom_file>")
        print("Example: python rom_analyzer.py super_mario_bros.nes")
        sys.exit(1)
    
    rom_path = Path(sys.argv[1])
    if not rom_path.exists():
        print(f"❌ Error: File not found: {rom_path}")
        sys.exit(1)
    
    analyze_rom(rom_path)
EOF

chmod +x scripts/rom_analyzer.py

# Tile Viewer
cat > scripts/tile_viewer.py << 'EOF'
#!/usr/bin/env python3
"""
NES Tile Viewer
Visualizes CHR data as a tile sheet
"""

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
    if tile_index * 16 >= len(chr_data):
        return None
    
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

def create_tile_sheet(chr_path, output_path, tiles_per_row=16, scale=4):
    """Create a tile sheet from CHR data"""
    print(f"\n🎨 Creating tile sheet from: {chr_path}")
    print("=" * 50)
    
    chr_data = load_chr_data(chr_path)
    num_tiles = len(chr_data) // 16
    
    print(f"  Total tiles: {num_tiles}")
    print(f"  Tiles per row: {tiles_per_row}")
    
    tiles_per_row = min(tiles_per_row, num_tiles)
    tiles_per_col = (num_tiles + tiles_per_row - 1) // tiles_per_row
    
    # Create image
    img_width = tiles_per_row * 8 * scale
    img_height = tiles_per_col * 8 * scale
    
    img = Image.new('RGB', (img_width, img_height), (0, 0, 0))
    
    # NES palette (simplified)
    colors = [
        (0, 0, 0), (255, 255, 255), (255, 100, 100), (100, 255, 100),
        (100, 100, 255), (255, 255, 100), (255, 100, 255), (100, 255, 255)
    ]
    
    for i in range(num_tiles):
        tile = extract_tile(chr_data, i)
        if tile is None:
            break
        
        row = i // tiles_per_row
        col = i % tiles_per_row
        
        # Create tile image
        tile_img = Image.new('RGB', (8 * scale, 8 * scale))
        for y in range(8):
            for x in range(8):
                color_idx = tile[y, x]
                color = colors[color_idx % len(colors)]
                
                # Draw scaled pixel
                for dy in range(scale):
                    for dx in range(scale):
                        tile_img.putpixel((x * scale + dx, y * scale + dy), color)
        
        # Paste into sheet
        img.paste(tile_img, (col * 8 * scale, row * 8 * scale))
    
    img.save(output_path)
    print(f"  ✅ Tile sheet saved to: {output_path}")
    print(f"  Image size: {img_width}x{img_height}")

if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("Usage: python tile_viewer.py <chr_file> [output.png] [tiles_per_row] [scale]")
        print("Example: python tile_viewer.py game.chr tiles.png 16 4")
        sys.exit(1)
    
    chr_path = Path(sys.argv[1])
    output_path = Path(sys.argv[2]) if len(sys.argv) > 2 else chr_path.with_suffix('.png')
    tiles_per_row = int(sys.argv[3]) if len(sys.argv) > 3 else 16
    scale = int(sys.argv[4]) if len(sys.argv) > 4 else 4
    
    if not chr_path.exists():
        print(f"❌ Error: File not found: {chr_path}")
        sys.exit(1)
    
    create_tile_sheet(chr_path, output_path, tiles_per_row, scale)
EOF

chmod +x scripts/tile_viewer.py

# Sound Extractor (basic)
cat > scripts/sound_extractor.py << 'EOF'
#!/usr/bin/env python3
"""
NES Sound Extractor
Basic framework for extracting sound data from NES ROMs
"""

import sys
from pathlib import Path

def analyze_sound_data(prg_path):
    """Analyze PRG data for sound routines"""
    print(f"\n🔊 Analyzing sound data from: {prg_path}")
    print("=" * 50)
    print("⚠️  This is a basic framework. Full sound extraction requires:")
    print("   1. Understanding the music driver")
    print("   2. Identifying note data")
    print("   3. Reverse engineering the sound engine")
    print("\nRecommended tools:")
    print("   - Mesen APU viewer")
    print("   - FAMIS3 tracker")
    print("   - NSF2WAV for NSF files")

if __name__ == "__main__":
    if len(sys.argv) != 2:
        print("Usage: python sound_extractor.py <prg_file>")
        sys.exit(1)
    
    prg_path = Path(sys.argv[1])
    if not prg_path.exists():
        print(f"❌ Error: File not found: {prg_path}")
        sys.exit(1)
    
    analyze_sound_data(prg_path)
EOF

chmod +x scripts/sound_extractor.py

echo "✅ Analysis scripts created"
echo ""

# 5. Create ROMs directory
mkdir -p roms
echo "5️⃣  Created ROMs directory: $TOOLS_DIR/roms"
echo ""

# 6. Create analysis output directory
mkdir -p analysis
echo "6️⃣  Created analysis directory: $TOOLS_DIR/analysis"
echo ""

# Summary
echo "=" * 50
echo "✅ Setup Complete!"
echo "=" * 50
echo ""
echo "📁 Tools installed in: $TOOLS_DIR"
echo ""
echo "🎮 Mesen:"
if [[ "$OS" == "macos" ]]; then
    echo "   Open from Applications or run: mesen"
else
    echo "   Run: $TOOLS_DIR/mesen/Mesen"
fi
echo ""
echo "🔧 Ghidra:"
if [[ -d "$TOOLS_DIR/ghidra" ]]; then
    echo "   Run: $TOOLS_DIR/ghidra/ghidraRun"
else
    echo "   Not installed (Java required)"
fi
echo ""
echo "🐍 Python scripts:"
echo "   ROM Analyzer: python $TOOLS_DIR/scripts/rom_analyzer.py <rom_file>"
echo "   Tile Viewer:  python $TOOLS_DIR/scripts/tile_viewer.py <chr_file>"
echo "   Sound Extractor: python $TOOLS_DIR/scripts/sound_extractor.py <prg_file>"
echo ""
echo "📂 Directories:"
echo "   ROMs: $TOOLS_DIR/roms/"
echo "   Analysis: $TOOLS_DIR/analysis/"
echo ""
echo "🚀 Next steps:"
echo "   1. Add ROM files to: $TOOLS_DIR/roms/"
echo "   2. Analyze a ROM: python $TOOLS_DIR/scripts/rom_analyzer.py roms/game.nes"
echo "   3. View graphics: python $TOOLS_DIR/scripts/tile_viewer.py roms/game.chr"
echo "   4. Debug with Mesen"
echo ""
echo "📚 Resources:"
echo "   NESdev Wiki: https://www.nesdev.org/wiki/"
echo "   Mesen Docs: https://github.com/SourMesen/Mesen/wiki"
echo "   Ghidra Docs: https://ghidra-sre.org/"
echo ""
echo "Happy reverse engineering! 🎮🔧"