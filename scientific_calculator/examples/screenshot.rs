//! Headless screenshot of the calculator UI.
//!
//! Renders the calculator to an off-screen window and saves a PNG.
//! Usage: `cargo run -p scientific_calculator --example screenshot`
//! Output: `screenshot.png` in the crate root.
//!
//! Requires a GPU/display. On a headless machine, run under Xvfb:
//!   xvfb-run -a cargo run -p scientific_calculator --example screenshot

#[path = "../src/calc.rs"]
mod calc;
#[path = "../src/app.rs"]
mod app;

use eframe::egui;

struct ScreenshotApp {
    phase: u32,
    saved: bool,
}

impl eframe::App for ScreenshotApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Build the calculator UI with a pre-typed expression.
        let mut calc_app = app::CalculatorApp::default();
        for c in "12+34".chars() {
            calc_app.append(&c.to_string());
        }
        calc_app.evaluate();

        egui::CentralPanel::default().show(ctx, |ui| {
            calc_app.show_display(ui);
            ui.add_space(8.0);
            calc_app.show_mode_row(ui);
            ui.add_space(4.0);
            calc_app.show_keypad(ui);
            calc_app.show_equals(ui);
        });

        // Check for screenshot reply.
        if self.phase == 1 {
            for event in ctx.input(|i| i.events.clone()) {
                if let egui::Event::Screenshot { image, .. } = event {
                    let img = image.as_ref();
                    let rgba: Vec<u8> = img
                        .pixels
                        .iter()
                        .flat_map(|c| [c.r(), c.g(), c.b(), c.a()])
                        .collect();
                    let width = img.size[0] as u32;
                    let height = img.size[1] as u32;
                    let image_buf =
                        image::RgbaImage::from_raw(width, height, rgba).expect("valid pixels");
                    image_buf
                        .save("screenshot.png")
                        .expect("save screenshot.png");
                    println!("Saved screenshot.png ({width}x{height})");
                    self.saved = true;
                    self.phase = 2;
                }
            }
        }

        // On the second frame, request a screenshot.
        if self.phase == 0 {
            self.phase = 1;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::UserData::new(b"screenshot"),
            ));
        }

        if self.phase == 2 && self.saved {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        ctx.request_repaint();
    }
}

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size((340.0, 560.0))
            .with_transparent(false),
        ..Default::default()
    };

    let result = eframe::run_native(
        "Screenshot",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_style(egui::Style {
                visuals: egui::Visuals::dark(),
                ..Default::default()
            });
            Ok(Box::new(ScreenshotApp {
                phase: 0,
                saved: false,
            }))
        }),
    );

    if let Err(e) = result {
        eprintln!("eframe error: {e}");
    }
}
