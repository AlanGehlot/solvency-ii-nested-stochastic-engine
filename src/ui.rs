// src/ui.rs
// Cross-platform desktop GUI (macOS, Windows, Linux) using eframe / egui.
// Only talks to the backend through `crate::ui_bridge`!

use eframe::egui;

use crate::debug::DebugEvent;
use crate::ui_bridge;

pub struct SolvencyApp {
    status: String,
    active_alert: Option<DebugEvent>,
}

impl Default for SolvencyApp {
    fn default() -> Self {
        Self {
            status: String::from("Ready. (UI placeholder — backend wired via ui_bridge.rs)"),
            active_alert: None,
        }
    }
}

impl eframe::App for SolvencyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Check for any new warnings, errors, or crashes from src/debug.rs
        let events = ui_bridge::drain_notifications();
        if let Some(latest) = events.into_iter().last() {
            self.active_alert = Some(latest);
        }

        // Notification popup sized relative to the app window & colored by severity
        if let Some(alert) = self.active_alert.clone() {
            let win_rect = ui.ctx().content_rect();
            let popup_w = (win_rect.width() * 0.7).clamp(220.0, (win_rect.width() - 32.0).max(220.0));
            let max_h = (win_rect.height() * 0.35).max(80.0);

            let (r, g, b) = alert.level.color_rgb();
            let (br, bg, bb) = alert.level.border_rgb();

            egui::Window::new(alert.level.title())
                .collapsible(false)
                .resizable(false)
                .fixed_size([popup_w, 0.0])
                .anchor(egui::Align2::CENTER_TOP, [0.0, 14.0])
                .frame(
                    egui::Frame::window(ui.style())
                        .fill(egui::Color32::from_rgb(r, g, b))
                        .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(br, bg, bb))),
                )
                .show(ui.ctx(), |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(max_h)
                        .show(ui, |ui| {
                            ui.colored_label(
                                egui::Color32::WHITE,
                                format!("{} — {}", alert.source, alert.message),
                            );
                        });
                    ui.add_space(6.0);
                    if ui.button("Dismiss").clicked() {
                        self.active_alert = None;
                    }
                });
        }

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

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Simulate Warning").clicked() {
                    ui_bridge::trigger_test_warning();
                }
                if ui.button("Simulate Error").clicked() {
                    ui_bridge::trigger_test_error();
                }
                if ui.button("Simulate NaN").clicked() {
                    ui_bridge::trigger_test_nan();
                }
                if ui.button("Simulate Crash").clicked() {
                    ui_bridge::trigger_test_crash();
                }
            });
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
