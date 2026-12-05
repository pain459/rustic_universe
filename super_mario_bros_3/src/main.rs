//! Super Mario Bros. 3 - Main Entry Point
//!
//! Pure Rust reimplementation of the classic NES game.
//! Native egui/eframe app with 60 FPS game loop.

use eframe::egui;
use super_mario_bros_3::game::GameState;
use super_mario_bros_3::egui_renderer::EguiRenderer;

/// Native app wrapper
struct SuperMarioApp {
    game_state: GameState,
    renderer: EguiRenderer,
    accumulator: f32,
    last_update: std::time::Instant,
}

impl SuperMarioApp {
    fn new() -> Self {
        let game_state = GameState::new();
        let renderer = EguiRenderer::new(game_state.clone());

        Self {
            game_state,
            renderer,
            accumulator: 0.0,
            last_update: std::time::Instant::now(),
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
        self.renderer.render(ctx, _frame);

        // Request repaint for smooth animation
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("Super Mario Bros. 3 - Rust Reimplementation"),
        ..Default::default()
    };

    eframe::run_native(
        "Super Mario Bros. 3",
        options,
        Box::new(|_cc| Ok(Box::new(SuperMarioApp::new()))),
    )
}