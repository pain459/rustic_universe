//! Tetris Rust - Native GUI application
//!
//! A classic Tetris game built with egui for native desktop execution.

use eframe::egui;
mod authentic_sound;

// Re-export the game engine
use tetris_rust::{GameState, PieceType, COLS, ROWS};
use authentic_sound::SoundManager;

/// Main application state for the GUI
struct TetrisApp {
    game_state: GameState,
    is_paused: bool,
    last_update: std::time::Instant,
    sound_manager: SoundManager,
    previous_lines: u32,
}

impl TetrisApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let sound_manager = SoundManager::new();
        sound_manager.start_background_music();
        
        Self {
            game_state: GameState::new(),
            is_paused: false,
            last_update: std::time::Instant::now(),
            sound_manager,
            previous_lines: 0,
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        // Handle keyboard input
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
            self.game_state.move_left();
            self.sound_manager.play_move();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
            self.game_state.move_right();
            self.sound_manager.play_move();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            self.game_state.move_down();
            self.sound_manager.play_move();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            self.game_state.rotate_cw();
            self.sound_manager.play_rotate();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.game_state.hard_drop();
            self.sound_manager.play_drop();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::C)) {
            self.game_state.hold_piece();
            self.sound_manager.play_hold();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::P)) {
            self.is_paused = !self.is_paused;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::R)) {
            self.game_state.reset();
            self.is_paused = false;
            self.previous_lines = 0;
            self.sound_manager.start_background_music();
        }
    }

    fn update(&mut self) {
        if self.is_paused || self.game_state.is_game_over() {
            self.sound_manager.stop_background_music();
            return;
        }

        let now = std::time::Instant::now();
        let elapsed = now.duration_since(self.last_update).as_millis() as u32;
        
        // Update at 60 FPS
        if elapsed >= 16 {
            let old_lines = self.game_state.lines;
            self.game_state.step();
            
            // Check for line clears
            if self.game_state.lines > old_lines {
                self.sound_manager.play_line_clear();
            }
            
            // Check for game over
            if self.game_state.is_game_over() && !self.is_paused {
                self.sound_manager.play_game_over();
                self.sound_manager.stop_background_music();
            }
            
            self.last_update = now;
        }
    }

    fn draw_board(&self, ui: &mut egui::Ui) {
        let cell_size = 25.0;
        let board_width = (COLS as f32) * cell_size;
        let board_height = (ROWS as f32) * cell_size;

        let (response, painter) = ui.allocate_painter(
            egui::vec2(board_width, board_height),
            egui::Sense::hover(),
        );

        let rect = response.rect;
        let rect_center = rect.center();

        // Draw board background
        painter.rect_filled(rect, 0.0, egui::Color32::BLACK);

        // Draw grid lines
        let stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_gray(40));
        for i in 0..=COLS {
            let x = rect_center.x - board_width / 2.0 + (i as f32) * cell_size;
            painter.line_segment(
                [egui::pos2(x, rect_center.y - board_height / 2.0), 
                 egui::pos2(x, rect_center.y + board_height / 2.0)],
                stroke,
            );
        }
        for i in 0..=ROWS {
            let y = rect_center.y - board_height / 2.0 + (i as f32) * cell_size;
            painter.line_segment(
                [egui::pos2(rect_center.x - board_width / 2.0, y), 
                 egui::pos2(rect_center.x + board_width / 2.0, y)],
                stroke,
            );
        }

        // Draw board cells
        for row in 0..ROWS {
            for col in 0..COLS {
                let cell = self.game_state.board[row][col];
                if cell != 0 {
                    let color = self.get_piece_color(cell);
                    let x = rect_center.x - board_width / 2.0 + (col as f32) * cell_size;
                    let y = rect_center.y - board_height / 2.0 + (row as f32) * cell_size;
                    
                    painter.rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(x + 1.0, y + 1.0),
                            egui::vec2(cell_size - 2.0, cell_size - 2.0),
                        ),
                        2.0,
                        color,
                    );
                }
            }
        }

        // Draw current piece
        if let Some(current) = self.game_state.current {
            let shape = tetris_rust::piece_shape(current.kind, current.rot);
            let color = self.get_piece_color(current.kind.to_index() as u8 + 1);
            
            for r in 0..4 {
                for c in 0..4 {
                    if shape[r][c] == 1 {
                        let board_row = current.row as usize + r;
                        let board_col = current.col as usize + c;
                        
                        if board_row < ROWS && board_col < COLS {
                            let x = rect_center.x - board_width / 2.0 + (board_col as f32) * cell_size;
                            let y = rect_center.y - board_height / 2.0 + (board_row as f32) * cell_size;
                            
                            painter.rect_filled(
                                egui::Rect::from_min_size(
                                    egui::pos2(x + 1.0, y + 1.0),
                                    egui::vec2(cell_size - 2.0, cell_size - 2.0),
                                ),
                                2.0,
                                color,
                            );
                        }
                    }
                }
            }
        }
    }

    fn draw_piece_preview(&self, ui: &mut egui::Ui, piece_type: Option<PieceType>) {
        let cell_size = 15.0;
        let preview_size = 4.0 * cell_size;

        let (response, painter) = ui.allocate_painter(
            egui::vec2(preview_size, preview_size),
            egui::Sense::hover(),
        );

        let rect = response.rect;
        let rect_center = rect.center();

        // Draw background
        painter.rect_filled(rect, 0.0, egui::Color32::from_gray(30));

        if let Some(kind) = piece_type {
            let shape = tetris_rust::piece_shape(kind, 0);
            let color = self.get_piece_color(kind.to_index() as u8 + 1);

            for r in 0..4 {
                for c in 0..4 {
                    if shape[r][c] == 1 {
                        let x = rect_center.x - preview_size / 2.0 + (c as f32) * cell_size;
                        let y = rect_center.y - preview_size / 2.0 + (r as f32) * cell_size;
                        
                        painter.rect_filled(
                            egui::Rect::from_min_size(
                                egui::pos2(x + 1.0, y + 1.0),
                                egui::vec2(cell_size - 2.0, cell_size - 2.0),
                            ),
                            2.0,
                            color,
                        );
                    }
                }
            }
        }
    }

    fn get_piece_color(&self, index: u8) -> egui::Color32 {
        match index {
            1 => egui::Color32::from_rgb(0, 255, 255),   // I - Cyan
            2 => egui::Color32::from_rgb(255, 255, 0),   // O - Yellow
            3 => egui::Color32::from_rgb(160, 32, 240),  // T - Purple
            4 => egui::Color32::from_rgb(0, 255, 0),     // S - Green
            5 => egui::Color32::from_rgb(255, 0, 0),     // Z - Red
            6 => egui::Color32::from_rgb(0, 0, 255),     // J - Blue
            7 => egui::Color32::from_rgb(255, 165, 0),   // L - Orange
            _ => egui::Color32::GRAY,
        }
    }
}

impl eframe::App for TetrisApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_input(ctx);
        self.update();

        // Main panel - compact layout
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                // Left side - Game board (compact)
                ui.vertical(|ui| {
                    ui.heading("TETRIS");
                    self.draw_board(ui);
                });

                ui.separator();

                // Right side - Info panel (compact)
                ui.vertical(|ui| {
                    ui.add_space(5.0);

                    // Score, Lines, Level in a row
                    ui.horizontal(|ui| {
                        ui.group(|ui| {
                            ui.label("SCORE");
                            ui.label(format!("{}", self.game_state.score));
                        });
                        ui.group(|ui| {
                            ui.label("LINES");
                            ui.label(format!("{}", self.game_state.lines));
                        });
                        ui.group(|ui| {
                            ui.label("LEVEL");
                            ui.label(format!("{}", self.game_state.level));
                        });
                    });

                    ui.add_space(10.0);

                    // Next and Hold side by side
                    ui.horizontal(|ui| {
                        ui.group(|ui| {
                            ui.label("NEXT");
                            self.draw_piece_preview(ui, Some(self.game_state.next));
                        });
                        ui.group(|ui| {
                            ui.label("HOLD");
                            self.draw_piece_preview(ui, self.game_state.hold);
                        });
                    });

                    ui.add_space(10.0);

                    // Controls (compact)
                    ui.group(|ui| {
                        ui.label("LEFT/RIGHT: Move");
                        ui.label("DOWN: Soft Drop");
                        ui.label("UP: Rotate");
                        ui.label("SPACE: Hard Drop");
                        ui.label("C: Hold");
                        ui.label("P: Pause");
                        ui.label("R: Reset");
                    });

                    ui.add_space(10.0);

                    // Game over / paused status
                    if self.game_state.is_game_over() {
                        ui.colored_label(egui::Color32::RED, "GAME OVER - Press R");
                    } else if self.is_paused {
                        ui.colored_label(egui::Color32::YELLOW, "PAUSED - Press P");
                    }
                });
            });
        });

        // Request repaint for smooth animation
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 550.0])
            .with_min_inner_size([500.0, 450.0])
            .with_title("Tetris Rust"),
        ..Default::default()
    };

    eframe::run_native(
        "Tetris Rust",
        options,
        Box::new(|cc| Box::new(TetrisApp::new(cc))),
    )
}