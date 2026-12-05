//! Sound effects for Tetris Rust
//!
//! Simple sound effects using rodio.

use rodio::{OutputStream, Sink};
use std::f32::consts::PI;

/// Sound manager for Tetris game events
pub struct SoundManager {
    _stream: rodio::OutputStreamHandle,
    sink: Sink,
}

impl SoundManager {
    /// Create a new sound manager
    pub fn new() -> Self {
        let (_stream, stream_handle) = OutputStream::try_default()
            .expect("Failed to create audio output stream");
        
        let sink = Sink::try_new(&stream_handle)
            .expect("Failed to create audio sink");
        
        Self {
            _stream: stream_handle,
            sink,
        }
    }

    /// Play a simple beep sound using a sine wave
    fn play_beep(&self, frequency: f32, duration_ms: u64, volume: f32) {
        let sample_rate = 44100u32;
        let num_samples = (sample_rate as f64 * duration_ms as f64 / 1000.0) as usize;
        
        // Create a simple sine wave source
        let samples: Vec<f32> = (0..num_samples)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                (t * frequency * 2.0 * PI).sin() * volume
            })
            .collect();
        
        // Create a source from the samples
        let source = rodio::buffer::SamplesBuffer::new(1, sample_rate, samples);
        self.sink.append(source);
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