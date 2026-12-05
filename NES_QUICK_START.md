# NES Reverse Engineering - Quick Start Guide

## 🚀 Get Started in 5 Minutes

### Step 1: Run Setup Script

```bash
cd /home/ravik/src_git/rustic_universe
chmod +x nes_tools_setup.sh
./nes_tools_setup.sh
```

This installs:
- ✅ Mesen (NES debugger)
- ✅ Ghidra (disassembler)
- ✅ Python tools (ROM analysis)
- ✅ Analysis scripts

### Step 2: Get a ROM

**Option A: Download a homebrew ROM (legal)**
```bash
cd ~/nes_tools/roms
wget https://example.com/homebrew_game.nes
```

**Option B: Use your own ROM**
```bash
cd ~/nes_tools/roms
cp /path/to/your/rom.nes .
```

### Step 3: Analyze the ROM

```bash
cd ~/nes_tools
python scripts/rom_analyzer.py roms/your_game.nes
```

This extracts:
- CHR data (graphics)
- PRG data (code)
- Mapper information

### Step 4: View Graphics

```bash
python scripts/tile_viewer.py roms/your_game.chr tiles.png
```

This creates a visual tile sheet of all graphics.

### Step 5: Debug with Mesen

```bash
# macOS
mesen roms/your_game.nes

# Linux
~/nes_tools/mesen/Mesen roms/your_game.nes
```

In Mesen:
- **Memory Viewer**: Watch RAM changes
- **Debugger**: Set breakpoints
- **PPU Viewer**: See graphics rendering

---

## 📁 Directory Structure

```
~/nes_tools/
├── mesen/              # Mesen emulator
├── ghidra/             # Ghidra disassembler
├── scripts/            # Analysis scripts
│   ├── rom_analyzer.py
│   ├── tile_viewer.py
│   └── sound_extractor.py
├── roms/               # ROM files (add yours here)
└── analysis/           # Analysis output
```

---

## 🎯 Common Tasks

### Extract Graphics
```bash
python scripts/rom_analyzer.py roms/game.nes
python scripts/tile_viewer.py roms/game.chr tiles.png
```

### Debug Game
```bash
mesen roms/game.nes
```

### Disassemble Code
```bash
ghidra/ghidraRun
# Import ROM, configure 6502 processor, analyze
```

---

## 📚 Learning Resources

- **NESdev Wiki**: https://www.nesdev.org/wiki/
- **6502 Assembly**: http://www.6502.org/tutorials/
- **Mesen Docs**: https://github.com/SourMesen/Mesen/wiki
- **Ghidra Tutorials**: https://ghidra-sre.org/Tutorials.html

---

## 💡 Tips

1. **Start with simple games** (Ice Climber, Donkey Kong)
2. **Document your findings** in the analysis directory
3. **Use version control** to track progress
4. **Ask for help** on NESdev forums
5. **Have fun!** Reverse engineering is learning

---

## 🎮 Recommended Starting Games

**Easy:**
- Super Mario Bros.
- Ice Climber
- Donkey Kong

**Medium:**
- The Legend of Zelda
- Metroid
- Mega Man 2

**Advanced:**
- Castlevania
- Contra
- Ninja Gaiden

---

## 🔧 Troubleshooting

**Java not found (for Ghidra):**
```bash
# macOS
brew install openjdk@11

# Linux
sudo apt install openjdk-11-jdk
```

**Python packages not found:**
```bash
pip3 install pyines construct pillow numpy matplotlib
```

**Mesen won't run:**
- Check if ROM file is valid
- Try a different emulator (FCEUX, Nestopia)

---

## 🚀 Next Steps

1. **Analyze a game** - Pick one and start exploring
2. **Document findings** - Keep notes on mechanics
3. **Extract assets** - Graphics, sound, level data
4. **Learn as you go** - Ask questions, research
5. **Share results** - Contribute to the community

---

**Ready to reverse engineer? Run the setup script and start analyzing!** 🎮🔧🚀