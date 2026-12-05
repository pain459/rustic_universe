//! NES Cartridge Parsing
//! 
//! Handles iNES format ROM files and mapper configuration.

use std::fs;
use std::path::Path;

/// iNES header structure
#[derive(Debug, Clone)]
pub struct ines_header {
    /// Magic number: "NES\x1a"
    pub magic: [u8; 4],
    /// PRG ROM banks (16KB each)
    pub prg_banks: u8,
    /// CHR banks (8KB each)
    pub chr_banks: u8,
    /// Flags 6
    pub flags6: u8,
    /// Flags 7
    pub flags7: u8,
    /// Flags 8
    pub flags8: u8,
    /// Flags 9
    pub flags9: u8,
    /// Reserved bytes
    pub reserved: [u8; 5],
}

/// Cartridge information
#[derive(Debug, Clone)]
pub struct Cartridge {
    /// iNES header
    pub header: ines_header,
    /// PRG ROM data
    pub prg_rom: Vec<u8>,
    /// CHR ROM data (video)
    pub chr_rom: Vec<u8>,
    /// PRG RAM (battery-backed save data)
    pub prg_ram: Vec<u8>,
    /// Mapper number
    pub mapper: u8,
    /// Submapper number
    pub submapper: u8,
    /// Whether cartridge has battery-backed save
    pub has_battery: bool,
    /// Whether cartridge has trainer
    pub has_trainer: bool,
    /// Whether cartridge supports four score
    pub has_four_score: bool,
    /// Vertical or horizontal mirroring
    pub mirroring: Mirroring,
}

/// Screen mirroring type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mirroring {
    Horizontal,
    Vertical,
    SingleScreen0,
    SingleScreen1,
    FourScreen,
    Unknown,
}

impl Cartridge {
    /// Load a cartridge from an iNES file
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let data = fs::read(path).map_err(|e| format!("Failed to read ROM: {}", e))?;
        
        if data.len() < 16 {
            return Err("ROM too small to contain iNES header".to_string());
        }
        
        // Parse header
        let header = ines_header {
            magic: [data[0], data[1], data[2], data[3]],
            prg_banks: data[4],
            chr_banks: data[5],
            flags6: data[6],
            flags7: data[7],
            flags8: data[8],
            flags9: data[9],
            reserved: [data[10], data[11], data[12], data[13], data[14]],
        };
        
        // Verify magic number
        if header.magic != [0x4E, 0x45, 0x53, 0x1A] {
            return Err("Invalid iNES header (not an NES ROM)".to_string());
        }
        
        // Check for trainer
        let has_trainer = header.flags6 & 0x04 != 0;
        let trainer_offset = if has_trainer { 512 } else { 0 };
        
        // Extract PRG ROM
        let prg_start = 16 + trainer_offset;
        let prg_size = header.prg_banks as usize * 16384;
        let prg_end = prg_start + prg_size;
        
        if prg_end > data.len() {
            return Err(format!("PRG ROM extends beyond file size (need {} bytes, have {})", 
                             prg_end, data.len()));
        }
        
        let prg_rom = data[prg_start..prg_end].to_vec();
        
        // Extract CHR ROM
        let chr_start = prg_end;
        let chr_size = header.chr_banks as usize * 8192;
        let chr_end = chr_start + chr_size;
        
        let chr_rom = if chr_size > 0 && chr_end <= data.len() {
            data[chr_start..chr_end].to_vec()
        } else {
            Vec::new()
        };
        
        // Parse flags
        let mapper = (header.flags7 >> 4) | (header.flags6 & 0xF0);
        let has_battery = header.flags6 & 0x02 != 0;
        let has_four_score = header.flags6 & 0x08 != 0;
        
        // Determine mirroring
        let mirroring = if header.chr_banks == 0 {
            // CHR RAM - use flags
            match header.flags6 & 0x01 {
                0 => Mirroring::Vertical,
                1 => Mirroring::Horizontal,
                _ => Mirroring::Unknown,
            }
        } else {
            // CHR ROM - use flags
            match header.flags6 & 0x01 {
                0 => Mirroring::Vertical,
                1 => Mirroring::Horizontal,
                _ => Mirroring::Unknown,
            }
        };
        
        // PRG RAM (if battery-backed)
        let prg_ram_size = match header.flags6 & 0x03 {
            0 => 0,
            1 => 2048,   // 2KB
            2 => 8192,   // 8KB
            3 => 32768,  // 32KB
            _ => 0,
        };
        
        let prg_ram = if has_battery && prg_ram_size > 0 {
            vec![0; prg_ram_size]
        } else {
            Vec::new()
        };
        
        Ok(Self {
            header,
            prg_rom,
            chr_rom,
            prg_ram,
            mapper,
            submapper: 0,
            has_battery,
            has_trainer,
            has_four_score,
            mirroring,
        })
    }
    
    /// Get the mapper number
    pub fn mapper(&self) -> u8 {
        self.mapper
    }
    
    /// Get PRG ROM size in bytes
    pub fn prg_size(&self) -> usize {
        self.prg_rom.len()
    }
    
    /// Get CHR ROM size in bytes
    pub fn chr_size(&self) -> usize {
        self.chr_rom.len()
    }
    
    /// Check if this is a simple NROM cartridge (mapper 0)
    pub fn is_nrom(&self) -> bool {
        self.mapper == 0
    }
    
    /// Check if this cartridge uses bank switching
    pub fn uses_bank_switching(&self) -> bool {
        self.mapper != 0
    }
}

impl ines_header {
    /// Get the mapper number from flags
    pub fn mapper(&self) -> u8 {
        (self.flags7 >> 4) | (self.flags6 & 0xF0)
    }
    
    /// Check if battery-backed
    pub fn has_battery(&self) -> bool {
        self.flags6 & 0x02 != 0
    }
    
    /// Check if has trainer
    pub fn has_trainer(&self) -> bool {
        self.flags6 & 0x04 != 0
    }
    
    /// Check if four score support
    pub fn has_four_score(&self) -> bool {
        self.flags6 & 0x08 != 0
    }
}