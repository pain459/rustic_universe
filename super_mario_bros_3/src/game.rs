//! Game Logic
//! 
//! Super Mario Bros. 3 game state and logic.

/// Game state
pub struct GameState {
    /// Current world
    pub world: u8,
    /// Current level
    pub level: u8,
    /// Player position
    pub player_x: u16,
    pub player_y: u16,
    /// Player velocity
    pub player_vx: i16,
    pub player_vy: i16,
    /// Player state (small, super, fire, etc.)
    pub player_state: PlayerState,
    /// Lives remaining
    pub lives: u8,
    /// Score
    pub score: u32,
    /// Coins collected
    pub coins: u8,
    /// Timer
    pub timer: u16,
    /// Game paused
    pub paused: bool,
    /// Game over
    pub game_over: bool,
}

/// Player state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerState {
    Small,
    Super,
    Fire,
    Star,
    Tanooki,
    Hammer,
    Frog,
}

impl GameState {
    /// Create a new game state
    pub fn new() -> Self {
        Self {
            world: 1,
            level: 1,
            player_x: 0,
            player_y: 0,
            player_vx: 0,
            player_vy: 0,
            player_state: PlayerState::Small,
            lives: 4,
            score: 0,
            coins: 0,
            timer: 400,
            paused: false,
            game_over: false,
        }
    }
    
    /// Reset the game
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}