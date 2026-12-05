//! Tests for Super Mario Bros. 3 reimplementation

#[cfg(test)]
mod tests {
    use super_mario_bros_3::game::{GameState, GameStateEnum};
    use super_mario_bros_3::player::{Player, PlayerState, Animation};
    use super_mario_bros_3::levels::Level;
    use super_mario_bros_3::entities::{World, Enemy, EnemyType, Item, ItemType};

    #[test]
    fn test_game_state_creation() {
        let game = GameState::new();
        assert_eq!(game.state, GameStateEnum::Title);
        assert_eq!(game.lives, 4);
        assert_eq!(game.score, 0);
        assert_eq!(game.coins, 0);
    }

    #[test]
    fn test_player_movement() {
        let mut player = Player::new();
        
        // Test moving right
        player.move_right();
        assert_eq!(player.velocity.x, 100.0);
        assert_eq!(player.facing, 1);
        
        // Test moving left
        player.move_left();
        assert_eq!(player.velocity.x, -100.0);
        assert_eq!(player.facing, -1);
        
        // Test stopping
        player.stop_moving();
        assert_eq!(player.velocity.x, 0.0);
    }

    #[test]
    fn test_player_jump() {
        let mut player = Player::new();
        player.on_ground = true;
        
        player.jump();
        assert_eq!(player.velocity.y, -300.0);
        assert!(!player.on_ground);
        assert_eq!(player.animation, Animation::Jumping);
    }

    #[test]
    fn test_player_physics() {
        let mut player = Player::new();
        player.position.y = 100.0; // Start above ground
        player.on_ground = false;
        
        // Apply physics for a few frames
        for _ in 0..10 {
            player.update(1.0 / 60.0);
        }
        
        // Player should be falling (velocity.y should be positive)
        assert!(player.velocity.y > 0.0);
    }

    #[test]
    fn test_level_creation() {
        let level = Level::new(1, 1);
        assert_eq!(level.world, 1);
        assert_eq!(level.level, 1);
        assert_eq!(level.width, 200);
        assert_eq!(level.height, 15);
        
        // Check ground exists
        assert!(level.is_solid(0, 13));
        assert!(level.is_solid(0, 14));
        
        // Check empty space
        assert!(!level.is_solid(0, 0));
    }

    #[test]
    fn test_world_entity_management() {
        let mut world = World::new();
        
        // Add an enemy
        let enemy = Enemy::new(EnemyType::Goomba, 100.0, 100.0);
        world.add(enemy.into());
        
        // Add an item
        let item = Item::new(ItemType::Coin, 200.0, 100.0);
        world.add(item.into());
        
        assert_eq!(world.entities.len(), 2);
    }

    #[test]
    fn test_game_state_transitions() {
        let mut game = GameState::new();
        
        // Start game
        game.start_game();
        assert_eq!(game.state, GameStateEnum::Playing);
        
        // Pause
        game.pause();
        assert_eq!(game.state, GameStateEnum::Paused);
        
        // Resume
        game.resume();
        assert_eq!(game.state, GameStateEnum::Playing);
    }

    #[test]
    fn test_coin_collection() {
        let mut game = GameState::new();
        
        game.add_coins(50);
        assert_eq!(game.coins, 50);
        assert_eq!(game.lives, 4);
        
        game.add_coins(50);
        assert_eq!(game.coins, 0);
        assert_eq!(game.lives, 5); // 100 coins = 1 life
    }

    #[test]
    fn test_player_power_up() {
        let mut player = Player::new();
        assert_eq!(player.state, PlayerState::Small);
        
        player.power_up(PlayerState::Super);
        assert_eq!(player.state, PlayerState::Super);
        
        player.power_up(PlayerState::Fire);
        assert_eq!(player.state, PlayerState::Fire);
    }

    #[test]
    fn test_player_damage() {
        let mut player = Player::new();
        player.state = PlayerState::Fire;
        
        player.take_damage();
        assert_eq!(player.state, PlayerState::Super);
        assert!(player.invincible);
    }

    #[test]
    fn test_game_starts_in_playing_state() {
        let mut game = GameState::new();
        game.start_game();
        assert_eq!(game.state, GameStateEnum::Playing);
    }

    #[test]
    fn test_player_moves_with_continuous_input() {
        let mut game = GameState::new();
        game.start_game();
        
        // Move right for several frames
        for _ in 0..10 {
            game.handle_input(false, true, false, false, false);
            game.update(1.0 / 60.0);
        }
        
        // Player should have moved right
        assert!(game.player.position.x > 100.0);
        assert!(game.player.velocity.x > 0.0);
    }

    #[test]
    fn test_player_stops_when_no_input() {
        let mut game = GameState::new();
        game.start_game();
        
        // Move right
        game.handle_input(false, true, false, false, false);
        game.update(1.0 / 60.0);
        
        // Stop input
        game.handle_input(false, false, false, false, false);
        game.update(1.0 / 60.0);
        
        // Velocity should decay due to friction
        assert!(game.player.velocity.x.abs() < 100.0);
    }

    #[test]
    fn test_player_jumps() {
        let mut game = GameState::new();
        game.start_game();
        game.player.on_ground = true;
        
        // Jump
        game.handle_input(false, false, true, false, false);
        
        // Player should be jumping
        assert!(game.player.velocity.y < 0.0);
        assert!(!game.player.on_ground);
    }

    #[test]
    fn test_timer_decrements() {
        let mut game = GameState::new();
        game.start_game();
        
        let initial_time = game.time_remaining;
        
        // Update for 1 second (60 frames)
        for _ in 0..60 {
            game.update(1.0 / 60.0);
        }
        
        // Timer should have decreased
        assert!(game.time_remaining < initial_time);
    }
}