//! ROM Data Extraction Tool
//! 
//! Extracts level data, enemy spawns, and other game data from SMB3 ROM.

use std::fs;
use std::path::Path;

/// iNES header structure
#[derive(Debug)]
struct InesHeader {
    prg_banks: u8,
    chr_banks: u8,
    mapper: u8,
}

/// Extract ROM data
fn main() {
    let rom_path = "ROMS/smb3.nes";
    
    if !Path::new(rom_path).exists() {
        eprintln!("ROM not found at {}", rom_path);
        return;
    }
    
    let rom_data = fs::read(rom_path).expect("Failed to read ROM");
    
    // Parse iNES header
    let header = parse_ines_header(&rom_data);
    println!("ROM Info:");
    println!("  PRG Banks: {} ({} KB)", header.prg_banks, (header.prg_banks as u32) * 16);
    println!("  CHR Banks: {} ({} KB)", header.chr_banks, (header.chr_banks as u32) * 8);
    println!("  Mapper: {}", header.mapper);
    println!();
    
    // Extract PRG data (skip 16-byte header)
    let prg_start = 16;
    let prg_size = (header.prg_banks as usize) * 16384;
    println!("PRG banks: {}, PRG size: {}", header.prg_banks, prg_size);
    let prg_data = &rom_data[prg_start..prg_start + prg_size];
    
    println!("PRG ROM size: {} bytes", prg_data.len());
    
    // Extract CHR data
    let chr_start = prg_start + prg_size;
    let chr_size = (header.chr_banks as usize) * 8192;
    println!("CHR banks: {}, CHR size: {}", header.chr_banks, chr_size);
    let chr_data = &rom_data[chr_start..chr_start + chr_size];
    
    println!("CHR ROM size: {} bytes", chr_data.len());
    println!();
    
    // Try to find level data
    // SMB3 stores level data in a specific format
    // Let's search for common patterns
    
    println!("Searching for level data patterns...");
    
    // Look for level headers (common pattern: level type, world, level number)
    for i in 0..prg_data.len().saturating_sub(100) {
        // Look for patterns that might indicate level data
        // This is a heuristic approach
        if prg_data[i] == 0x01 && prg_data[i+1] == 0x01 {
            // Possible level 1-1 header
            println!("Found potential level header at offset 0x{:X}", i);
            
            // Print next 32 bytes
            let end = std::cmp::min(i + 32, prg_data.len());
            print!("  Data: ");
            for j in i..end {
                print!("{:02X} ", prg_data[j]);
            }
            println!();
        }
    }
    
    // Save extracted data for analysis
    fs::write("extracted_prg.bin", prg_data).expect("Failed to write PRG data");
    fs::write("extracted_chr.bin", chr_data).expect("Failed to write CHR data");
    
    println!();
    println!("Extracted PRG and CHR data to files for further analysis");
}

fn parse_ines_header(data: &[u8]) -> InesHeader {
    // iNES header format:
    // 0-3: "NES\x1a"
    // 4: PRG ROM banks (16KB each)
    // 5: CHR ROM banks (8KB each)
    // 6: Flags 6
    // 7: Flags 7
    // 8-15: Reserved
    
    if data.len() < 16 {
        panic!("ROM too small");
    }
    
    if &data[0..4] != b"NES\x1a" {
        panic!("Invalid iNES header");
    }
    
    let prg_banks = data[4];
    let chr_banks = data[5];
    let flags6 = data[6];
    let flags7 = data[7];
    
    // Mapper number: upper 4 bits from flags7, lower 4 bits from flags6
    let mapper_low = flags6 >> 4;
    let mapper_high = flags7 >> 4;
    let mapper = (mapper_high << 4) | mapper_low;
    
    println!("  Flags6: 0x{:02X}, Flags7: 0x{:02X}", flags6, flags7);
    println!("  Mapper low: {}, Mapper high: {}", mapper_low, mapper_high);
    
    InesHeader {
        prg_banks,
        chr_banks,
        mapper,
    }
}