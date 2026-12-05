//! MOS 6502 CPU Emulation
//! 
//! Implements the 6502 CPU as used in the NES (2A03 variant).
//! This is the core of the NES hardware emulation.

pub mod memory;
pub mod instructions;
pub mod registers;

use registers::Registers;
use memory::Memory;

/// The 6502 CPU state
pub struct Cpu6502 {
    /// CPU registers
    pub registers: Registers,
    /// System memory (64KB address space)
    pub memory: Memory,
    /// Cycle counter for timing
    pub cycle_count: u64,
    /// Whether the CPU is halted
    pub halted: bool,
    /// NMI pending flag
    pub nmi_pending: bool,
    /// IRQ pending flag
    pub irq_pending: bool,
}

impl Cpu6502 {
    /// Create a new CPU instance
    pub fn new() -> Self {
        Self {
            registers: Registers::new(),
            memory: Memory::new(),
            cycle_count: 0,
            halted: false,
            nmi_pending: false,
            irq_pending: false,
        }
    }
    
    /// Reset the CPU (called on system reset)
    pub fn reset(&mut self) {
        self.registers.reset();
        self.cycle_count = 0;
        self.halted = false;
        self.nmi_pending = false;
        self.irq_pending = false;
        
        // Read reset vector from $FFFC-$FFFD
        let lo = self.memory.read(0xFFFC) as u16;
        let hi = self.memory.read(0xFFFD) as u16;
        self.registers.pc = lo | (hi << 8);
    }
    
    /// Execute one instruction
    pub fn step(&mut self) -> u32 {
        if self.halted {
            return 0;
        }
        
        let cycles = instructions::execute(self);
        self.cycle_count += cycles as u64;
        cycles
    }
    
    /// Trigger a Non-Maskable Interrupt
    pub fn trigger_nmi(&mut self) {
        self.nmi_pending = true;
    }
    
    /// Trigger an Interrupt Request
    pub fn trigger_irq(&mut self) {
        self.irq_pending = true;
    }
    
    /// Handle interrupts
    #[allow(dead_code)]
    fn handle_interrupts(&mut self) {
        if self.nmi_pending {
            self.nmi_pending = false;
            self.handle_nmi();
        }
        
        if self.irq_pending && !self.registers.status.contains(registers::StatusFlags::I) {
            self.irq_pending = false;
            self.handle_irq();
        }
    }
    
    /// Non-Maskable Interrupt handler
    #[allow(dead_code)]
    fn handle_nmi(&mut self) {
        let pc = self.registers.pc;
        self.push((pc >> 8) as u8);
        self.push(pc as u8);
        
        self.registers.status.remove(registers::StatusFlags::B);
        self.registers.status.remove(registers::StatusFlags::U);
        // Bit 5 is always set
        self.registers.status.insert(registers::StatusFlags::U);
        
        // Read NMI vector from $FFFA-$FFFB
        let lo = self.memory.read(0xFFFA) as u16;
        let hi = self.memory.read(0xFFFB) as u16;
        self.registers.pc = lo | (hi << 8);
    }
    
    /// Interrupt Request handler
    #[allow(dead_code)]
    fn handle_irq(&mut self) {
        let pc = self.registers.pc;
        self.push((pc >> 8) as u8);
        self.push(pc as u8);
        
        self.registers.status.insert(registers::StatusFlags::I);
        self.registers.status.remove(registers::StatusFlags::B);
        self.registers.status.insert(registers::StatusFlags::U);
        
        // Read IRQ/BRK vector from $FFFE-$FFFF
        let lo = self.memory.read(0xFFFE) as u16;
        let hi = self.memory.read(0xFFFF) as u16;
        self.registers.pc = lo | (hi << 8);
    }
    
    /// Push a byte onto the stack
    pub fn push(&mut self, value: u8) {
        let addr = 0x0100 | self.registers.sp as u16;
        self.memory.write(addr, value);
        self.registers.sp = self.registers.sp.wrapping_sub(1);
    }
    
    /// Pull a byte from the stack
    pub fn pull(&mut self) -> u8 {
        self.registers.sp = self.registers.sp.wrapping_add(1);
        let addr = 0x0100 | self.registers.sp as u16;
        self.memory.read(addr)
    }
    
    /// Read a 16-bit value (little-endian)
    pub fn read_u16(&mut self, addr: u16) -> u16 {
        let lo = self.memory.read(addr) as u16;
        let hi = self.memory.read(addr.wrapping_add(1)) as u16;
        lo | (hi << 8)
    }
    
    /// Write a 16-bit value (little-endian)
    pub fn write_u16(&mut self, addr: u16, value: u16) {
        self.memory.write(addr, value as u8);
        self.memory.write(addr.wrapping_add(1), (value >> 8) as u8);
    }
}

impl Default for Cpu6502 {
    fn default() -> Self {
        Self::new()
    }
}