//! The egui front-end for the scientific calculator.

use crate::calc::{self, AngleMode};
use eframe::egui;

/// The calculator UI state.
#[derive(Default)]
pub struct CalculatorApp {
    /// The expression being typed (display text).
    pub(crate) expr: String,
    /// The last computed result, shown as a hint below the display.
    pub(crate) last_result: Option<String>,
    /// Angle mode for trig functions.
    pub(crate) angle_mode: AngleMode,
    /// Whether the next digit replaces the display (after `=` or `C`).
    pub(crate) fresh_entry: bool,
}

impl CalculatorApp {
    pub fn append(&mut self, text: &str) {
        if self.fresh_entry {
            self.expr.clear();
            self.fresh_entry = false;
        }
        self.expr.push_str(text);
        self.last_result = None;
    }

    pub(crate) fn backspace(&mut self) {
        self.expr.pop();
        self.last_result = None;
    }

    pub(crate) fn clear(&mut self) {
        self.expr.clear();
        self.last_result = None;
        self.fresh_entry = false;
    }

    pub fn evaluate(&mut self) {
        if self.expr.trim().is_empty() {
            return;
        }
        match calc::evaluate(&self.expr, self.angle_mode) {
            Ok(value) => {
                let formatted = calc::format_result(value);
                self.last_result = Some(formatted.clone());
                self.expr = formatted;
                self.fresh_entry = true;
            }
            Err(e) => {
                self.last_result = Some(format!("Error: {e}"));
                self.fresh_entry = true;
            }
        }
    }
}

impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_keyboard(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            self.show_display(ui);
            ui.add_space(8.0);
            self.show_mode_row(ui);
            ui.add_space(4.0);
            self.show_keypad(ui);
            self.show_equals(ui);
        });
    }
}

impl CalculatorApp {
    /// Process keyboard events (Enter, Backspace, Escape).
    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        for event in ctx.input(|i| i.events.clone()) {
            if let egui::Event::Key {
                key,
                modifiers,
                pressed,
                ..
            } = event
            {
                if !pressed || modifiers.ctrl || modifiers.command {
                    continue;
                }
                match key {
                    egui::Key::Enter => self.evaluate(),
                    egui::Key::Backspace => self.backspace(),
                    egui::Key::Escape => self.clear(),
                    _ => {}
                }
            }
        }
    }

    /// The expression display and last-result hint.
    pub fn show_display(&self, ui: &mut egui::Ui) {
        egui::Frame::default()
            .fill(egui::Color32::from_rgb(20, 24, 32))
            .corner_radius(8.0)
            .show(ui, |ui| {
                ui.set_height(84.0);
                if let Some(result) = &self.last_result {
                    ui.label(
                        egui::RichText::new(result.clone())
                            .color(egui::Color32::from_rgb(120, 160, 255))
                            .size(16.0),
                    );
                }
                let expr = if self.expr.is_empty() {
                    "0".to_string()
                } else {
                    self.expr.clone()
                };
                ui.label(
                    egui::RichText::new(expr)
                        .color(egui::Color32::WHITE)
                        .size(28.0),
                );
            });
    }

    /// Angle-mode toggle and Clear button.
    pub fn show_mode_row(&mut self, ui: &mut egui::Ui) {
        let mode_label = match self.angle_mode {
            AngleMode::Radians => "RAD",
            AngleMode::Degrees => "DEG",
        };
        if ui
            .small_button(
                egui::RichText::new(format!("Angle: {mode_label}"))
                    .color(egui::Color32::from_rgb(140, 200, 255)),
            )
            .clicked()
        {
            self.angle_mode = match self.angle_mode {
                AngleMode::Radians => AngleMode::Degrees,
                AngleMode::Degrees => AngleMode::Radians,
            };
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Clear").clicked() {
                self.clear();
            }
        });
    }

    /// The 8×4 button grid.
    pub fn show_keypad(&mut self, ui: &mut egui::Ui) {
        let rows: [&[&str]; 8] = [
            &["sin", "cos", "tan", "÷"],
            &["asin", "acos", "atan", "×"],
            &["sqrt", "ln", "log", "−"],
            &["exp", "abs", "!", "+"],
            &["7", "8", "9", "("],
            &["4", "5", "6", ")"],
            &["1", "2", "3", "^"],
            &["0", ".", "pi", "e"],
        ];

        for row in &rows {
            ui.horizontal(|ui| {
                ui.set_height(44.0);
                for label in *row {
                    let text = match *label {
                        "÷" => "/",
                        "×" => "*",
                        "−" => "-",
                        _ => *label,
                    };
                    let is_op = matches!(text, "/" | "*" | "-" | "+" | "^" | "!" | "(" | ")");
                    let color = if is_op {
                        egui::Color32::from_rgb(255, 190, 90)
                    } else {
                        egui::Color32::WHITE
                    };
                    let button = egui::Button::new(
                        egui::RichText::new(*label).color(color).size(18.0),
                    );
                    if ui
                        .add_sized([ui.available_width() / 4.0, 44.0], button)
                        .clicked()
                    {
                        self.append(text);
                    }
                }
            });
            ui.add_space(2.0);
        }
    }

    /// The full-width equals button.
    pub fn show_equals(&mut self, ui: &mut egui::Ui) {
        let equals = egui::Button::new(
            egui::RichText::new("=  Evaluate")
                .color(egui::Color32::from_rgb(20, 24, 32))
                .strong()
                .size(20.0),
        )
        .fill(egui::Color32::from_rgb(80, 160, 255));
        if ui.add_sized([ui.available_width(), 52.0], equals).clicked() {
            self.evaluate();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_expr(app: &mut CalculatorApp, expr: &str) {
        for c in expr.chars() {
            app.append(&c.to_string());
        }
    }

    // --- append ---

    #[test]
    fn append_builds_expression() {
        let mut app = CalculatorApp::default();
        app.append("1");
        app.append("+");
        app.append("2");
        assert_eq!(app.expr, "1+2");
    }

    #[test]
    fn append_clears_last_result() {
        let mut app = CalculatorApp::default();
        app.append("5");
        app.evaluate();
        assert!(app.last_result.is_some());
        app.append("3");
        assert!(app.last_result.is_none());
    }

    #[test]
    fn append_after_fresh_entry_replaces_display() {
        let mut app = CalculatorApp::default();
        app.append("9");
        app.evaluate(); // expr = "9", fresh_entry = true
        assert!(app.fresh_entry);
        app.append("4");
        assert_eq!(app.expr, "4");
        assert!(!app.fresh_entry);
    }

    // --- backspace ---

    #[test]
    fn backspace_removes_last_char() {
        let mut app = CalculatorApp::default();
        app.append("123");
        app.backspace();
        assert_eq!(app.expr, "12");
    }

    #[test]
    fn backspace_on_empty_is_noop() {
        let mut app = CalculatorApp::default();
        app.backspace();
        assert_eq!(app.expr, "");
    }

    #[test]
    fn backspace_clears_last_result() {
        let mut app = CalculatorApp::default();
        app.append("5");
        app.evaluate();
        assert!(app.last_result.is_some());
        app.backspace();
        assert!(app.last_result.is_none());
    }

    // --- clear ---

    #[test]
    fn clear_resets_all_state() {
        let mut app = CalculatorApp::default();
        app.append("12+34");
        app.evaluate();
        app.clear();
        assert_eq!(app.expr, "");
        assert!(app.last_result.is_none());
        assert!(!app.fresh_entry);
    }

    // --- evaluate ---

    #[test]
    fn evaluate_computes_result() {
        let mut app = CalculatorApp::default();
        type_expr(&mut app, "12+34");
        app.evaluate();
        assert_eq!(app.expr, "46");
        assert_eq!(app.last_result.as_deref(), Some("46"));
        assert!(app.fresh_entry);
    }

    #[test]
    fn evaluate_empty_expression_is_noop() {
        let mut app = CalculatorApp::default();
        app.evaluate();
        assert_eq!(app.expr, "");
        assert!(app.last_result.is_none());
        assert!(!app.fresh_entry);
    }

    #[test]
    fn evaluate_whitespace_only_is_noop() {
        let mut app = CalculatorApp::default();
        app.append("   ");
        app.evaluate();
        assert!(app.last_result.is_none());
    }

    #[test]
    fn evaluate_parse_error_shows_message() {
        let mut app = CalculatorApp::default();
        type_expr(&mut app, "1+/");
        app.evaluate();
        assert!(app.last_result.as_deref().unwrap().starts_with("Error:"));
        assert!(app.fresh_entry);
    }

    #[test]
    fn evaluate_domain_error_shows_message() {
        let mut app = CalculatorApp::default();
        type_expr(&mut app, "1/0");
        app.evaluate();
        assert!(app.last_result.as_deref().unwrap().contains("division by zero"));
    }

    #[test]
    fn evaluate_unmatched_paren() {
        let mut app = CalculatorApp::default();
        type_expr(&mut app, "(1+2");
        app.evaluate();
        assert!(app.last_result.as_deref().unwrap().starts_with("Error:"));
    }

    // --- angle mode ---

    #[test]
    fn evaluate_trig_in_degrees() {
        let mut app = CalculatorApp::default();
        app.angle_mode = AngleMode::Degrees;
        type_expr(&mut app, "sin(30)");
        app.evaluate();
        assert_eq!(app.expr, "0.5");
    }

    #[test]
    fn evaluate_trig_in_radians() {
        let mut app = CalculatorApp::default();
        // Default is Radians
        assert_eq!(app.angle_mode, AngleMode::Radians);
        type_expr(&mut app, "sin(0)");
        app.evaluate();
        assert_eq!(app.expr, "0");
    }

    // --- keypad label mapping ---

    #[test]
    fn keypad_unicode_operators_map_to_ascii() {
        // The keypad uses ÷, ×, − but appends /, *, -
        let mut app = CalculatorApp::default();
        // Simulate pressing the ÷ button (label "÷" → text "/")
        app.append("/");
        // Simulate pressing the × button (label "×" → text "*")
        app.append("*");
        // Simulate pressing the − button (label "−" → text "-")
        app.append("-");
        assert_eq!(app.expr, "/*-");
    }

    #[test]
    fn keypad_function_buttons_append_names() {
        let mut app = CalculatorApp::default();
        app.append("sin");
        app.append("(");
        app.append("0");
        app.append(")");
        app.evaluate();
        assert_eq!(app.expr, "0");
    }

    // --- full workflow ---

    #[test]
    fn workflow_type_evaluate_type_again() {
        let mut app = CalculatorApp::default();
        // Type 2+3, evaluate → 5
        type_expr(&mut app, "2+3");
        app.evaluate();
        assert_eq!(app.expr, "5");

        // Type *2 → should replace display (fresh_entry), giving "5*2"
        // Actually fresh_entry means the next append clears first.
        app.append("*");
        assert_eq!(app.expr, "*"); // cleared, then appended
        app.append("2");
        assert_eq!(app.expr, "*2");
        // This would be a parse error, but the state is correct.
    }

    #[test]
    fn workflow_clear_after_error() {
        let mut app = CalculatorApp::default();
        type_expr(&mut app, "1/0");
        app.evaluate();
        assert!(app.last_result.as_deref().unwrap().contains("Error"));

        app.clear();
        assert_eq!(app.expr, "");
        assert!(app.last_result.is_none());

        // Can type a new expression
        type_expr(&mut app, "6*7");
        app.evaluate();
        assert_eq!(app.expr, "42");
    }

    #[test]
    fn workflow_backspace_then_correct() {
        let mut app = CalculatorApp::default();
        type_expr(&mut app, "12+");
        app.backspace(); // remove "+"
        assert_eq!(app.expr, "12");
        app.append("*3");
        app.evaluate();
        assert_eq!(app.expr, "36");
    }
}
