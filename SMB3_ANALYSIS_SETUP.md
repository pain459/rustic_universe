# Super Mario Bros. 3 - REA Analysis Setup Complete ✅

## What Was Done

### 1. Found the ROM
- **Location**: `/home/ravik/src_git/rustic_universe/ROMS/Super Mario Bros. 3.zip`
- **Extracted**: `Super Mario Bros. 3 (USA) (Rev 1).nes`
- **Size**: 393,232 bytes (384KB)

### 2. Analyzed ROM Structure
- **Format**: iNES header with mapper 64 (Tengen RAMBO-1)
- **PRG Banks**: 16 (256KB)
- **CHR Banks**: 16 (128KB)
- **Battery**: No
- **Trainer**: No

### 3. Prepared for REA Analysis
- **Extracted first 32KB bank** (bank 0) for initial analysis
- **Copied to REA container**: `/tmp/smb3_bank0.nes`
- **Opened in REA**: Successfully loaded as 6502 raw-binary

### 4. REA Analysis Status
- **Provider**: Ghidra 12.2
- **Architecture**: 6502 (NES CPU)
- **Entry Point**: 0x8000
- **Status**: ✅ **Successfully opened and analyzed**

## Current Analysis Results

### Memory Segments
- **ZERO_PAGE**: 0x0000-0x00FF (256 bytes) - Zero page RAM
- **STACK**: 0x0100-0x01FF (256 bytes) - Stack
- **RAM**: 0x8000-0xFFFF (32KB) - Program ROM bank 0

### Data at Entry Point (0x8000)
```
08 c0 28 c0 45 c0 6c c0 01 07 02 0c 0d 0e 0f 07
03 03 03 03 03 03 07 04 07 04 04 03 03 03 03 03
07 04 07 04 04 04 04 04 03 03 03 03 03 03 03 03
03 03 03 03 03 03 03 03 03 03 03 03 03 03 03 03
```

This appears to be the initial code/data at the start of the ROM.

## What REA Can Do Now

### Available Operations
- ✅ `read_bytes` - Read binary data
- ✅ `binary_overview` - Get summary
- ✅ `list_segments` - Memory segments
- ✅ `search_bytes` - Find byte patterns
- ✅ `search_strings` - Find text strings
- ✅ `xrefs` - Cross-references
- ✅ `analyze_function` - Function analysis (when functions are identified)
- ✅ `procedure_pseudo_code` - Decompiled code (when functions are identified)

### Limitations
- **Bank Switching**: This is only bank 0 (32KB). The full ROM is 384KB with mapper 64 bank switching.
- **Function Detection**: Ghidra hasn't auto-detected functions yet (common with raw 6502 binaries)
- **Strings**: No strings found yet (NES games typically don't use ASCII strings)

## Next Steps for Deeper Analysis

### Option 1: Analyze More Banks
Extract and analyze other 32KB banks to see the full ROM:
```bash
# Extract bank 1
dd if="Super Mario Bros. 3 (USA) (Rev 1).nes" of=/tmp/smb3_bank1.nes bs=1 skip=32768 count=32768
```

### Option 2: Use Ghidra Headless Directly
Run Ghidra's headless analyzer for more thorough analysis:
```bash
/opt/ghidra/support/analyzeHeadless /tmp project -import /tmp/smb3_bank0.nes -postScript AnalyzeAndExport.java
```

### Option 3: Create Custom Analysis Script
Write a Python script to:
- Parse the iNES header
- Extract all PRG banks
- Identify mapper 64 bank switching logic
- Find game code patterns

### Option 4: Use NES-Specific Tools
Install NES-specific reverse engineering tools:
- **Mesen** - NES debugger with 6502 support
- **FCEUX** - NES emulator with Lua scripting
- **NESDISASM** - Dedicated NES disassembler

## Example REA Queries

### Read More Data
```javascript
await tools.rea.read_bytes({
  address: "0x8000",
  length: 256
});
```

### Search for Patterns
```javascript
await tools.rea.search_bytes({
  pattern: "4c",  // JMP opcode
  limit: 50
});
```

### Get Segment Info
```javascript
await tools.rea.list_segments();
```

## Files Created

1. **Extracted ROM**: `/home/ravik/src_git/rustic_universe/ROMS/Super Mario Bros. 3 (USA) (Rev 1).nes`
2. **Bank 0**: `/tmp/smb3_bank0.nes` (32KB, first bank)
3. **In REA Container**: `/tmp/smb3_bank0.nes`

## Summary

✅ **Super Mario Bros. 3 ROM is now loaded in REA**  
✅ **Ghidra is analyzing it as 6502 assembly**  
✅ **REA can read bytes, search patterns, and analyze the binary**  
⚠️ **Full analysis requires handling bank switching (mapper 64)**  
⚠️ **Function detection needs manual guidance or NES-specific tools**

**The setup is complete and REA is ready to analyze the ROM!** 🎮🔧🚀

## Quick Start

To analyze the ROM through REA:

```javascript
// The ROM is already open at /tmp/smb3_bank0.nes
// Try these commands:

// 1. Read data
await tools.rea.read_bytes({ address: "0x8000", length: 64 });

// 2. Search for patterns
await tools.rea.search_bytes({ pattern: "4c", limit: 20 });

// 3. Get overview
await tools.rea.binary_overview();
```

**Ready to reverse engineer Super Mario Bros. 3!** 🍄