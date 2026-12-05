# ROM Extraction Progress

## Current Status

✅ **ROM Parsing**: Successfully parsing iNES header and extracting PRG/CHR data
- PRG ROM: 256KB (16 banks of 16KB)
- CHR ROM: 128KB (16 banks of 8KB)
- Mapper: 4 (found in header, though analysis notes say mapper 64)

✅ **Data Extraction**: Extracted PRG and CHR data to binary files
- `extracted_prg.bin` - 262,144 bytes
- `extracted_chr.bin` - 131,072 bytes

🚧 **Level Data Identification**: Found potential level data patterns but need proper format identification

## Next Steps

### Option 1: Use Existing Disassembly
The SMB3 community has already reverse-engineered the game extensively. We should:
1. Find an existing SMB3 disassembly (e.g., from SMB3 Disassembly repository)
2. Use it as reference for level data format
3. Extract level data according to the documented format

### Option 2: Continue Reverse Engineering
1. Analyze the main game loop at $841D
2. Trace level loading functions
3. Identify level data structure
4. Extract level data manually

### Option 3: Use ROM Hacking Tools
1. Use tools like YY-CHR or Tile Molester to view CHR data
2. Use FCEUX with Lua scripting to dump level data at runtime
3. Cross-reference with known level layouts

## Recommended Approach

**Use Option 1** - leverage existing community work:
- SMB3 Disassembly: https://github.com/SuperMarioDisassembly/smb3-disassembly
- This will save weeks of reverse engineering
- Focus on implementing the game logic, not re-discovering data formats

## Files Created

- `tools/rom_extractor.rs` - ROM parsing and extraction tool
- `extracted_prg.bin` - Extracted program ROM
- `extracted_chr.bin` - Extracted character ROM

## Notes

The heuristic search found many patterns starting with `01 01`, but these are likely false positives. Proper level data extraction requires understanding the actual data format used by SMB3, which is documented in community disassemblies.