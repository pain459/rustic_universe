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
    eframe::run_native(
        "Scientific Calculator",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size((340.0, 560.0))
                .with_min_inner_size((300.0, 480.0)),
            ..Default::default()
        },
        Box::new(|_cc| Ok(Box::new(app::CalculatorApp::default()))),
    )
}
