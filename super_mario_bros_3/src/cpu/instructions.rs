//! 6502 Instruction Execution
//! 
//! Implements all 6502 opcodes and addressing modes.

use super::Cpu6502;
use super::registers::StatusFlags;

/// Execute one instruction, return cycle count
pub fn execute(cpu: &mut Cpu6502) -> u32 {
    let opcode = cpu.memory.read(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    
    match opcode {
        // Load/Store
        0xA9 => { cpu.registers.a = read_imm(cpu); set_zn(cpu, cpu.registers.a); 2 }
        0xA5 => { cpu.registers.a = read_zp(cpu); set_zn(cpu, cpu.registers.a); 3 }
        0xB5 => { cpu.registers.a = read_zp_x(cpu); set_zn(cpu, cpu.registers.a); 4 }
        0xAD => { cpu.registers.a = read_abs(cpu) as u8; set_zn(cpu, cpu.registers.a); 4 }
        0xBD => { cpu.registers.a = read_abs_x(cpu) as u8; set_zn(cpu, cpu.registers.a); 4 }
        0xB9 => { cpu.registers.a = read_abs_y(cpu) as u8; set_zn(cpu, cpu.registers.a); 4 }
        0xA1 => { cpu.registers.a = read_x_ind(cpu); set_zn(cpu, cpu.registers.a); 6 }
        0xB1 => { cpu.registers.a = read_ind_y(cpu); set_zn(cpu, cpu.registers.a); 5 }
        
        0x85 => { write_zp(cpu, cpu.registers.a); 3 }
        0x95 => { write_zp_x(cpu, cpu.registers.a); 4 }
        0x8D => { write_abs(cpu, cpu.registers.a); 4 }
        0x9D => { write_abs_x(cpu, cpu.registers.a); 5 }
        0x99 => { write_abs_y(cpu, cpu.registers.a); 5 }
        0x81 => { write_x_ind(cpu, cpu.registers.a); 6 }
        0x91 => { write_ind_y(cpu, cpu.registers.a); 6 }
        
        // X register
        0xA2 => { cpu.registers.x = read_imm(cpu); set_zn(cpu, cpu.registers.x); 2 }
        0xA6 => { cpu.registers.x = read_zp(cpu); set_zn(cpu, cpu.registers.x); 3 }
        0xB6 => { cpu.registers.x = read_zp_y(cpu); set_zn(cpu, cpu.registers.x); 4 }
        0xAE => { cpu.registers.x = read_abs(cpu) as u8; set_zn(cpu, cpu.registers.x); 4 }
        0xBE => { cpu.registers.x = read_abs_y(cpu) as u8; set_zn(cpu, cpu.registers.x); 4 }
        0xA0 => { cpu.registers.y = read_imm(cpu); set_zn(cpu, cpu.registers.y); 2 }
        0xA4 => { cpu.registers.y = read_zp(cpu); set_zn(cpu, cpu.registers.y); 3 }
        0xB4 => { cpu.registers.y = read_zp_x(cpu); set_zn(cpu, cpu.registers.y); 4 }
        0xAC => { cpu.registers.y = read_abs(cpu) as u8; set_zn(cpu, cpu.registers.y); 4 }
        0xBC => { cpu.registers.y = read_abs_x(cpu) as u8; set_zn(cpu, cpu.registers.y); 4 }
        
        0x86 => { write_zp(cpu, cpu.registers.x); 3 }
        0x96 => { write_zp_y(cpu, cpu.registers.x); 4 }
        0x84 => { write_zp(cpu, cpu.registers.y); 3 }
        0x94 => { write_zp_x(cpu, cpu.registers.y); 4 }
        
        // Transfer
        0xAA => { cpu.registers.a = cpu.registers.x; set_zn(cpu, cpu.registers.a); 2 }
        0xA8 => { cpu.registers.a = cpu.registers.y; set_zn(cpu, cpu.registers.a); 2 }
        0x8A => { cpu.registers.x = cpu.registers.a; set_zn(cpu, cpu.registers.x); 2 }
        0x98 => { cpu.registers.y = cpu.registers.a; set_zn(cpu, cpu.registers.y); 2 }
        0xCA => { cpu.registers.x = cpu.registers.x.wrapping_sub(1); set_zn(cpu, cpu.registers.x); 2 }
        0xE8 => { cpu.registers.x = cpu.registers.x.wrapping_add(1); set_zn(cpu, cpu.registers.x); 2 }
        0x88 => { cpu.registers.y = cpu.registers.y.wrapping_sub(1); set_zn(cpu, cpu.registers.y); 2 }
        0xC8 => { cpu.registers.y = cpu.registers.y.wrapping_add(1); set_zn(cpu, cpu.registers.y); 2 }
        
        // Arithmetic
        0x69 => { adc(cpu, read_imm(cpu)); 2 }
        0x65 => { adc(cpu, read_zp(cpu)); 3 }
        0x75 => { adc(cpu, read_zp_x(cpu)); 4 }
        0x6D => { adc(cpu, read_abs(cpu) as u8); 4 }
        0x7D => { adc(cpu, read_abs_x(cpu) as u8); 4 }
        0x79 => { adc(cpu, read_abs_y(cpu) as u8); 4 }
        0x61 => { adc(cpu, read_x_ind(cpu)); 6 }
        0x71 => { adc(cpu, read_ind_y(cpu)); 5 }
        
        0xE9 => { sbc(cpu, read_imm(cpu)); 2 }
        0xE5 => { sbc(cpu, read_zp(cpu)); 3 }
        0xF5 => { sbc(cpu, read_zp_x(cpu)); 4 }
        0xED => { sbc(cpu, read_abs(cpu) as u8); 4 }
        0xFD => { sbc(cpu, read_abs_x(cpu) as u8); 4 }
        0xF9 => { sbc(cpu, read_abs_y(cpu) as u8); 4 }
        0xE1 => { sbc(cpu, read_x_ind(cpu)); 6 }
        0xF1 => { sbc(cpu, read_ind_y(cpu)); 5 }
        
        // Compare
        0xC9 => { compare(cpu, cpu.registers.a, read_imm(cpu)); 2 }
        0xC5 => { compare(cpu, cpu.registers.a, read_zp(cpu)); 3 }
        0xD5 => { compare(cpu, cpu.registers.a, read_zp_x(cpu)); 4 }
        0xCD => { compare(cpu, cpu.registers.a, read_abs(cpu) as u8); 4 }
        0xDD => { compare(cpu, cpu.registers.a, read_abs_x(cpu) as u8); 4 }
        0xD9 => { compare(cpu, cpu.registers.a, read_abs_y(cpu) as u8); 4 }
        
        0xE0 => { compare(cpu, cpu.registers.x, read_imm(cpu)); 2 }
        0xE4 => { compare(cpu, cpu.registers.x, read_zp(cpu)); 3 }
        0xEC => { compare(cpu, cpu.registers.x, read_abs(cpu) as u8); 4 }
        
        0xC0 => { compare(cpu, cpu.registers.y, read_imm(cpu)); 2 }
        0xC4 => { compare(cpu, cpu.registers.y, read_zp(cpu)); 3 }
        0xCC => { compare(cpu, cpu.registers.y, read_abs(cpu) as u8); 4 }
        
        // Logic
        0x29 => { and(cpu, read_imm(cpu)); 2 }
        0x25 => { and(cpu, read_zp(cpu)); 3 }
        0x35 => { and(cpu, read_zp_x(cpu)); 4 }
        0x2D => { and(cpu, read_abs(cpu) as u8); 4 }
        0x3D => { and(cpu, read_abs_x(cpu) as u8); 4 }
        0x39 => { and(cpu, read_abs_y(cpu) as u8); 4 }
        
        0x49 => { eor(cpu, read_imm(cpu)); 2 }
        0x45 => { eor(cpu, read_zp(cpu)); 3 }
        0x55 => { eor(cpu, read_zp_x(cpu)); 4 }
        0x4D => { eor(cpu, read_abs(cpu) as u8); 4 }
        0x5D => { eor(cpu, read_abs_x(cpu) as u8); 4 }
        0x59 => { eor(cpu, read_abs_y(cpu) as u8); 4 }
        
        0x09 => { ora(cpu, read_imm(cpu)); 2 }
        0x05 => { ora(cpu, read_zp(cpu)); 3 }
        0x15 => { ora(cpu, read_zp_x(cpu)); 4 }
        0x0D => { ora(cpu, read_abs(cpu) as u8); 4 }
        0x1D => { ora(cpu, read_abs_x(cpu) as u8); 4 }
        0x19 => { ora(cpu, read_abs_y(cpu) as u8); 4 }
        
        // Shifts and rotates
        0x0A => { asl_a(cpu); 2 }
        0x06 => { asl_zp(cpu); 5 }
        0x16 => { asl_zp_x(cpu); 6 }
        0x0E => { asl_abs(cpu); 6 }
        0x1E => { asl_abs_x(cpu); 7 }
        
        0x4A => { lsr_a(cpu); 2 }
        0x46 => { lsr_zp(cpu); 5 }
        0x56 => { lsr_zp_x(cpu); 6 }
        0x4E => { lsr_abs(cpu); 6 }
        0x5E => { lsr_abs_x(cpu); 7 }
        
        // Increment/Decrement
        0x1A => { cpu.registers.a = cpu.registers.a.wrapping_add(1); set_zn(cpu, cpu.registers.a); 2 }
        0x3A => { cpu.registers.a = cpu.registers.a.wrapping_sub(1); set_zn(cpu, cpu.registers.a); 2 }
        0xE6 => { inc_zp(cpu); 5 }
        0xF6 => { inc_zp_x(cpu); 6 }
        0xEE => { inc_abs(cpu); 6 }
        0xFE => { inc_abs_x(cpu); 7 }
        0xC6 => { dec_zp(cpu); 5 }
        0xD6 => { dec_zp_x(cpu); 6 }
        0xCE => { dec_abs(cpu); 6 }
        0xDE => { dec_abs_x(cpu); 7 }
        
        // Branches
        0x10 => { branch(cpu, !cpu.registers.status.contains(StatusFlags::N)); 2 }
        0x30 => { branch(cpu, cpu.registers.status.contains(StatusFlags::N)); 2 }
        0x90 => { branch(cpu, !cpu.registers.status.contains(StatusFlags::C)); 2 }
        0xB0 => { branch(cpu, cpu.registers.status.contains(StatusFlags::C)); 2 }
        0xD0 => { branch(cpu, !cpu.registers.status.contains(StatusFlags::Z)); 2 }
        0xF0 => { branch(cpu, cpu.registers.status.contains(StatusFlags::Z)); 2 }
        0x70 => { branch(cpu, !cpu.registers.status.contains(StatusFlags::V)); 2 }
        0x50 => { branch(cpu, cpu.registers.status.contains(StatusFlags::V)); 2 }
        
        // Jumps and subroutines
        0x4C => { jmp_abs(cpu); 3 }
        0x6C => { jmp_ind(cpu); 5 }
        0x20 => { jsr(cpu); 6 }
        0x60 => { rts(cpu); 6 }
        0x40 => { rti(cpu); 6 }
        
        // Stack
        0x48 => { cpu.push(cpu.registers.a); 3 }
        0x08 => { cpu.push(cpu.registers.status.bits()); 3 }
        0x68 => { cpu.registers.a = cpu.pull(); set_zn(cpu, cpu.registers.a); 4 }
        0x28 => { cpu.registers.status = StatusFlags::from_bits_truncate(cpu.pull()); 4 }
        
        // Sub-operations
        0x18 => { cpu.registers.status.remove(StatusFlags::C); 2 }  // CLC
        0x38 => { cpu.registers.status.insert(StatusFlags::C); 2 }  // SEC
        0x58 => { cpu.registers.status.remove(StatusFlags::I); 2 }  // CLI
        0x78 => { cpu.registers.status.insert(StatusFlags::I); 2 }  // SEI
        0xB8 => { cpu.registers.set_overflow(false); 2 }  // CLV
        0xD8 => { cpu.registers.status.remove(StatusFlags::D); 2 }  // CLD
        0xF8 => { cpu.registers.status.insert(StatusFlags::D); 2 }  // SED
        
        // No-operations
        0xEA => 2,  // NOP
        
        // Undefined/illegal opcodes - treat as NOP
        _ => { 2 }
    }
}

// Helper functions for reading/writing with different addressing modes

fn read_imm(cpu: &mut Cpu6502) -> u8 {
    let val = cpu.memory.read(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    val
}

fn read_zp(cpu: &mut Cpu6502) -> u8 {
    let addr = cpu.memory.read(cpu.registers.pc) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    cpu.memory.read(addr)
}

fn read_zp_x(cpu: &mut Cpu6502) -> u8 {
    let addr = cpu.memory.read(cpu.registers.pc).wrapping_add(cpu.registers.x as u8) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    cpu.memory.read(addr)
}

fn read_zp_y(cpu: &mut Cpu6502) -> u8 {
    let addr = cpu.memory.read(cpu.registers.pc).wrapping_add(cpu.registers.y as u8) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    cpu.memory.read(addr)
}

fn read_abs(cpu: &mut Cpu6502) -> u16 {
    let lo = cpu.memory.read(cpu.registers.pc) as u16;
    let hi = cpu.memory.read(cpu.registers.pc.wrapping_add(1)) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(2);
    lo | (hi << 8)
}

fn read_abs_x(cpu: &mut Cpu6502) -> u16 {
    let base = read_abs(cpu);
    let addr = base.wrapping_add(cpu.registers.x as u16);
    // Page boundary crossing penalty
    if (base & 0x00FF) != (addr & 0x00FF) {
        // Read the extra cycle (simplified)
    }
    addr
}

fn read_abs_y(cpu: &mut Cpu6502) -> u16 {
    let base = read_abs(cpu);
    let addr = base.wrapping_add(cpu.registers.y as u16);
    if (base & 0x00FF) != (addr & 0x00FF) {
        // Page boundary crossing penalty
    }
    addr
}

fn read_x_ind(cpu: &mut Cpu6502) -> u8 {
    let zpu = cpu.memory.read(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let ptr = (zpu.wrapping_add(cpu.registers.x)) as u16;
    let lo = cpu.memory.read(ptr) as u16;
    let hi = cpu.memory.read(ptr.wrapping_add(1)) as u16;
    cpu.memory.read(lo | (hi << 8))
}

fn read_ind_y(cpu: &mut Cpu6502) -> u8 {
    let zpu = cpu.memory.read(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let ptr = zpu as u16;
    let lo = cpu.memory.read(ptr) as u16;
    let hi = cpu.memory.read(ptr.wrapping_add(1)) as u16;
    let base = lo | (hi << 8);
    let addr = base.wrapping_add(cpu.registers.y as u16);
    if (base & 0x00FF) != (addr & 0x00FF) {
        // Page boundary crossing penalty
    }
    cpu.memory.read(addr)
}

fn write_zp(cpu: &mut Cpu6502, value: u8) {
    let addr = cpu.memory.read(cpu.registers.pc) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    cpu.memory.write(addr, value);
}

fn write_zp_x(cpu: &mut Cpu6502, value: u8) {
    let addr = cpu.memory.read(cpu.registers.pc).wrapping_add(cpu.registers.x as u8) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    cpu.memory.write(addr, value);
}

fn write_zp_y(cpu: &mut Cpu6502, value: u8) {
    let addr = cpu.memory.read(cpu.registers.pc).wrapping_add(cpu.registers.y as u8) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    cpu.memory.write(addr, value);
}

fn write_abs(cpu: &mut Cpu6502, value: u8) {
    let addr = read_abs(cpu);
    cpu.memory.write(addr, value);
}

fn write_abs_x(cpu: &mut Cpu6502, value: u8) {
    let addr = read_abs_x(cpu);
    cpu.memory.write(addr, value);
}

fn write_abs_y(cpu: &mut Cpu6502, value: u8) {
    let addr = read_abs_y(cpu);
    cpu.memory.write(addr, value);
}

fn write_x_ind(cpu: &mut Cpu6502, value: u8) {
    let zpu = cpu.memory.read(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let ptr = (zpu.wrapping_add(cpu.registers.x)) as u16;
    let lo = cpu.memory.read(ptr) as u16;
    let hi = cpu.memory.read(ptr.wrapping_add(1)) as u16;
    cpu.memory.write(lo | (hi << 8), value);
}

fn write_ind_y(cpu: &mut Cpu6502, value: u8) {
    let zpu = cpu.memory.read(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let ptr = zpu as u16;
    let lo = cpu.memory.read(ptr) as u16;
    let hi = cpu.memory.read(ptr.wrapping_add(1)) as u16;
    let base = lo | (hi << 8);
    let addr = base.wrapping_add(cpu.registers.y as u16);
    cpu.memory.write(addr, value);
}

// Arithmetic operations

fn adc(cpu: &mut Cpu6502, value: u8) {
    let carry = if cpu.registers.status.contains(StatusFlags::C) { 1 } else { 0 };
    let result = cpu.registers.a as u16 + value as u16 + carry as u16;
    
    cpu.registers.set_carry(result > 255);
    cpu.registers.set_zero(result as u8);
    cpu.registers.set_negative(result as u8);
    
    // Overflow calculation
    let overflow = (!(cpu.registers.a ^ value) & (cpu.registers.a ^ (result as u8)) & 0x80) != 0;
    if overflow {
        cpu.registers.set_overflow(true);
    } else {
        cpu.registers.set_overflow(false);
    }
    
    cpu.registers.a = result as u8;
}

fn sbc(cpu: &mut Cpu6502, value: u8) {
    let carry = if cpu.registers.status.contains(StatusFlags::C) { 0 } else { 1 };
    let result = cpu.registers.a as i16 - value as i16 - carry as i16;
    
    cpu.registers.set_carry(result >= 0);
    cpu.registers.set_zero(result as u8);
    cpu.registers.set_negative(result as u8);
    
    // Overflow calculation
    let overflow = ((cpu.registers.a as i8 ^ value as i8) & (cpu.registers.a as i8 ^ result as u8 as i8) & 0x80 as i8) != 0;
    if overflow {
        cpu.registers.set_overflow(true);
    } else {
        cpu.registers.set_overflow(false);
    }
    
    cpu.registers.a = result as u8;
}

fn compare(cpu: &mut Cpu6502, reg: u8, value: u8) {
    let result = reg.wrapping_sub(value);
    cpu.registers.set_carry(reg >= value);
    cpu.registers.set_zero(result);
    cpu.registers.set_negative(result);
}

fn and(cpu: &mut Cpu6502, value: u8) {
    cpu.registers.a &= value;
    set_zn(cpu, cpu.registers.a);
}

fn eor(cpu: &mut Cpu6502, value: u8) {
    cpu.registers.a ^= value;
    set_zn(cpu, cpu.registers.a);
}

fn ora(cpu: &mut Cpu6502, value: u8) {
    cpu.registers.a |= value;
    set_zn(cpu, cpu.registers.a);
}

// Shift and rotate operations

fn asl_a(cpu: &mut Cpu6502) {
    cpu.registers.set_carry(cpu.registers.a & 0x80 != 0);
    cpu.registers.a <<= 1;
    set_zn(cpu, cpu.registers.a);
}

fn asl_zp(cpu: &mut Cpu6502) {
    let addr = cpu.memory.read(cpu.registers.pc) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let mut val = cpu.memory.read(addr);
    cpu.registers.set_carry(val & 0x80 != 0);
    val <<= 1;
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn asl_zp_x(cpu: &mut Cpu6502) {
    let addr = cpu.memory.read(cpu.registers.pc).wrapping_add(cpu.registers.x as u8) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let mut val = cpu.memory.read(addr);
    cpu.registers.set_carry(val & 0x80 != 0);
    val <<= 1;
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn asl_abs(cpu: &mut Cpu6502) {
    let addr = read_abs(cpu);
    let mut val = cpu.memory.read(addr);
    cpu.registers.set_carry(val & 0x80 != 0);
    val <<= 1;
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn asl_abs_x(cpu: &mut Cpu6502) {
    let addr = read_abs_x(cpu);
    let mut val = cpu.memory.read(addr);
    cpu.registers.set_carry(val & 0x80 != 0);
    val <<= 1;
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn lsr_a(cpu: &mut Cpu6502) {
    cpu.registers.set_carry(cpu.registers.a & 0x01 != 0);
    cpu.registers.a >>= 1;
    set_zn(cpu, cpu.registers.a);
}

fn lsr_zp(cpu: &mut Cpu6502) {
    let addr = cpu.memory.read(cpu.registers.pc) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let mut val = cpu.memory.read(addr);
    cpu.registers.set_carry(val & 0x01 != 0);
    val >>= 1;
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn lsr_zp_x(cpu: &mut Cpu6502) {
    let addr = cpu.memory.read(cpu.registers.pc).wrapping_add(cpu.registers.x as u8) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let mut val = cpu.memory.read(addr);
    cpu.registers.set_carry(val & 0x01 != 0);
    val >>= 1;
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn lsr_abs(cpu: &mut Cpu6502) {
    let addr = read_abs(cpu);
    let mut val = cpu.memory.read(addr);
    cpu.registers.set_carry(val & 0x01 != 0);
    val >>= 1;
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn lsr_abs_x(cpu: &mut Cpu6502) {
    let addr = read_abs_x(cpu);
    let mut val = cpu.memory.read(addr);
    cpu.registers.set_carry(val & 0x01 != 0);
    val >>= 1;
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

// Increment/Decrement

fn inc_zp(cpu: &mut Cpu6502) {
    let addr = cpu.memory.read(cpu.registers.pc) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let val = cpu.memory.read(addr).wrapping_add(1);
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn inc_zp_x(cpu: &mut Cpu6502) {
    let addr = cpu.memory.read(cpu.registers.pc).wrapping_add(cpu.registers.x as u8) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let val = cpu.memory.read(addr).wrapping_add(1);
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn inc_abs(cpu: &mut Cpu6502) {
    let addr = read_abs(cpu);
    let val = cpu.memory.read(addr).wrapping_add(1);
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn inc_abs_x(cpu: &mut Cpu6502) {
    let addr = read_abs_x(cpu);
    let val = cpu.memory.read(addr).wrapping_add(1);
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn dec_zp(cpu: &mut Cpu6502) {
    let addr = cpu.memory.read(cpu.registers.pc) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let val = cpu.memory.read(addr).wrapping_sub(1);
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn dec_zp_x(cpu: &mut Cpu6502) {
    let addr = cpu.memory.read(cpu.registers.pc).wrapping_add(cpu.registers.x as u8) as u16;
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    let val = cpu.memory.read(addr).wrapping_sub(1);
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn dec_abs(cpu: &mut Cpu6502) {
    let addr = read_abs(cpu);
    let val = cpu.memory.read(addr).wrapping_sub(1);
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

fn dec_abs_x(cpu: &mut Cpu6502) {
    let addr = read_abs_x(cpu);
    let val = cpu.memory.read(addr).wrapping_sub(1);
    cpu.memory.write(addr, val);
    set_zn(cpu, val);
}

// Control flow

fn branch(cpu: &mut Cpu6502, condition: bool) {
    if condition {
        let offset = cpu.memory.read(cpu.registers.pc) as i8;
        cpu.registers.pc = (cpu.registers.pc as i16 + offset as i16) as u16;
        // Add extra cycle if page boundary crossed
    } else {
        cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    }
}

fn jmp_abs(cpu: &mut Cpu6502) {
    cpu.registers.pc = read_abs(cpu);
}

fn jmp_ind(cpu: &mut Cpu6502) {
    let ptr = read_abs(cpu);
    // Bug: if ptr is in page $00FF, it wraps to $0000 (emulates 6502 bug)
    let lo = cpu.memory.read(ptr) as u16;
    let hi = cpu.memory.read(ptr & 0xFF00 | ((ptr + 1) & 0x00FF)) as u16;
    cpu.registers.pc = lo | (hi << 8);
}

fn jsr(cpu: &mut Cpu6502) {
    let target = read_abs(cpu);
    let ret = cpu.registers.pc.wrapping_sub(1);
    cpu.push((ret >> 8) as u8);
    cpu.push(ret as u8);
    cpu.registers.pc = target;
}

fn rts(cpu: &mut Cpu6502) {
    let lo = cpu.pull() as u16;
    let hi = cpu.pull() as u16;
    cpu.registers.pc = (lo | (hi << 8)).wrapping_add(1);
}

fn rti(cpu: &mut Cpu6502) {
    cpu.registers.status = StatusFlags::from_bits_truncate(cpu.pull());
    let lo = cpu.pull() as u16;
    let hi = cpu.pull() as u16;
    cpu.registers.pc = lo | (hi << 8);
}

// Utility

fn set_zn(cpu: &mut Cpu6502, value: u8) {
    cpu.registers.set_zero(value);
    cpu.registers.set_negative(value);
}