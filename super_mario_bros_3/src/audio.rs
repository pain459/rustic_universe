//! Audio System
//!
//! Music and sound effects using rodio.

use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// Audio system
pub struct AudioSystem {
    /// Music playing
    pub music_playing: bool,
    /// Current track
    pub current_track: Option<u8>,
    /// Sound effects enabled
    pub sfx_enabled: bool,
    /// Music volume
    pub music_volume: f32,
    /// SFX volume
    pub sfx_volume: f32,
    /// Audio output stream
    _stream: Option<OutputStream>,
    /// Output stream handle
    stream_handle: Option<OutputStreamHandle>,
    /// Music sink
    music_sink: Option<Sink>,
    /// SFX sink
    sfx_sink: Option<Sink>,
}

impl AudioSystem {
    /// Create a new audio system
    pub fn new() -> Self {
        // Try to initialize audio
        let (stream, stream_handle) = match OutputStream::try_default() {
            Ok((stream, handle)) => (Some(stream), Some(handle)),
            Err(_) => (None, None),
        };

        Self {
            music_playing: false,
            current_track: None,
            sfx_enabled: true,
            music_volume: 0.7,
            sfx_volume: 0.8,
            _stream: stream,
            stream_handle,
            music_sink: None,
            sfx_sink: None,
        }
    }
    
    /// Play a sound effect
    pub fn play_sfx(&mut self, sfx_id: u8) {
        if !self.sfx_enabled {
            return;
        }

        // For now, just print - in a real implementation, you'd load actual sound files
        println!("Playing SFX {}", sfx_id);
        
        // Example of how to play a sound file:
        // if let Some(handle) = &self.stream_handle {
        //     if let Ok(file) = File::open(format!("assets/sfx_{}.wav", sfx_id)) {
        //         if let Ok(source) = Decoder::new(BufReader::new(file)) {
        //             if let Ok(sink) = Sink::try_new(handle) {
        //                 sink.append(source);
        //                 sink.play();
        //             }
        //         }
        //     }
        // }
    }
    
    /// Start music
    pub fn play_music(&mut self, track: u8) {
        self.music_playing = true;
        self.current_track = Some(track);
        
        // For now, just print - in a real implementation, you'd load actual music files
        println!("Playing music track {}", track);
        
        // Example of how to play a music file:
        // if let Some(handle) = &self.stream_handle {
        //     if let Ok(file) = File::open(format!("assets/music_{}.wav", track)) {
        //         if let Ok(source) = Decoder::new(BufReader::new(file)) {
        //             if let Ok(sink) = Sink::try_new(handle) {
        //                 sink.append(source);
        //                 sink.play();
        //                 self.music_sink = Some(sink);
        //             }
        //         }
        //     }
        // }
    }
    
    /// Stop music
    pub fn stop_music(&mut self) {
        self.music_playing = false;
        self.current_track = None;
        
        if let Some(sink) = &self.music_sink {
            sink.stop();
        }
    }
    
    /// Set music volume
    pub fn set_music_volume(&mut self, volume: f32) {
        self.music_volume = volume.clamp(0.0, 1.0);
        if let Some(sink) = &self.music_sink {
            sink.set_volume(self.music_volume);
        }
    }
    
    /// Set SFX volume
    pub fn set_sfx_volume(&mut self, volume: f32) {
        self.sfx_volume = volume.clamp(0.0, 1.0);
        if let Some(sink) = &self.sfx_sink {
            sink.set_volume(self.sfx_volume);
        }
    }
}

impl Default for AudioSystem {
    fn default() -> Self {
        Self::new()
    }
}