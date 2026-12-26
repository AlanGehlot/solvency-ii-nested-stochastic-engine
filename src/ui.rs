// src/ui.rs
// Cross-platform desktop GUI (macOS, Windows, Linux) using eframe / egui.
// Only talks to the backend through `crate::ui_bridge`!

use eframe::egui;

use crate::config::ModelConfig;
use crate::debug::DebugEvent;
use crate::engine::SimulationResult;
use crate::ui_bridge;

pub struct SolvencyApp {
    config: ModelConfig,
    result: Option<SimulationResult>,
    status: String,
    active_alert: Option<DebugEvent>,
}

impl Default for SolvencyApp {
    fn default() -> Self {
        Self {
            config: ui_bridge::load_config(),
            result: None,
            status: String::from("Ready. Adjust parameters and click Run Nested Engine."),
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

        // Auto-sized, text-wrapping notification popup anchored bottom-right
        if let Some(alert) = self.active_alert.clone() {
            let win_rect = ui.ctx().content_rect();
            let max_w = (win_rect.width() * 0.45).clamp(200.0, 420.0);
            let max_h = (win_rect.height() * 0.35).max(80.0);

            let (r, g, b) = alert.level.color_rgb();
            let (br, bg, bb) = alert.level.border_rgb();

            egui::Window::new(alert.level.title())
                .collapsible(false)
                .resizable(false)
                .auto_sized()
                .anchor(egui::Align2::RIGHT_BOTTOM, [-14.0, -14.0])
                .frame(
                    egui::Frame::window(ui.style())
                        .fill(egui::Color32::from_rgb(r, g, b))
                        .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(br, bg, bb))),
                )
                .show(ui.ctx(), |ui| {
                    ui.set_max_width(max_w);
                    egui::ScrollArea::vertical()
                        .max_height(max_h)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "{} — {}",
                                        alert.source, alert.message
                                    ))
                                    .color(egui::Color32::WHITE),
                                )
                                .wrap(),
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
            ui.add_space(8.0);
            ui.label(&self.status);
            ui.add_space(10.0);

            egui::Grid::new("sim_controls")
                .num_columns(2)
                .spacing([16.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Outer paths (real-world):");
                    ui.add(egui::DragValue::new(&mut self.config.outer_paths).range(50..=5000));
                    ui.end_row();

                    ui.label("Inner paths (risk-neutral):");
                    ui.add(egui::DragValue::new(&mut self.config.inner_paths).range(20..=2000));
                    ui.end_row();

                    ui.label("Horizon (years):");
                    ui.add(egui::DragValue::new(&mut self.config.horizon_years).range(2..=50));
                    ui.end_row();

                    ui.label("Seed:");
                    ui.add(egui::DragValue::new(&mut self.config.base_seed));
                    ui.end_row();
                });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Run Nested Engine").clicked() {
                    let res = ui_bridge::run_nested_engine(&self.config);
                    self.status = format!(
                        "Completed {} x {} ({} yr) in {} ms",
                        res.outer_paths, res.inner_paths, res.horizon_years, res.elapsed_ms
                    );
                    self.result = Some(res);
                }
                if ui.button("Run Preview").clicked() {
                    let preview = ui_bridge::run_preview(&self.config);
                    self.status = format!(
                        "Preview ran: Year {} | {} variables",
                        preview.year,
                        preview.values.len()
                    );
                }
            });

            if let Some(res) = &self.result {
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(6.0);
                ui.strong("Results");
                ui.add_space(4.0);

                egui::Grid::new("sim_results")
                    .num_columns(2)
                    .spacing([20.0, 4.0])
                    .show(ui, |ui| {
                        ui.label("Assets (t = 0):");
                        ui.label(format!("{:.2}", res.assets_t0));
                        ui.end_row();

                        ui.label("BEL (t = 0):");
                        ui.label(format!("{:.2}", res.bel_t0));
                        ui.end_row();

                        ui.label("Own Funds (t = 0):");
                        ui.label(format!("{:.2}", res.own_funds_t0));
                        ui.end_row();

                        ui.label("Mean BEL (t = 1):");
                        ui.label(format!("{:.2}", res.mean_bel_t1));
                        ui.end_row();

                        ui.label("Mean Own Funds (t = 1):");
                        ui.label(format!("{:.2}", res.mean_own_funds_t1));
                        ui.end_row();

                        ui.strong("SCR (99.5% VaR):");
                        ui.strong(format!("{:.2}", res.scr_99_5));
                        ui.end_row();

                        ui.strong("Solvency Ratio:");
                        if res.solvency_ratio.is_finite() {
                            ui.strong(format!("{:.1}%", res.solvency_ratio * 100.0));
                        } else {
                            ui.strong("∞");
                        }
                        ui.end_row();

                        ui.label("Worst 1-yr Loss:");
                        ui.label(format!("{:.2} (outer #{})", res.worst_loss, res.worst_outer_id));
                        ui.end_row();
                    });
            }

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(6.0);
            ui.small("Debug Alert Tests:");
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
            .with_inner_size([640.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Solvency II Nested Stochastic Engine",
        options,
        Box::new(|_cc| Ok(Box::new(SolvencyApp::default()))),
    )
}
