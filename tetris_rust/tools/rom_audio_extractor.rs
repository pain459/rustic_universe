//! NES ROM Audio Extractor
//!
//! Extracts audio sample data from NES ROM files.

use std::fs;
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <rom_file> [output_dir]", args[0]);
        eprintln!("Extracts audio data from NES ROM");
        return;
    }
    
    let rom_path = &args[1];
    let output_dir = args.get(2).map(|s| s.as_str()).unwrap_or("extracted_audio");
    
    println!("Reading ROM: {}", rom_path);
    
    match fs::read(rom_path) {
        Ok(data) => {
            println!("ROM size: {} bytes", data.len());
            
            // Create output directory
            if let Err(e) = fs::create_dir_all(output_dir) {
                eprintln!("Failed to create output directory: {}", e);
                return;
            }
            
            // NES ROM structure:
            // - 16 byte header
            // - PRG ROM (program data)
            // - CHR ROM (character/graphics data)
            
            if data.len() < 16 {
                eprintln!("Invalid ROM: too small");
                return;
            }
            
            // Parse iNES header
            let prg_banks = data[4] as usize;
            let chr_banks = data[5] as usize;
            let mapper = (data[6] >> 4) | (data[7] & 0xF0);
            
            println!("PRG banks: {}", prg_banks);
            println!("CHR banks: {}", chr_banks);
            println!("Mapper: {}", mapper);
            
            let header_size = 16;
            let prg_size = prg_banks * 16384; // 16KB per bank
            let chr_size = chr_banks * 8192;  // 8KB per bank
            
            println!("PRG size: {} bytes", prg_size);
            println!("CHR size: {} bytes", chr_size);
            
            if data.len() < header_size + prg_size + chr_size {
                eprintln!("Warning: ROM size doesn't match header");
            }
            
            // Extract PRG ROM (where audio data is typically stored)
            let prg_data = &data[header_size..header_size + prg_size];
            
            // Save PRG ROM
            let prg_path = format!("{}/prg_rom.bin", output_dir);
            match fs::File::create(&prg_path) {
                Ok(mut file) => {
                    if let Err(e) = file.write_all(prg_data) {
                        eprintln!("Failed to write PRG ROM: {}", e);
                    } else {
                        println!("Extracted PRG ROM to: {}", prg_path);
                    }
                }
                Err(e) => {
                    eprintln!("Failed to create PRG ROM file: {}", e);
                }
            }
            
            // Extract CHR ROM (for reference)
            let chr_data = &data[header_size + prg_size..header_size + prg_size + chr_size];
            
            let chr_path = format!("{}/chr_rom.bin", output_dir);
            match fs::File::create(&chr_path) {
                Ok(mut file) => {
                    if let Err(e) = file.write_all(chr_data) {
                        eprintln!("Failed to write CHR ROM: {}", e);
                    } else {
                        println!("Extracted CHR ROM to: {}", chr_path);
                    }
                }
                Err(e) => {
                    eprintln!("Failed to create CHR ROM file: {}", e);
                }
            }
            
            // Try to find audio data patterns
            println!("\nSearching for audio data patterns...");
            find_audio_patterns(prg_data, output_dir);
            
            println!("\nExtraction complete!");
            println!("Note: NES audio is typically stored as sample data in PRG ROM.");
            println!("You may need to use a specialized NES audio ripper or");
            println!("emulator with audio recording capabilities to extract the actual sounds.");
        }
        Err(e) => {
            eprintln!("Failed to read ROM: {}", e);
        }
    }
}

fn find_audio_patterns(data: &[u8], output_dir: &str) {
    // Look for common audio data patterns
    // NES audio samples are often stored as 4-bit or 8-bit PCM data
    
    let mut sample_count = 0;
    let mut i = 0;
    
    while i < data.len() - 16 {
        // Look for patterns that might indicate audio samples
        // This is a heuristic approach - real extraction would need more sophisticated analysis
        
        // Check for sequences of small values (potential audio samples)
        let mut is_audio_like = true;
        let mut sample_values = Vec::new();
        
        for j in 0..16 {
            let byte = data[i + j];
            // Audio samples are often in a limited range
            if byte > 127 && byte < 200 {
                is_audio_like = false;
                break;
            }
            sample_values.push(byte);
        }
        
        if is_audio_like && sample_values.len() == 16 {
            // Potential audio sample found
            let sample_path = format!("{}/potential_sample_{:04x}.bin", output_dir, i);
            if let Ok(mut file) = fs::File::create(&sample_path) {
                if file.write_all(&sample_values).is_ok() {
                    sample_count += 1;
                    if sample_count <= 10 {
                        println!("Found potential audio sample at offset 0x{:04x}", i);
                    }
                }
            }
        }
        
        i += 1;
    }
    
    if sample_count > 10 {
        println!("... and {} more potential samples", sample_count - 10);
    }
    
    println!("Found {} potential audio samples", sample_count);
    println!("Note: These are heuristic detections and may not be actual audio data.");
}