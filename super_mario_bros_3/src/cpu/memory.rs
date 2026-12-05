//! Memory Management
//! 
//! The NES has a 64KB address space with memory-mapped I/O.
//! This module handles the address space layout and memory-mapped devices.

/// Memory-mapped I/O addresses
pub mod io {
    /// PPU (Picture Processing Unit) registers
    pub const PPUCTRL: u16 = 0x2000;
    pub const PPUMASK: u16 = 0x2001;
    pub const PPUSTATUS: u16 = 0x2002;
    pub const OAMADDR: u16 = 0x2003;
    pub const OAMDATA: u16 = 0x2004;
    pub const PPUSCROLL: u16 = 0x2005;
    pub const PPUADDR: u16 = 0x2006;
    pub const PPUDATA: u16 = 0x2007;
    
    /// APU (Audio Processing Unit) and I/O registers
    pub const SQ1_VOLUME: u16 = 0x4000;
    pub const SQ1_SWEEP: u16 = 0x4001;
    pub const SQ1_LOW: u16 = 0x4002;
    pub const SQ1_HIGH: u16 = 0x4003;
    pub const SQ2_VOLUME: u16 = 0x4004;
    pub const SQ2_SWEEP: u16 = 0x4005;
    pub const SQ2_LOW: u16 = 0x4006;
    pub const SQ2_HIGH: u16 = 0x4007;
    pub const TRI_LINEAR: u16 = 0x4008;
    pub const TRI_FREQ_LOW: u16 = 0x400A;
    pub const TRI_FREQ_HIGH: u16 = 0x400B;
    pub const NOISE_VOLUME: u16 = 0x400C;
    pub const NOISE_PERIOD: u16 = 0x400E;
    pub const NOISE_LENGTH: u16 = 0x400F;
    pub const APU_FRAME_COUNTER: u16 = 0x4010;
    pub const APU_IRQ_FLAG: u16 = 0x4015;
    pub const APU_DM_CONTROL: u16 = 0x4017;
    
    /// Controller ports
    pub const CONTROLLER1: u16 = 0x4016;
    pub const CONTROLLER2: u16 = 0x4017;
    
    /// DMA register
    pub const OAMDMA: u16 = 0x4014;
}

/// Memory interface trait for memory-mapped devices
pub trait MappedDevice {
    /// Read from this device
    fn read(&mut self, addr: u16) -> u8;
    /// Write to this device
    fn write(&mut self, addr: u16, value: u8);
}

/// System memory (64KB)
pub struct Memory {
    /// RAM (2KB on NES, mirrored to $0800-$1FFF)
    ram: [u8; 2048],
    /// Memory-mapped devices
    #[allow(dead_code)]
    devices: Vec<Box<dyn MappedDevice>>,
    /// Cartridge ROM
    prg_rom: Vec<u8>,
    /// Cartridge CHR ROM (for PPU)
    chr_rom: Vec<u8>,
    /// Cartridge RAM (if battery-backed)
    prg_ram: Vec<u8>,
    /// Mapper number
    mapper: u8,
}

impl Memory {
    /// Create new memory
    pub fn new() -> Self {
        Self {
            ram: [0; 2048],
            devices: Vec::new(),
            prg_rom: Vec::new(),
            chr_rom: Vec::new(),
            prg_ram: Vec::new(),
            mapper: 0,
        }
    }
    
    /// Read a byte from the address space
    pub fn read(&mut self, addr: u16) -> u8 {
        match addr {
            // RAM: $0000-$1FFF (mirrored every 2KB)
            0x0000..=0x1FFF => {
                let offset = addr & 0x07FF;
                self.ram[offset as usize]
            },
            // PPU registers: $2000-$2007 (mirrored every 8 bytes to $3FFF)
            0x2000..=0x3FFF => {
                // Return 0 for now - PPU will handle this
                0
            },
            // APU and I/O: $4000-$401F
            0x4000..=0x401F => {
                // Return 0 for now - APU will handle this
                0
            },
            // Expansion ROM: $4020-$5FFF
            0x4020..=0x5FFF => {
                0
            },
            // Battery-backed RAM: $6000-$7FFF
            0x6000..=0x7FFF => {
                if !self.prg_ram.is_empty() {
                    let offset = (addr - 0x6000) as usize;
                    if offset < self.prg_ram.len() {
                        self.prg_ram[offset]
                    } else {
                        0
                    }
                } else {
                    0
                }
            },
            // PRG ROM: $8000-$FFFF
            0x8000..=0xFFFF => {
                if self.prg_rom.is_empty() {
                    0
                } else {
                    // For mapper 64 (RAMBO-1), the last 8KB is fixed at $E000-$FFFF
                    // For now, use simple mapping: last 8KB of ROM maps to $E000-$FFFF
                    if self.mapper == 64 {
                        // Mapper 64: fixed bank at end
                        let rom_size = self.prg_rom.len();
                        if addr >= 0xE000 {
                            // Fixed bank: last 8KB of ROM
                            let offset = rom_size - 0x2000 + (addr - 0xE000) as usize;
                            if offset < rom_size {
                                self.prg_rom[offset]
                            } else {
                                0
                            }
                        } else {
                            // Switchable banks - for now, use bank 0
                            let offset = (addr - 0x8000) as usize;
                            if offset < rom_size {
                                self.prg_rom[offset]
                            } else {
                                0
                            }
                        }
                    } else {
                        // Mapper 0 or other: direct mapping
                        let offset = (addr - 0x8000) as usize;
                        if offset < self.prg_rom.len() {
                            self.prg_rom[offset]
                        } else {
                            // Mirror if ROM is smaller
                            self.prg_rom[offset % self.prg_rom.len()]
                        }
                    }
                }
            },
        }
    }
    
    /// Write a byte to the address space
    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            // RAM: $0000-$1FFF (mirrored every 2KB)
            0x0000..=0x1FFF => {
                let offset = addr & 0x07FF;
                self.ram[offset as usize] = value;
            },
            // PPU registers: $2000-$2007
            0x2000..=0x3FFF => {
                // PPU will handle this
            },
            // APU and I/O: $4000-$401F
            0x4000..=0x401F => {
                // APU will handle this
            },
            // Expansion ROM: $4020-$5FFF
            0x4020..=0x5FFF => {
                // Expansion ROM writes
            },
            // Battery-backed RAM: $6000-$7FFF
            0x6000..=0x7FFF => {
                if !self.prg_ram.is_empty() {
                    let offset = (addr - 0x6000) as usize;
                    if offset < self.prg_ram.len() {
                        self.prg_ram[offset] = value;
                    }
                }
            },
            // PRG ROM: $8000-$FFFF (usually read-only, but some mappers allow writes)
            0x8000..=0xFFFF => {
                // Most mappers don't allow writes here
            },
        }
    }
    
    /// Set the PRG ROM data
    pub fn set_prg_rom(&mut self, rom: Vec<u8>) {
        self.prg_rom = rom;
    }
    
    /// Set the CHR ROM data
    pub fn set_chr_rom(&mut self, rom: Vec<u8>) {
        self.chr_rom = rom;
    }
    
    /// Set the PRG RAM data
    pub fn set_prg_ram(&mut self, ram: Vec<u8>) {
        self.prg_ram = ram;
    }
    
    /// Set the mapper number
    pub fn set_mapper(&mut self, mapper: u8) {
        self.mapper = mapper;
    }
    
    /// Get a reference to RAM
    pub fn ram(&self) -> &[u8] {
        &self.ram
    }
    
    /// Get a mutable reference to RAM
    pub fn ram_mut(&mut self) -> &mut [u8] {
        &mut self.ram
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}