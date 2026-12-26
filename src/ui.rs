// src/ui.rs
// Cross-platform desktop GUI (macOS, Windows, Linux) using eframe / egui.
// Only talks to the backend through `crate::ui_bridge`!

use eframe::egui;

use crate::ui_bridge;

pub struct SolvencyApp {
    status: String,
}

impl Default for SolvencyApp {
    fn default() -> Self {
        Self {
            status: String::from("Ready. (UI placeholder — backend wired via ui_bridge.rs)"),
        }
    }
}

impl eframe::App for SolvencyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Solvency II Nested Stochastic Engine");
            ui.add_space(12.0);
            ui.label(&self.status);
            ui.add_space(12.0);

            if ui.button("Run Preview (via ui_bridge)").clicked() {
                let config = ui_bridge::load_config();
                let preview = ui_bridge::run_preview(&config);
                self.status = format!(
                    "Preview ran: Year {} | {} variables | {} outer x {} inner",
                    preview.year,
                    preview.values.len(),
                    config.outer_paths,
                    config.inner_paths,
                );
            }
        });
    }
}

pub fn launch() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Solvency II Nested Stochastic Engine")
            .with_inner_size([640.0, 420.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Solvency II Nested Stochastic Engine",
        options,
        Box::new(|_cc| Ok(Box::new(SolvencyApp::default()))),
    )
}
