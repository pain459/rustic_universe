//! NES Audio Sample Converter
//!
//! Converts extracted NES audio samples to WAV files for playback.

use std::fs;
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <input_dir> [output_dir]", args[0]);
        eprintln!("Converts potential audio samples to WAV files");
        return;
    }
    
    let input_dir = &args[1];
    let output_dir = args.get(2).map(|s| s.as_str()).unwrap_or("converted_audio");
    
    println!("Converting audio samples from: {}", input_dir);
    println!("Output directory: {}", output_dir);
    
    // Create output directory
    if let Err(e) = fs::create_dir_all(output_dir) {
        eprintln!("Failed to create output directory: {}", e);
        return;
    }
    
    // Read all .bin files from input directory
    let entries = match fs::read_dir(input_dir) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Failed to read input directory: {}", e);
            return;
        }
    };
    
    let mut converted_count = 0;
    
    for entry in entries {
        if let Ok(entry) = entry {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("bin") {
                if let Ok(data) = fs::read(&path) {
                    // Convert 8-bit unsigned samples to 16-bit signed
                    let mut wav_samples = Vec::new();
                    
                    for &byte in &data {
                        // Convert 8-bit unsigned (0-255) to 16-bit signed (-32768 to 32767)
                        let sample = ((byte as i16) - 128) * 256;
                        wav_samples.extend_from_slice(&sample.to_le_bytes());
                    }
                    
                    // Create WAV header
                    let mut wav_data = Vec::new();
                    
                    // RIFF header
                    wav_data.extend_from_slice(b"RIFF");
                    wav_data.extend_from_slice(&((wav_samples.len() + 36) as u32).to_le_bytes());
                    wav_data.extend_from_slice(b"WAVE");
                    
                    // fmt chunk
                    wav_data.extend_from_slice(b"fmt ");
                    wav_data.extend_from_slice(&16u32.to_le_bytes()); // Chunk size
                    wav_data.extend_from_slice(&1u16.to_le_bytes());  // Audio format (PCM)
                    wav_data.extend_from_slice(&1u16.to_le_bytes());  // Number of channels
                    wav_data.extend_from_slice(&22050u32.to_le_bytes()); // Sample rate
                    wav_data.extend_from_slice(&44100u32.to_le_bytes()); // Byte rate
                    wav_data.extend_from_slice(&2u16.to_le_bytes());  // Block align
                    wav_data.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
                    
                    // data chunk
                    wav_data.extend_from_slice(b"data");
                    wav_data.extend_from_slice(&(wav_samples.len() as u32).to_le_bytes());
                    wav_data.extend_from_slice(&wav_samples);
                    
                    // Write WAV file
                    let filename = path.file_stem().and_then(|s| s.to_str()).unwrap_or("sample");
                    let wav_path = format!("{}/{}.wav", output_dir, filename);
                    
                    match fs::File::create(&wav_path) {
                        Ok(mut file) => {
                            if file.write_all(&wav_data).is_ok() {
                                converted_count += 1;
                                if converted_count <= 10 {
                                    println!("Converted: {} -> {}", path.display(), wav_path);
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to create WAV file {}: {}", wav_path, e);
                        }
                    }
                }
            }
        }
    }
    
    println!("\nConversion complete!");
    println!("Converted {} samples to WAV files in {}", converted_count, output_dir);
    println!("\nNote: These are heuristic conversions and may not be the actual game sounds.");
    println!("For authentic Tetris sounds, consider using an emulator to record the audio.");
}