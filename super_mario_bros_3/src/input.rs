//! NES Controller Input
//! 
//! Handles reading from NES controller ports.

/// Controller button flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    A = 0,
    B = 1,
    Select = 2,
    Start = 3,
    Up = 4,
    Down = 5,
    Left = 6,
    Right = 7,
}

/// NES Controller state
#[derive(Debug, Clone)]
pub struct Controller {
    /// Current button states
    pub buttons: [bool; 8],
    /// Shift register position
    pub shift_register: u8,
    /// Whether controller is being read
    pub reading: bool,
    /// Latch state (for strobe)
    pub latch: bool,
}

impl Controller {
    /// Create a new controller
    pub fn new() -> Self {
        Self {
            buttons: [false; 8],
            shift_register: 0,
            reading: false,
            latch: false,
        }
    }
    
    /// Reset the controller
    pub fn reset(&mut self) {
        self.buttons = [false; 8];
        self.shift_register = 0;
        self.reading = false;
        self.latch = false;
    }
    
    /// Set a button state
    pub fn set_button(&mut self, button: Button, pressed: bool) {
        self.buttons[button as usize] = pressed;
    }
    
    /// Read the next button (call 8 times to read all buttons)
    pub fn read(&mut self) -> u8 {
        if self.reading {
            let button = self.shift_register & 0x01;
            self.shift_register >>= 1;
            button
        } else {
            0
        }
    }
    
    /// Start reading (strobe)
    pub fn start_read(&mut self) {
        self.reading = true;
        self.shift_register = 0xFF;
    }
    
    /// Stop reading
    pub fn stop_read(&mut self) {
        self.reading = false;
    }
    
    /// Load button states into shift register (called on strobe)
    pub fn load_buttons(&mut self) {
        // Load buttons in reverse order (A, B, Select, Start, Up, Down, Left, Right)
        let mut value = 0xFF;
        for (i, &pressed) in self.buttons.iter().enumerate().rev() {
            if pressed {
                value &= !(1 << i);
            }
        }
        self.shift_register = value;
    }
}

impl Default for Controller {
    fn default() -> Self {
        Self::new()
    }
}