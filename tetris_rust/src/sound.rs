//! Sound effects for Tetris Rust
//!
//! Simple sound effects using rodio.

use rodio::{OutputStream, Sink};
use std::time::Duration;

/// Sound manager for Tetris game events
pub struct SoundManager {
    _stream: Option<rodio::OutputStreamHandle>,
    sink: Option<Sink>,
}

impl SoundManager {
    /// Create a new sound manager
    pub fn new() -> Self {
        println!("Initializing audio...");
        
        // Try to create audio output with explicit backend
        match OutputStream::try_default() {
            Ok((_stream, stream_handle)) => {
                match Sink::try_new(&stream_handle) {
                    Ok(sink) => {
                        println!("Audio initialized successfully!");
                        println!("Sink created, testing with a simple tone...");
                        
                        // Test with a simple tone to verify audio works
                        let test_source = rodio::buffer::SamplesBuffer::new(
                            1,
                            44100,
                            vec![0.0; 44100] // 1 second of silence
                        );
                        sink.append(test_source);
                        sink.play();
                        
                        Self {
                            _stream: Some(stream_handle),
                            sink: Some(sink),
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to create audio sink: {}", e);
                        eprintln!("Sound will be disabled.");
                        Self {
                            _stream: Some(stream_handle),
                            sink: None,
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Failed to create audio output stream: {}", e);
                eprintln!("Sound will be disabled.");
                Self {
                    _stream: None,
                    sink: None,
                }
            }
        }
    }

    /// Play a simple beep sound
    fn play_beep(&self, frequency: f32, duration_ms: u64, volume: f32) {
        if let Some(sink) = &self.sink {
            println!("Playing beep: {} Hz, {} ms, volume {}", frequency, duration_ms, volume);
            
            let sample_rate = 44100u32;
            let num_samples = (sample_rate as u64 * duration_ms / 1000) as usize;
            
            // Generate sine wave samples
            let samples: Vec<f32> = (0..num_samples)
                .map(|i| {
                    let t = i as f32 / sample_rate as f32;
                    (t * frequency * 2.0 * std::f32::consts::PI).sin() * volume
                })
                .collect();
            
            // Use rodio's buffer source
            let source = rodio::buffer::SamplesBuffer::new(1, sample_rate, samples);
            sink.append(source);
            
            // Try to play immediately
            sink.play();
            
            println!("Sound appended to sink and play() called");
            
            // Wait a bit to ensure sound plays
            std::thread::sleep(Duration::from_millis(duration_ms + 10));
        } else {
            println!("No sink available for sound playback");
        }
    }

    /// Play move sound
    pub fn play_move(&self) {
        self.play_beep(200.0, 50, 0.1);
    }

    /// Play rotate sound
    pub fn play_rotate(&self) {
        self.play_beep(300.0, 50, 0.1);
    }

    /// Play drop sound
    pub fn play_drop(&self) {
        self.play_beep(150.0, 100, 0.15);
    }

    /// Play line clear sound
    pub fn play_line_clear(&self) {
        // Play a ascending sequence
        self.play_beep(400.0, 50, 0.2);
        std::thread::sleep(std::time::Duration::from_millis(50));
        self.play_beep(500.0, 50, 0.2);
        std::thread::sleep(std::time::Duration::from_millis(50));
        self.play_beep(600.0, 100, 0.2);
    }

    /// Play game over sound
    pub fn play_game_over(&self) {
        // Play a descending sequence
        self.play_beep(400.0, 100, 0.2);
        std::thread::sleep(std::time::Duration::from_millis(100));
        self.play_beep(300.0, 100, 0.2);
        std::thread::sleep(std::time::Duration::from_millis(100));
        self.play_beep(200.0, 200, 0.2);
    }

    /// Play hold sound
    pub fn play_hold(&self) {
        self.play_beep(350.0, 80, 0.1);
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