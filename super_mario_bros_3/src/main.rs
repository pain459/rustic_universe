//! Super Mario Bros. 3 - Main Entry Point
//!
//! Pure Rust reimplementation of the classic NES game.
//! Native egui/eframe app with 60 FPS game loop.

use eframe::egui;
use super_mario_bros_3::game::GameState;
use super_mario_bros_3::player::PlayerState;

/// Height in pixels of the ground strip drawn at the bottom of the panel.
/// The player's ground collision line is mapped onto this.
const GROUND_HEIGHT: f32 = 50.0;

/// Native app wrapper
struct SuperMarioApp {
    game_state: GameState,
    accumulator: f32,
    last_update: std::time::Instant,
}

impl SuperMarioApp {
    fn new() -> Self {
        let mut game_state = GameState::new();
        // Start the game immediately
        game_state.start_game();

        Self {
            game_state,
            accumulator: 0.0,
            last_update: std::time::Instant::now(),
        }
    }

    fn render(&mut self, ctx: &egui::Context) {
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
            painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(100, 150, 255));

            // Draw level tiles
            self.draw_tiles(&painter, rect);

            // Draw ground strip
            let ground_rect = egui::Rect::from_min_max(
                egui::pos2(rect.min.x, rect.max.y - GROUND_HEIGHT),
                rect.max,
            );
            painter.rect_filled(ground_rect, 0.0, egui::Color32::from_rgb(139, 69, 19)); // Brown

            // Draw player
            self.draw_player(&painter, rect);

            // Draw HUD
            self.draw_hud(ui);
            self.draw_debug(ui);
        });

        // Handle input
        self.handle_input(ctx);
    }

    fn draw_tiles(&self, painter: &egui::Painter, screen_rect: egui::Rect) {
        use super_mario_bros_3::levels::TileType;

        let level = &self.game_state.level;
        let tile_px = 16.0;

        // The level's ground surface maps onto the drawn ground strip.
        let ground_screen_y = screen_rect.max.y - GROUND_HEIGHT;
        let level_ground_y = level.ground_y();

        // Only draw tiles within the visible horizontal window.
        let first_tile = ((self.game_state.camera_x / tile_px).floor().max(0.0)) as u32;
        let last_tile = (((self.game_state.camera_x + screen_rect.width()) / tile_px).ceil() as u32)
            .min(level.width);

        for ty in 0..level.height {
            for tx in first_tile..last_tile {
                let Some(tile) = level.get_tile(tx, ty) else {
                    continue;
                };
                if tile.tile_type == TileType::Empty {
                    continue;
                }

                let color = match tile.tile_type {
                    TileType::Ground => egui::Color32::from_rgb(139, 69, 19),
                    TileType::Brick => egui::Color32::from_rgb(178, 89, 40),
                    TileType::QuestionBlock => egui::Color32::from_rgb(250, 200, 40),
                    TileType::HardBlock => egui::Color32::from_rgb(120, 120, 120),
                    TileType::Pipe => egui::Color32::from_rgb(30, 160, 60),
                    TileType::Coin => egui::Color32::YELLOW,
                    TileType::Platform => egui::Color32::from_rgb(90, 90, 90),
                    TileType::Water => egui::Color32::from_rgb(40, 90, 200),
                    TileType::Lava => egui::Color32::from_rgb(220, 60, 20),
                    TileType::Flagpole => egui::Color32::from_rgb(240, 240, 240),
                    TileType::Empty => continue,
                };

                // World -> screen. Vertical: level ground line maps to the
                // drawn ground strip.
                let sx = screen_rect.min.x + (tx as f32 * tile_px) - self.game_state.camera_x;
                let tile_top_world = ty as f32 * tile_px;
                let sy = ground_screen_y + (tile_top_world - level_ground_y);

                let tile_rect = egui::Rect::from_min_size(
                    egui::pos2(sx, sy),
                    egui::vec2(tile_px, tile_px),
                );
                painter.rect_filled(tile_rect, 0.0, color);

                // Outline solid tiles so they read as distinct objects.
                if tile.solid {
                    painter.rect_stroke(
                        tile_rect,
                        0.0,
                        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(40, 20, 10)),
                    );
                }
            }
        }
    }

    fn draw_player(&self, painter: &egui::Painter, screen_rect: egui::Rect) {
        let player = &self.game_state.player;

        // Convert world position to screen position.
        // The ground surface is drawn at the bottom of the panel, so map the
        // level's ground line onto that same line.
        let ground_screen_y = screen_rect.max.y - GROUND_HEIGHT;
        let level_ground_y = self.game_state.level.ground_y();

        let screen_x = screen_rect.min.x + (player.position.x - self.game_state.camera_x);
        let screen_y = ground_screen_y + (player.position.y - level_ground_y);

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
            PlayerState::Small => egui::Color32::RED,
            PlayerState::Super => egui::Color32::GREEN,
            PlayerState::Fire => egui::Color32::from_rgb(255, 165, 0), // Orange
            PlayerState::Star => egui::Color32::YELLOW,
            _ => egui::Color32::BLUE,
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
            egui::Color32::WHITE,
        );
    }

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

    /// Debug overlay showing live game state, so we can see what the engine
    /// is actually doing without needing to observe the window.
    fn draw_debug(&self, ui: &mut egui::Ui) {
        let p = &self.game_state.player;
        ui.group(|ui| {
            ui.label(format!("state: {:?}", self.game_state.state));
            ui.label(format!("pos: ({:.1}, {:.1})", p.position.x, p.position.y));
            ui.label(format!("vel: ({:.1}, {:.1})", p.velocity.x, p.velocity.y));
            ui.label(format!("on_ground: {}", p.on_ground));
            ui.label(format!("facing: {}", p.facing));
            ui.label(format!("camera_x: {:.1}", self.game_state.camera_x));
            ui.label(format!("anim: {:?}", p.animation));
        });
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        // Get continuous input state
        let left = ctx.input(|i| i.key_down(egui::Key::ArrowLeft));
        let right = ctx.input(|i| i.key_down(egui::Key::ArrowRight));
        let jump = ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) || 
                   ctx.input(|i| i.key_pressed(egui::Key::Space));
        let run = ctx.input(|i| i.key_down(egui::Key::Z));
        let duck = ctx.input(|i| i.key_down(egui::Key::ArrowDown));

        // Handle game input
        self.game_state.handle_input(left, right, jump, run, duck);

        // Pause
        if ctx.input(|i| i.key_pressed(egui::Key::P)) {
            if self.game_state.state == super_mario_bros_3::game::GameStateEnum::Playing {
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

impl eframe::App for SuperMarioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Fixed timestep game loop (60 FPS)
        const FIXED_TIMESTEP: f32 = 1.0 / 60.0;
        const MAX_FRAMES: usize = 5; // Prevent spiral of death

        let now = std::time::Instant::now();
        let frame_time = now.duration_since(self.last_update).as_secs_f32();
        self.last_update = now;

        self.accumulator += frame_time;

        // Update game state at fixed timestep
        let mut updates = 0;
        while self.accumulator >= FIXED_TIMESTEP && updates < MAX_FRAMES {
            self.game_state.update(FIXED_TIMESTEP);
            self.accumulator -= FIXED_TIMESTEP;
            updates += 1;
        }

        // Render
        self.render(ctx);

        // Request repaint for smooth animation
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result<()> {
    // Print build identity so we can confirm which binary is running.
    eprintln!("SMB3 build: {}", env!("SMB3_BUILD_ID"));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([400.0, 300.0])
            .with_title("Super Mario Bros. 3 - Rust Reimplementation"),
        ..Default::default()
    };

    eframe::run_native(
        "Super Mario Bros. 3",
        options,
        Box::new(|_cc| Ok(Box::new(SuperMarioApp::new()))),
    )
}