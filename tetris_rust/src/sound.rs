//! Sound effects for Tetris Rust
//!
//! Simple sound effects using rodio.

use rodio::{OutputStream, Sink, Source};
use std::f32::consts::PI;

/// A simple sine wave source for generating beeps
struct SineWave {
    frequency: f32,
    sample_rate: u32,
    duration: std::time::Duration,
    volume: f32,
    elapsed: std::time::Duration,
}

impl Iterator for SineWave {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let total_samples = (self.sample_rate as u64 * self.duration.as_millis() as u64 / 1000) as u32;
        let current_sample = (self.sample_rate as u64 * self.elapsed.as_millis() as u64 / 1000) as u32;
        
        if current_sample >= total_samples {
            return None;
        }
        
        let t = current_sample as f32 / self.sample_rate as f32;
        self.elapsed += std::time::Duration::from_nanos(1_000_000_000 / self.sample_rate as u64);
        
        Some((t * self.frequency * 2.0 * PI).sin() * self.volume)
    }
}

impl Source for SineWave {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        Some(self.duration)
    }
}

/// Sound manager for Tetris game events
pub struct SoundManager {
    _stream: Option<rodio::OutputStreamHandle>,
    sink: Option<Sink>,
}

impl SoundManager {
    /// Create a new sound manager
    pub fn new() -> Self {
        println!("Initializing audio...");
        
        match OutputStream::try_default() {
            Ok((_stream, stream_handle)) => {
                match Sink::try_new(&stream_handle) {
                    Ok(sink) => {
                        println!("Audio initialized successfully!");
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

    /// Play a simple beep sound using a sine wave
    fn play_beep(&self, frequency: f32, duration_ms: u64, volume: f32) {
        if let Some(sink) = &self.sink {
            let source = SineWave {
                frequency,
                sample_rate: 44100,
                duration: std::time::Duration::from_millis(duration_ms),
                volume,
                elapsed: std::time::Duration::ZERO,
            };
            sink.append(source);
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
}