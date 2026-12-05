//! Egui Rendering Backend
//!
//! Renders the game using egui/eframe.

use eframe::egui::{self, Color32};
use crate::game::GameState;
use crate::player::PlayerState;

/// Egui-based renderer
pub struct EguiRenderer {
    /// Game state reference
    game_state: GameState,
}

impl EguiRenderer {
    #[must_use]
    pub fn new(game_state: GameState) -> Self {
        Self {
            game_state,
        }
    }

    /// Render the game
    pub fn render(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Central panel for the game
        egui::CentralPanel::default().show(ctx, |ui| {
            // Game area
            let available_size = ui.available_size();
            let (response, painter) = ui.allocate_painter(
                egui::vec2(available_size.x.min(800.0), available_size.y.min(600.0)),
                egui::Sense::hover(),
            );

            let rect = response.rect;

            // Draw sky background
            painter.rect_filled(rect, 0.0, Color32::from_rgb(100, 150, 255));

            // Draw ground
            let ground_height = 50.0;
            let ground_rect = egui::Rect::from_min_max(
                egui::pos2(rect.min.x, rect.max.y - ground_height),
                rect.max,
            );
            painter.rect_filled(ground_rect, 0.0, Color32::from_rgb(139, 69, 19)); // Brown

            // Draw player
            self.draw_player(&painter, rect);

            // Draw HUD
            self.draw_hud(ui);
        });

        // Handle input
        self.handle_input(ctx);
    }

    /// Draw the player
    fn draw_player(&self, painter: &egui::Painter, screen_rect: egui::Rect) {
        let player = &self.game_state.player;

        // Convert world position to screen position
        let screen_x = screen_rect.min.x + (player.position.x - self.game_state.camera_x);
        let screen_y = screen_rect.min.y + player.position.y;

        // Player size based on state
        let player_width = 16.0;
        let player_height = match player.state {
            PlayerState::Small => 16.0,
            _ => 32.0,
        };

        // Draw player as a colored rectangle
        let player_rect = egui::Rect::from_min_size(
            egui::pos2(screen_x, screen_y),
            egui::vec2(player_width, player_height),
        );

        let color = match player.state {
            PlayerState::Small => Color32::RED,
            PlayerState::Super => Color32::GREEN,
            PlayerState::Fire => Color32::from_rgb(255, 165, 0), // Orange
            PlayerState::Star => Color32::YELLOW,
            _ => Color32::BLUE,
        };

        painter.rect_filled(player_rect, 2.0, color);

        // Draw facing direction indicator
        let indicator_x = if player.facing > 0 {
            screen_x + player_width - 4.0
        } else {
            screen_x + 2.0
        };
        painter.circle_filled(
            egui::pos2(indicator_x, screen_y + player_height / 2.0),
            2.0,
            Color32::WHITE,
        );
    }

    /// Draw HUD (score, coins, lives, time)
    fn draw_hud(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(format!("Score: {}", self.game_state.score));
            ui.separator();
            ui.label(format!("Coins: {}", self.game_state.coins));
            ui.separator();
            ui.label(format!("Lives: {}", self.game_state.lives));
            ui.separator();
            ui.label(format!("Time: {}", self.game_state.time_remaining));
            ui.separator();
            ui.label(format!("World {}:{}", self.game_state.level.world, self.game_state.level.level));
        });
    }

    /// Handle input
    fn handle_input(&mut self, ctx: &egui::Context) {
        // Left/Right movement
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
            self.game_state.player.move_left();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
            self.game_state.player.move_right();
        }

        // Stop moving when keys released
        if !ctx.input(|i| i.key_down(egui::Key::ArrowLeft)) &&
           !ctx.input(|i| i.key_down(egui::Key::ArrowRight)) {
            self.game_state.player.stop_moving();
        }

        // Jump
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) ||
           ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.game_state.player.jump();
        }

        // Run (hold Z key)
        if ctx.input(|i| i.key_down(egui::Key::Z)) {
            self.game_state.player.run();
        }

        // Duck
        if ctx.input(|i| i.key_down(egui::Key::ArrowDown)) {
            self.game_state.player.duck();
        }

        // Pause
        if ctx.input(|i| i.key_pressed(egui::Key::P)) {
            if self.game_state.state == crate::game::GameStateEnum::Playing {
                self.game_state.pause();
            } else {
                self.game_state.resume();
            }
        }

        // Reset
        if ctx.input(|i| i.key_pressed(egui::Key::R)) {
            self.game_state.start_game();
        }
    }
}