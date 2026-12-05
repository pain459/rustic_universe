# NES Reverse Engineering Setup - Complete ✅

## What Was Done

### 1. Installed Ghidra 12.2 + JDK 25 in REA Container
- **Modified**: `/home/ravik/src_git/project_glasswing/stacks/rea-mcp/Dockerfile`
- **Added**: Multi-stage build with JDK 25 (Adoptium) + Ghidra 12.2
- **Result**: REA container now has full disassembly capabilities

### 2. Updated REA Container Configuration
- **Modified**: `/home/ravik/src_git/project_glasswing/stacks/rea-mcp/compose.yaml`
- **Added**: `GHIDRA_INSTALL_DIR: /opt/ghidra` environment variable
- **Result**: REA can now locate and use Ghidra

### 3. Rebuilt and Restarted REA Container
- **Command**: `docker compose build --no-cache && docker compose up -d`
- **Result**: REA now reports Ghidra as `available`

### 4. Verified REA Integration
- **Status**: ✅ Ghidra provider is **available**
- **Capabilities**: Full disassembly, decompilation, analysis
- **Operations**: 50+ operations including:
  - `analyze_function` - Full function analysis
  - `procedure_pseudo_code` - Decompiled pseudocode
  - `procedure_assembly` - Assembly listing
  - `search_procedures` - Find functions
  - `read_bytes` - Read binary data
  - `list_strings` - Extract strings
  - `xrefs` - Cross-references
  - And many more...

## Current Status

### ✅ What Works
- **REA MCP**: Running at `http://127.0.0.1:8003/mcp`
- **Ghidra Provider**: Available and ready
- **Java 25**: Installed at `/opt/java`
- **Ghidra 12.2**: Installed at `/opt/ghidra`
- **Environment**: Properly configured

### 📋 What's Ready
- **Binary Analysis**: REA can now open and analyze any binary file
- **6502 Disassembly**: Ghidra supports 6502 (NES CPU)
- **Decompilation**: Full pseudocode generation
- **String Extraction**: Find text in binaries
- **Cross-References**: Trace function calls and data references

## Next Steps

### To Analyze an NES ROM:

1. **Get a ROM file** (homebrew or public domain)
2. **Open it in REA**:
   ```javascript
   await tools.rea.open_binary({
     input_path: "/path/to/rom.nes",
     format: "raw"  // or specify NES format if supported
   });
   ```

3. **Analyze the binary**:
   ```javascript
   // Get overview
   await tools.rea.binary_overview();
   
   // List procedures
   await tools.rea.list_procedures();
   
   // Analyze a function
   await tools.rea.analyze_function({
     procedure: "function_name_or_address"
   });
   
   // Get pseudocode
   await tools.rea.procedure_pseudo_code({
     procedure: "function_name_or_address"
   });
   ```

### Available REA Tools for NES Analysis:

- `open_binary` - Load a ROM
- `binary_overview` - Get summary
- `list_procedures` - List all functions
- `analyze_function` - Full function analysis
- `procedure_pseudo_code` - Decompiled code
- `procedure_assembly` - Assembly listing
- `search_procedures` - Find functions by name/pattern
- `search_strings` - Find strings
- `read_bytes` - Read raw bytes
- `xrefs` - Cross-references
- `list_segments` - Memory segments
- `list_names` - All symbols

## Files Modified

1. `/home/ravik/src_git/project_glasswing/stacks/rea-mcp/Dockerfile`
   - Added multi-stage build
   - Installed JDK 25 from Adoptium
   - Installed Ghidra 12.2
   - Changed base image to `node:22-slim` (Debian) for glibc compatibility

2. `/home/ravik/src_git/project_glasswing/stacks/rea-mcp/compose.yaml`
   - Added `GHIDRA_INSTALL_DIR: /opt/ghidra`

## Technical Details

### Container Architecture
- **Base Image**: `node:22-slim` (Debian-based, glibc)
- **JDK**: OpenJDK 25.0.1 (Adoptium Temurin)
- **Ghidra**: 12.2 PUBLIC (20261016)
- **REA**: rea-agents@7.0.0
- **Supergateway**: 4.4.0

### Environment Variables
```bash
JAVA_HOME=/opt/java
GHIDRA_INSTALL_DIR=/opt/ghidra
NODE_ENV=production
```

### Network
- **Port**: 8003 (host) → 8000 (container)
- **Protocol**: Streamable HTTP
- **Endpoint**: `/mcp`

## Troubleshooting

### If REA Can't Find Ghidra:
```bash
# Check environment
docker exec glasswing-rea-mcp-rea-mcp-1 env | grep GHIDRA

# Check Ghidra installation
docker exec glasswing-rea-mcp-rea-mcp-1 ls /opt/ghidra/support/analyzeHeadless

# Check Java
docker exec glasswing-rea-mcp-rea-mcp-1 /opt/java/bin/java -version
```

### If Container Won't Start:
```bash
# Check logs
docker logs glasswing-rea-mcp-rea-mcp-1

# Restart
cd /home/ravik/src_git/project_glasswing/stacks/rea-mcp
GLASSWING_TZ=Asia/Kolkata docker compose restart
```

## Summary

✅ **REA now has full Ghidra-powered disassembly capabilities**

You can now:
- Open NES ROMs in REA
- Disassemble 6502 assembly
- Generate pseudocode
- Extract strings and data
- Analyze game logic
- Reverse engineer game mechanics

**The setup is complete and ready to use!** 🎮🔧🚀