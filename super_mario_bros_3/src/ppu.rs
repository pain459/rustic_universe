//! PPU (Picture Processing Unit) Emulation
//! 
//! The NES PPU handles graphics rendering.

/// NES PPU
pub struct Ppu {
    /// Control register
    pub ctrl: u8,
    /// Mask register
    pub mask: u8,
    /// Status register
    pub status: u8,
    /// OAM address
    pub oam_addr: u8,
    /// OAM data
    pub oam_data: u8,
    /// Scroll position
    pub scroll: u8,
    /// Address latch
    pub addr_latch: u8,
    /// Data register
    pub data: u8,
    /// VRAM (2KB for nametables)
    pub vram: [u8; 2048],
    /// Pattern table ROM/RAM
    pub pattern: Vec<u8>,
    /// Palette data
    pub palette: [u8; 32],
    /// OAM (Object Attribute Memory)
    pub oam: [u8; 256],
    /// Frame buffer (256x240 pixels, 4bpp)
    pub framebuffer: Vec<u8>,
    /// Current scanline
    pub scanline: u16,
    /// Current cycle
    pub cycle: u16,
    /// Whether rendering is enabled
    pub rendering_enabled: bool,
}

impl Ppu {
    /// Create a new PPU
    pub fn new() -> Self {
        Self {
            ctrl: 0,
            mask: 0,
            status: 0,
            oam_addr: 0,
            oam_data: 0,
            scroll: 0,
            addr_latch: 0,
            data: 0,
            vram: [0; 2048],
            pattern: Vec::new(),
            palette: [0; 32],
            oam: [0; 256],
            framebuffer: vec![0; 256 * 240 * 4],
            scanline: 0,
            cycle: 0,
            rendering_enabled: false,
        }
    }
    
    /// Reset the PPU
    pub fn reset(&mut self) {
        self.ctrl = 0;
        self.mask = 0;
        self.status = 0;
        self.oam_addr = 0;
        self.scroll = 0;
        self.addr_latch = 0;
        self.data = 0;
        self.scanline = 0;
        self.cycle = 0;
        self.rendering_enabled = false;
    }
    
    /// Step the PPU (called once per CPU cycle)
    pub fn step(&mut self) {
        // PPU rendering logic will go here
    }
    
    /// Read from PPU register
    pub fn read(&mut self, addr: u16) -> u8 {
        match addr & 0x7 {
            0x2 => {
                // PPUSTATUS - read and reset vblank flag
                let status = self.status;
                self.status &= !0x80; // Clear vblank flag
                self.addr_latch = 0;
                status
            },
            0x4 => self.oam_data,
            0x7 => {
                // PPUDATA - read from VRAM
                let value = self.vram[self.data as usize & 0x7FF];
                self.data = self.data.wrapping_add(1);
                value
            },
            _ => 0,
        }
    }
    
    /// Write to PPU register
    pub fn write(&mut self, addr: u16, value: u8) {
        match addr & 0x7 {
            0x0 => self.ctrl = value,
            0x1 => {
                self.mask = value;
                self.rendering_enabled = value & 0x18 != 0;
            },
            0x3 => self.oam_addr = value,
            0x4 => {
                self.oam[self.oam_addr as usize] = value;
                self.oam_addr = self.oam_addr.wrapping_add(1);
            },
            0x5 => {
                if self.addr_latch == 0 {
                    self.scroll = value;
                    self.addr_latch = 1;
                } else {
                    self.scroll = value;
                    self.addr_latch = 0;
                }
            },
            0x6 => {
                if self.addr_latch == 0 {
                    self.data = ((self.data as u16 & 0x00FF) | ((value as u16 & 0x3F) << 8)) as u8;
                    self.addr_latch = 1;
                } else {
                    self.data = ((self.data as u16 & 0xFF00) | value as u16) as u8;
                    self.addr_latch = 0;
                }
            },
            0x7 => {
                self.vram[self.data as usize & 0x7FF] = value;
                self.data = self.data.wrapping_add(1);
            },
            _ => {}
        }
    }
}

impl Default for Ppu {
    fn default() -> Self {
        Self::new()
    }
}