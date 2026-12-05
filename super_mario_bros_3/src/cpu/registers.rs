//! CPU Registers
//! 
//! The 6502 has a minimal register set: A (accumulator), X, Y (index registers),
//! PC (program counter), SP (stack pointer), and Status flags.

use bitflags::bitflags;

bitflags! {
    /// Status register flags
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct StatusFlags: u8 {
        /// Carry
        const C = 0x01;
        /// Zero
        const Z = 0x02;
        /// Interrupt Disable
        const I = 0x04;
        /// Decimal (unused on NES)
        const D = 0x08;
        /// Break Command
        const B = 0x10;
        /// Always 1
        const U = 0x20;
        /// Overflow
        const V = 0x40;
        /// Negative
        const N = 0x80;
    }
}

/// CPU Registers
#[derive(Debug, Clone)]
pub struct Registers {
    /// Accumulator
    pub a: u8,
    /// X index register
    pub x: u8,
    /// Y index register
    pub y: u8,
    /// Program counter
    pub pc: u16,
    /// Stack pointer (offset from $0100)
    pub sp: u8,
    /// Status flags
    pub status: StatusFlags,
}

impl Registers {
    /// Create new registers in reset state
    pub fn new() -> Self {
        Self {
            a: 0,
            x: 0,
            y: 0,
            pc: 0,
            sp: 0xFD, // NES starts with SP = $FD
            status: StatusFlags::empty() | StatusFlags::U,
        }
    }
    
    /// Reset registers to power-on state
    pub fn reset(&mut self) {
        self.a = 0;
        self.x = 0;
        self.y = 0;
        self.pc = 0;
        self.sp = 0xFD;
        self.status = StatusFlags::empty() | StatusFlags::U;
    }
    
    /// Set the Zero flag based on a value
    pub fn set_zero(&mut self, value: u8) {
        if value == 0 {
            self.status.insert(StatusFlags::Z);
        } else {
            self.status.remove(StatusFlags::Z);
        }
    }
    
    /// Set the Negative flag based on a value
    pub fn set_negative(&mut self, value: u8) {
        if value & 0x80 != 0 {
            self.status.insert(StatusFlags::N);
        } else {
            self.status.remove(StatusFlags::N);
        }
    }
    
    /// Set the Carry flag
    pub fn set_carry(&mut self, carry: bool) {
        if carry {
            self.status.insert(StatusFlags::C);
        } else {
            self.status.remove(StatusFlags::C);
        }
    }
    
    /// Set the Overflow flag
    pub fn set_overflow(&mut self, overflow: bool) {
        if overflow {
            self.status.insert(StatusFlags::V);
        } else {
            self.status.remove(StatusFlags::V);
        }
    }
}

impl Default for Registers {
    fn default() -> Self {
        Self::new()
    }
}