//! Super Mario Bros. 3 - Main Entry Point
//! 
//! Loads the ROM and begins reverse engineering / execution.

use super_mario_bros_3::cartridge::Cartridge;
use super_mario_bros_3::cpu::Cpu6502;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <rom_file.nes>", args[0]);
        eprintln!("Example: {} ../ROMS/Super Mario Bros. 3 (USA) (Rev 1).nes", args[0]);
        process::exit(1);
    }
    
    let rom_path = &args[1];
    println!("Loading ROM: {}", rom_path);
    
    // Load the cartridge
    let cart = match Cartridge::load(rom_path) {
        Ok(cart) => cart,
        Err(e) => {
            eprintln!("Error loading ROM: {}", e);
            process::exit(1);
        }
    };
    
    println!("ROM loaded successfully!");
    println!("  Mapper: {}", cart.mapper());
    println!("  PRG Size: {} bytes ({} KB)", cart.prg_size(), cart.prg_size() / 1024);
    println!("  CHR Size: {} bytes ({} KB)", cart.chr_size(), cart.chr_size() / 1024);
    println!("  Battery: {}", cart.has_battery);
    println!("  Trainer: {}", cart.has_trainer);
    println!("  Bank Switching: {}", cart.uses_bank_switching());
    println!();
    
    // Create CPU and load ROM
    let mut cpu = Cpu6502::new();
    cpu.memory.set_prg_rom(cart.prg_rom.clone());
    cpu.memory.set_chr_rom(cart.chr_rom.clone());
    cpu.memory.set_mapper(cart.mapper());
    
    if !cart.prg_ram.is_empty() {
        cpu.memory.set_prg_ram(cart.prg_ram.clone());
    }
    
    // Reset the CPU
    cpu.reset();
    
    println!("CPU initialized");
    println!("  Reset vector: ${:04X}", cpu.registers.pc);
    println!();
    
    // For now, just disassemble the first few instructions
    println!("Disassembling reset handler:");
    println!("============================");
    
    for i in 0..32 {
        let addr = cpu.registers.pc.wrapping_add(i as u16);
        let byte = cpu.memory.read(addr);
        println!("  ${:04X}: {:02X}", addr, byte);
    }
    
    println!();
    println!("ROM analysis complete.");
    println!("This is the beginning of the reverse engineering process.");
    println!("Next steps:");
    println!("  1. Implement PPU (graphics)");
    println!("  2. Implement APU (audio)");
    println!("  3. Implement controller input");
    println!("  4. Map out game logic");
    println!("  5. Reimplement in Rust");
}