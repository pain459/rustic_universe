//! Rendering System
//! 
//! Graphics rendering and sprite management.

/// Renderer trait
pub trait Renderer {
    /// Clear the screen
    fn clear(&mut self, color: (u8, u8, u8));
    
    /// Draw a rectangle
    fn draw_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: (u8, u8, u8));
    
    /// Draw a sprite
    fn draw_sprite(&mut self, sprite_id: u32, x: f32, y: f32);
    
    /// Draw text
    fn draw_text(&mut self, text: &str, x: f32, y: f32, color: (u8, u8, u8));
    
    /// Present the frame
    fn present(&mut self);
}

/// Simple renderer implementation (for testing)
pub struct SimpleRenderer {
    pub width: u32,
    pub height: u32,
    pub frame_buffer: Vec<(u8, u8, u8)>,
}

impl SimpleRenderer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            frame_buffer: vec![(0, 0, 0); (width * height) as usize],
        }
    }
}

impl Renderer for SimpleRenderer {
    fn clear(&mut self, color: (u8, u8, u8)) {
        for pixel in &mut self.frame_buffer {
            *pixel = color;
        }
    }
    
    fn draw_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: (u8, u8, u8)) {
        let start_x = x.max(0.0) as u32;
        let start_y = y.max(0.0) as u32;
        let end_x = (x + width).min(self.width as f32) as u32;
        let end_y = (y + height).min(self.height as f32) as u32;
        
        for py in start_y..end_y {
            for px in start_x..end_x {
                let index = (py * self.width + px) as usize;
                if index < self.frame_buffer.len() {
                    self.frame_buffer[index] = color;
                }
            }
        }
    }
    
    fn draw_sprite(&mut self, _sprite_id: u32, _x: f32, _y: f32) {
        // TODO: Implement sprite rendering
    }
    
    fn draw_text(&mut self, _text: &str, _x: f32, _y: f32, _color: (u8, u8, u8)) {
        // TODO: Implement text rendering
    }
    
    fn present(&mut self) {
        // TODO: Present the frame buffer
    }
}