//! A first-class scientific calculator with a desktop GUI (egui/eframe).
//!
//! The idea is split into two layers:
//! - `calc`: a pure, dependency-free expression engine (tokenizer, shunting-yard
//!   parser, RPN evaluator) with unit tests. This is the "first-class" part —
//!   it is testable without a display and could be reused in a CLI or web build.
//! - `app`: a thin egui front-end that renders the display and keypad.

mod calc;
mod app;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size((340.0, 560.0))
            .with_min_inner_size((300.0, 480.0)),
        ..Default::default()
    };
    eframe::run_native(
        "Scientific Calculator",
        options,
        Box::new(|cc| {
            // Force dark theme so white text on buttons is visible.
            cc.egui_ctx.set_style(egui::Style {
                visuals: egui::Visuals::dark(),
                ..Default::default()
            });
            Ok(Box::new(app::CalculatorApp::default()))
        }),
    )
}
