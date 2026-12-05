//! Authentic Tetris Sound Effects Generator
//!
//! Generates authentic-sounding Tetris sound effects using procedural audio.
//! Uses macOS afplay command for reliable audio playback.

use std::process::{Command, Stdio};
use std::io::Write;
use std::f32::consts::PI;

/// Sound manager for Tetris game events with authentic sounds
pub struct SoundManager {
    enabled: bool,
}

impl SoundManager {
    /// Create a new sound manager
    pub fn new() -> Self {
        println!("Initializing authentic Tetris audio...");
        println!("Using macOS afplay for audio playback");
        
        Self {
            enabled: true,
        }
    }

    /// Generate a pulse wave (like NES pulse channels)
    fn generate_pulse(&self, frequency: f32, duration_ms: u64, volume: f32, duty_cycle: f32) -> Vec<f32> {
        let sample_rate = 44100u32;
        let num_samples = (sample_rate as u64 * duration_ms / 1000) as usize;
        
        (0..num_samples)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                let phase = (t * frequency) % 1.0;
                // Pulse wave with duty cycle
                let pulse = if phase < duty_cycle { 1.0 } else { -1.0 };
                pulse * volume
            })
            .collect()
    }

    /// Generate a triangle wave (like NES triangle channel)
    fn generate_triangle(&self, frequency: f32, duration_ms: u64, volume: f32) -> Vec<f32> {
        let sample_rate = 44100u32;
        let num_samples = (sample_rate as u64 * duration_ms / 1000) as usize;
        
        (0..num_samples)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                let phase = (t * frequency) % 1.0;
                // Triangle wave
                let triangle = if phase < 0.5 {
                    4.0 * phase - 1.0
                } else {
                    3.0 - 4.0 * phase
                };
                triangle * volume
            })
            .collect()
    }

    /// Generate noise (like NES noise channel)
    fn generate_noise(&self, duration_ms: u64, volume: f32) -> Vec<f32> {
        let sample_rate = 44100u32;
        let num_samples = (sample_rate as u64 * duration_ms / 1000) as usize;
        
        // Simple pseudo-random noise
        let mut noise = Vec::with_capacity(num_samples);
        let mut state = 0x12345678u32;
        
        for _ in 0..num_samples {
            // Simple LCG for pseudo-randomness
            state = state.wrapping_mul(1103515245).wrapping_add(12345);
            let noise_value = ((state >> 16) & 0xFF) as f32 / 128.0 - 1.0;
            noise.push(noise_value * volume);
        }
        
        noise
    }

    /// Play samples using macOS afplay command
    fn play_samples(&self, samples: Vec<f32>) {
        if !self.enabled {
            return;
        }
        
        println!("Playing {} samples using afplay", samples.len());
        
        // Convert f32 samples to 16-bit PCM
        let mut pcm_data = Vec::with_capacity(samples.len() * 2);
        for &sample in &samples {
            let int_sample = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
            pcm_data.extend_from_slice(&int_sample.to_le_bytes());
        }
        
        // Create WAV header
        let mut wav_data = Vec::new();
        
        // RIFF header
        wav_data.extend_from_slice(b"RIFF");
        wav_data.extend_from_slice(&((pcm_data.len() + 36) as u32).to_le_bytes());
        wav_data.extend_from_slice(b"WAVE");
        
        // fmt chunk
        wav_data.extend_from_slice(b"fmt ");
        wav_data.extend_from_slice(&16u32.to_le_bytes()); // Chunk size
        wav_data.extend_from_slice(&1u16.to_le_bytes());  // Audio format (PCM)
        wav_data.extend_from_slice(&1u16.to_le_bytes());  // Number of channels
        wav_data.extend_from_slice(&44100u32.to_le_bytes()); // Sample rate
        wav_data.extend_from_slice(&88200u32.to_le_bytes()); // Byte rate
        wav_data.extend_from_slice(&2u16.to_le_bytes());  // Block align
        wav_data.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
        
        // data chunk
        wav_data.extend_from_slice(b"data");
        wav_data.extend_from_slice(&(pcm_data.len() as u32).to_le_bytes());
        wav_data.extend_from_slice(&pcm_data);
        
        // Write to temporary file and play with afplay
        match std::fs::File::create("/tmp/tetris_sound.wav") {
            Ok(mut file) => {
                if file.write_all(&wav_data).is_ok() {
                    // Play the file using afplay
                    match Command::new("afplay")
                        .arg("/tmp/tetris_sound.wav")
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .spawn() {
                        Ok(_) => println!("afplay started"),
                        Err(e) => eprintln!("Failed to start afplay: {}", e),
                    }
                }
            }
            Err(e) => eprintln!("Failed to create temporary WAV file: {}", e),
        }
    }

    /// Play move sound - short high pulse
    pub fn play_move(&self) {
        println!("Playing move sound");
        let samples = self.generate_pulse(800.0, 30, 0.15, 0.5);
        self.play_samples(samples);
    }

    /// Play rotate sound - medium pulse with slight rise
    pub fn play_rotate(&self) {
        println!("Playing rotate sound");
        let mut samples = self.generate_pulse(600.0, 20, 0.15, 0.3);
        // Add rising frequency
        let rise_samples = self.generate_pulse(800.0, 20, 0.15, 0.3);
        samples.extend(rise_samples);
        self.play_samples(samples);
    }

    /// Play drop sound - low thud with noise
    pub fn play_drop(&self) {
        println!("Playing drop sound");
        let mut samples = self.generate_triangle(100.0, 50, 0.2);
        // Add noise for impact
        let noise = self.generate_noise(30, 0.1);
        samples.extend(noise);
        self.play_samples(samples);
    }

    /// Play line clear sound - ascending sequence
    pub fn play_line_clear(&self) {
        println!("Playing line clear sound");
        let mut samples = Vec::new();
        
        // Ascending notes: C, E, G, C (octave up)
        let frequencies = [523.25, 659.25, 783.99, 1046.50];
        
        for (i, &freq) in frequencies.iter().enumerate() {
            let note_samples = self.generate_pulse(freq, 80, 0.2, 0.3);
            samples.extend(note_samples);
            
            if i < frequencies.len() - 1 {
                // Small gap between notes
                samples.extend(vec![0.0; 4410]); // 100ms silence
            }
        }
        
        self.play_samples(samples);
    }

    /// Play game over sound - descending sequence
    pub fn play_game_over(&self) {
        println!("Playing game over sound");
        let mut samples = Vec::new();
        
        // Descending notes: C, G, E, C (octave down)
        let frequencies = [1046.50, 783.99, 659.25, 523.25];
        
        for (i, &freq) in frequencies.iter().enumerate() {
            let note_samples = self.generate_triangle(freq, 150, 0.2);
            samples.extend(note_samples);
            
            if i < frequencies.len() - 1 {
                // Small gap between notes
                samples.extend(vec![0.0; 6615]); // 150ms silence
            }
        }
        
        self.play_samples(samples);
    }

    /// Play hold sound - medium pulse
    pub fn play_hold(&self) {
        println!("Playing hold sound");
        let samples = self.generate_pulse(500.0, 60, 0.15, 0.4);
        self.play_samples(samples);
    }

    /// Check if any sounds are currently playing
    pub fn is_playing(&self) -> bool {
        false
    }

    /// Wait for all sounds to finish playing
    pub fn wait(&self) {
        // No-op for afplay
    }
}

    /// Generate a pulse wave (like NES pulse channels)
    fn generate_pulse(&self, frequency: f32, duration_ms: u64, volume: f32, duty_cycle: f32) -> Vec<f32> {
        let sample_rate = 44100u32;
        let num_samples = (sample_rate as u64 * duration_ms / 1000) as usize;
        
        (0..num_samples)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                let phase = (t * frequency) % 1.0;
                // Pulse wave with duty cycle
                let pulse = if phase < duty_cycle { 1.0 } else { -1.0 };
                pulse * volume
            })
            .collect()
    }

    /// Generate a triangle wave (like NES triangle channel)
    fn generate_triangle(&self, frequency: f32, duration_ms: u64, volume: f32) -> Vec<f32> {
        let sample_rate = 44100u32;
        let num_samples = (sample_rate as u64 * duration_ms / 1000) as usize;
        
        (0..num_samples)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                let phase = (t * frequency) % 1.0;
                // Triangle wave
                let triangle = if phase < 0.5 {
                    4.0 * phase - 1.0
                } else {
                    3.0 - 4.0 * phase
                };
                triangle * volume
            })
            .collect()
    }

    /// Generate noise (like NES noise channel)
    fn generate_noise(&self, duration_ms: u64, volume: f32) -> Vec<f32> {
        let sample_rate = 44100u32;
        let num_samples = (sample_rate as u64 * duration_ms / 1000) as usize;
        
        // Simple pseudo-random noise
        let mut noise = Vec::with_capacity(num_samples);
        let mut state = 0x12345678u32;
        
        for _ in 0..num_samples {
            // Simple LCG for pseudo-randomness
            state = state.wrapping_mul(1103515245).wrapping_add(12345);
            let noise_value = ((state >> 16) & 0xFF) as f32 / 128.0 - 1.0;
            noise.push(noise_value * volume);
        }
        
        noise
    }

    /// Play a sound from samples
    fn play_samples(&self, samples: Vec<f32>) {
        if let Some(sink) = &self.sink {
            println!("Playing {} samples", samples.len());
            let source = rodio::buffer::SamplesBuffer::new(1, 44100, samples);
            sink.append(source);
            sink.play();
            println!("Sound appended and play() called");
        } else {
            println!("No sink available!");
        }
    }

    /// Play move sound - short high pulse
    pub fn play_move(&self) {
        println!("Playing move sound - generating pulse wave");
        let samples = self.generate_pulse(800.0, 30, 0.15, 0.5);
        println!("Generated {} samples for move sound", samples.len());
        self.play_samples(samples);
    }

    /// Play rotate sound - medium pulse with slight rise
    pub fn play_rotate(&self) {
        println!("Playing rotate sound");
        let mut samples = self.generate_pulse(600.0, 20, 0.15, 0.3);
        // Add rising frequency
        let rise_samples = self.generate_pulse(800.0, 20, 0.15, 0.3);
        samples.extend(rise_samples);
        self.play_samples(samples);
    }

    /// Play drop sound - low thud with noise
    pub fn play_drop(&self) {
        println!("Playing drop sound");
        let mut samples = self.generate_triangle(100.0, 50, 0.2);
        // Add noise for impact
        let noise = self.generate_noise(30, 0.1);
        samples.extend(noise);
        self.play_samples(samples);
    }

    /// Play line clear sound - ascending sequence
    pub fn play_line_clear(&self) {
        println!("Playing line clear sound");
        let mut samples = Vec::new();
        
        // Ascending notes: C, E, G, C (octave up)
        let frequencies = [523.25, 659.25, 783.99, 1046.50];
        
        for (i, &freq) in frequencies.iter().enumerate() {
            let note_samples = self.generate_pulse(freq, 80, 0.2, 0.3);
            samples.extend(note_samples);
            
            if i < frequencies.len() - 1 {
                // Small gap between notes
                samples.extend(vec![0.0; 4410]); // 100ms silence
            }
        }
        
        self.play_samples(samples);
    }

    /// Play game over sound - descending sequence
    pub fn play_game_over(&self) {
        println!("Playing game over sound");
        let mut samples = Vec::new();
        
        // Descending notes: C, G, E, C (octave down)
        let frequencies = [1046.50, 783.99, 659.25, 523.25];
        
        for (i, &freq) in frequencies.iter().enumerate() {
            let note_samples = self.generate_triangle(freq, 150, 0.2);
            samples.extend(note_samples);
            
            if i < frequencies.len() - 1 {
                // Small gap between notes
                samples.extend(vec![0.0; 6615]); // 150ms silence
            }
        }
        
        self.play_samples(samples);
    }

    /// Play hold sound - medium pulse
    pub fn play_hold(&self) {
        println!("Playing hold sound");
        let samples = self.generate_pulse(500.0, 60, 0.15, 0.4);
        self.play_samples(samples);
    }

    /// Check if any sounds are currently playing
    pub fn is_playing(&self) -> bool {
        if let Some(sink) = &self.sink {
            !sink.empty()
        } else {
            false
        }
    }

    /// Wait for all sounds to finish playing
    pub fn wait(&self) {
        if let Some(sink) = &self.sink {
            sink.sleep_until_end();
        }
    }
}