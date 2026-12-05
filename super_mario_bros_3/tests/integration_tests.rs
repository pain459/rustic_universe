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
        // Lift the player above the ground surface so it can fall.
        player.position.y = 100.0;
        player.on_ground = false;

        let ground_y = 208.0;

        // Apply physics for a few frames
        for _ in 0..10 {
            player.update(1.0 / 60.0, ground_y);
        }

        // Player should still be falling and not yet landed
        assert!(player.velocity.y > 0.0);
        assert!(!player.on_ground);
    }

    #[test]
    fn test_player_lands_on_ground() {
        let mut player = Player::new();
        player.position.y = 100.0;
        player.on_ground = false;

        let ground_y = 208.0;

        // Simulate long enough to land
        for _ in 0..120 {
            player.update(1.0 / 60.0, ground_y);
        }

        // Player must rest exactly on the surface, not sink or float
        assert!(player.on_ground);
        assert_eq!(player.position.y + 16.0, ground_y);
        assert_eq!(player.velocity.y, 0.0);
    }

    #[test]
    fn test_player_does_not_fall_through_ground() {
        let mut player = Player::new();
        let ground_y = 208.0;

        // Run for several seconds; the player must never go below ground.
        for _ in 0..600 {
            player.update(1.0 / 60.0, ground_y);
            assert!(
                player.position.y + 16.0 <= ground_y + 0.001,
                "player fell through ground: y={}",
                player.position.y
            );
        }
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

    /// Regression test: the player must rest ON the ground surface, not float
    /// above it or sink through it. Previously the ground was hardcoded to
    /// y=200 while the level's ground was at y=208.
    #[test]
    fn test_player_rests_on_level_ground() {
        let mut game = GameState::new();
        game.start_game();

        let ground_y = game.level.ground_y();
        assert_eq!(ground_y, 208.0, "level ground should be at (15-2)*16");

        // Let gravity settle the player
        for _ in 0..120 {
            game.update(1.0 / 60.0);
        }

        let feet = game.player.position.y + 16.0;
        assert!(
            (feet - ground_y).abs() < 0.001,
            "player feet at {} should rest on ground at {}",
            feet,
            ground_y
        );
        assert!(game.player.on_ground);
    }

    /// Regression test: the camera must follow the player so they stay on
    /// screen. Previously the camera targeted `player.x - 128` with the player
    /// at x=100, so it clamped to 0 and never moved even after the player had
    /// walked across the whole level.
    #[test]
    fn test_camera_follows_player() {
        let mut game = GameState::new();
        game.start_game();

        let start_camera = game.camera_x;
        assert_eq!(start_camera, 0.0);

        // Walk right for 6 seconds. The camera only begins scrolling once the
        // player passes the viewport centre (x = 400), so this must be long
        // enough to get well past that point.
        for _ in 0..360 {
            game.handle_input(false, true, false, false, false);
            game.update(1.0 / 60.0);
        }

        assert!(
            game.player.position.x > 400.0,
            "player should have walked past the viewport centre, x={}",
            game.player.position.x
        );
        assert!(
            game.camera_x > 0.0,
            "camera should have started scrolling, was {} now {}",
            start_camera,
            game.camera_x
        );

        // The player must remain within the visible viewport.
        let screen_x = game.player.position.x - game.camera_x;
        assert!(
            screen_x >= 0.0 && screen_x <= 800.0,
            "player off-screen at screen_x={}",
            screen_x
        );
    }

    /// The camera must not scroll before the player reaches the viewport
    /// centre, so the level's left edge stays visible at the start.
    #[test]
    fn test_camera_stays_at_origin_near_level_start() {
        let mut game = GameState::new();
        game.start_game();

        // Walk right for 1 second (~100px), still left of the viewport centre
        for _ in 0..60 {
            game.handle_input(false, true, false, false, false);
            game.update(1.0 / 60.0);
        }

        assert_eq!(game.camera_x, 0.0, "camera should stay at origin early on");
    }

    /// Regression test: holding a direction must produce sustained movement.
    /// Previously velocity was set once on key-press and then decayed to zero.
    #[test]
    fn test_holding_direction_produces_sustained_movement() {
        let mut game = GameState::new();
        game.start_game();

        let start_x = game.player.position.x;

        // Hold right for 2 seconds
        for _ in 0..120 {
            game.handle_input(false, true, false, false, false);
            game.update(1.0 / 60.0);
        }

        let distance = game.player.position.x - start_x;
        // At 100 px/s for 2s we expect ~200px; allow for the settle frame.
        assert!(
            distance > 150.0,
            "expected sustained movement >150px, got {}",
            distance
        );
    }

    /// The player must not drift while no keys are held.
    #[test]
    fn test_no_drift_without_input() {
        let mut game = GameState::new();
        game.start_game();

        // Settle first
        for _ in 0..60 {
            game.update(1.0 / 60.0);
        }

        let settled_x = game.player.position.x;

        // No input for 2 seconds
        for _ in 0..120 {
            game.handle_input(false, false, false, false, false);
            game.update(1.0 / 60.0);
        }

        assert!(
            (game.player.position.x - settled_x).abs() < 0.001,
            "player drifted by {}",
            game.player.position.x - settled_x
        );
    }

    /// The level must contain actual geometry, not just a flat ground plane.
    #[test]
    fn test_level_has_content() {
        use super_mario_bros_3::levels::TileType;

        let level = Level::new(1, 1);

        let mut counts = std::collections::HashMap::new();
        for tile in &level.tiles {
            *counts.entry(tile.tile_type).or_insert(0usize) += 1;
        }

        assert!(
            counts.get(&TileType::Ground).copied().unwrap_or(0) > 0,
            "level should have ground"
        );
        assert!(
            counts.get(&TileType::Brick).copied().unwrap_or(0) > 0,
            "level should have brick platforms"
        );
        assert!(
            counts.get(&TileType::QuestionBlock).copied().unwrap_or(0) > 0,
            "level should have question blocks"
        );
        assert!(
            counts.get(&TileType::Pipe).copied().unwrap_or(0) > 0,
            "level should have pipes"
        );
        assert!(
            counts.get(&TileType::HardBlock).copied().unwrap_or(0) > 0,
            "level should have a staircase"
        );
    }

    /// The level must have gaps the player can fall into.
    #[test]
    fn test_level_has_gaps() {
        let level = Level::new(1, 1);

        // The gap at tiles 24-27 should be open all the way down.
        for x in 24..=27 {
            for y in (level.height - 2)..level.height {
                assert!(
                    !level.is_solid(x, y),
                    "gap tile ({}, {}) should be open",
                    x,
                    y
                );
            }
        }
    }

    /// Solid geometry must actually block: a tile above the ground must be
    /// reported solid so collision can act on it.
    #[test]
    fn test_level_solid_tiles_are_detectable() {
        let level = Level::new(1, 1);

        // Ground is solid.
        assert!(level.is_solid(0, level.height - 1));
        assert!(level.is_solid(0, level.height - 2));

        // Sky is empty.
        assert!(!level.is_solid(0, 0));

        // A pipe tile is solid.
        let mut found_pipe = false;
        for tile in &level.tiles {
            if tile.tile_type == super_mario_bros_3::levels::TileType::Pipe {
                assert!(tile.solid, "pipe tiles must be solid");
                found_pipe = true;
            }
        }
        assert!(found_pipe, "expected at least one pipe tile");
    }
}