// src/ui.rs
// Full cross-platform desktop app (macOS, Windows, Linux) using eframe / egui.
// Layout:
//   - Left Panel:   Simulation controls, product params, variable manager, save/load
//   - Center Panel: Live Path Divergence Fan Chart + 1-Year Loss Distribution Histogram (99.5% VaR)
//   - Right Panel:  KPI Results, CSV export, and debug test triggers
// Only communicates with the backend through `crate::ui_bridge`.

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
    // "Add variable" form fields
    new_var_name: String,
    new_var_initial: f64,
    new_var_drift: f64,
}

impl Default for SolvencyApp {
    fn default() -> Self {
        Self {
            config: ui_bridge::load_config(),
            result: None,
            status: String::from("Ready. Configure parameters on the left and click Run."),
            active_alert: None,
            new_var_name: String::new(),
            new_var_initial: 0.0,
            new_var_drift: 0.0,
        }
    }
}

impl SolvencyApp {
    fn draw_notification_popup(&mut self, ui: &mut egui::Ui) {
        let events = ui_bridge::drain_notifications();
        if let Some(latest) = events.into_iter().last() {
            self.active_alert = Some(latest);
        }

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
    }

    fn draw_divergence_chart(ui: &mut egui::Ui, res: &SimulationResult, height: f32) {
        let avail_w = ui.available_width().max(200.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(avail_w, height), egui::Sense::hover());
        let painter = ui.painter_at(rect);

        painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(20, 23, 30));
        painter.rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(55, 62, 78)),
            egui::StrokeKind::Inside,
        );

        let pad_l = 52.0;
        let pad_r = 14.0;
        let pad_t = 18.0;
        let pad_b = 24.0;
        let plot = egui::Rect::from_min_max(
            egui::pos2(rect.min.x + pad_l, rect.min.y + pad_t),
            egui::pos2(rect.max.x - pad_r, rect.max.y - pad_b),
        );

        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for path in &res.sample_paths {
            for &v in path {
                if v < min_y {
                    min_y = v;
                }
                if v > max_y {
                    max_y = v;
                }
            }
        }
        if !min_y.is_finite() || !max_y.is_finite() || (max_y - min_y).abs() < 1e-6 {
            min_y = 0.0;
            max_y = res.assets_t0.max(1.0) * 1.2;
        }
        let y_span = (max_y - min_y).max(1.0);
        let x_steps = res.horizon_years.max(1) as f32;

        // Horizontal grid lines
        for i in 0..=4 {
            let frac = i as f32 / 4.0;
            let y = plot.max.y - frac * plot.height();
            painter.line_segment(
                [egui::pos2(plot.min.x, y), egui::pos2(plot.max.x, y)],
                egui::Stroke::new(0.6, egui::Color32::from_rgb(42, 48, 60)),
            );
            let val = min_y + frac as f64 * y_span;
            painter.text(
                egui::pos2(rect.min.x + 6.0, y),
                egui::Align2::LEFT_CENTER,
                format!("{:.0}k", val / 1000.0),
                egui::FontId::proportional(10.0),
                egui::Color32::from_rgb(160, 170, 185),
            );
        }

        // Sample diverging paths
        for (idx, path) in res.sample_paths.iter().enumerate() {
            let color = if idx % 3 == 0 {
                egui::Color32::from_rgba_unmultiplied(90, 180, 255, 110)
            } else if idx % 3 == 1 {
                egui::Color32::from_rgba_unmultiplied(120, 220, 170, 100)
            } else {
                egui::Color32::from_rgba_unmultiplied(245, 180, 90, 95)
            };
            let pts: Vec<egui::Pos2> = path
                .iter()
                .enumerate()
                .map(|(t, &v)| {
                    let x = plot.min.x + (t as f32 / x_steps) * plot.width();
                    let y = plot.max.y - ((v - min_y) / y_span) as f32 * plot.height();
                    egui::pos2(x, y)
                })
                .collect();
            if pts.len() >= 2 {
                painter.add(egui::Shape::line(pts, egui::Stroke::new(1.2, color)));
            }
        }

        // Highlighted mean path
        if res.mean_path.len() >= 2 {
            let pts: Vec<egui::Pos2> = res
                .mean_path
                .iter()
                .enumerate()
                .map(|(t, &v)| {
                    let x = plot.min.x + (t as f32 / x_steps) * plot.width();
                    let y = plot.max.y - ((v - min_y) / y_span) as f32 * plot.height();
                    egui::pos2(x, y)
                })
                .collect();
            painter.add(egui::Shape::line(
                pts,
                egui::Stroke::new(2.6, egui::Color32::from_rgb(255, 255, 255)),
            ));
        }

        // Labels
        painter.text(
            egui::pos2(plot.min.x, rect.min.y + 4.0),
            egui::Align2::LEFT_TOP,
            format!(
                "Path Divergence ({} sample paths, white = mean) — 0 to {} yr",
                res.sample_paths.len(),
                res.horizon_years
            ),
            egui::FontId::proportional(11.0),
            egui::Color32::from_rgb(215, 222, 235),
        );
        painter.text(
            egui::pos2(plot.min.x, rect.max.y - 6.0),
            egui::Align2::LEFT_BOTTOM,
            "t = 0",
            egui::FontId::proportional(10.0),
            egui::Color32::from_rgb(160, 170, 185),
        );
        painter.text(
            egui::pos2(plot.max.x, rect.max.y - 6.0),
            egui::Align2::RIGHT_BOTTOM,
            format!("t = {} yr", res.horizon_years),
            egui::FontId::proportional(10.0),
            egui::Color32::from_rgb(160, 170, 185),
        );
    }

    fn draw_loss_histogram(ui: &mut egui::Ui, res: &SimulationResult, height: f32) {
        let avail_w = ui.available_width().max(200.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(avail_w, height), egui::Sense::hover());
        let painter = ui.painter_at(rect);

        painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(20, 23, 30));
        painter.rect_stroke(
            rect,
            6.0,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(55, 62, 78)),
            egui::StrokeKind::Inside,
        );

        if res.losses.is_empty() {
            return;
        }

        let pad_l = 16.0;
        let pad_r = 16.0;
        let pad_t = 22.0;
        let pad_b = 22.0;
        let plot = egui::Rect::from_min_max(
            egui::pos2(rect.min.x + pad_l, rect.min.y + pad_t),
            egui::pos2(rect.max.x - pad_r, rect.max.y - pad_b),
        );

        let min_l = res.losses[0];
        let max_l = *res.losses.last().unwrap_or(&min_l);
        let span = (max_l - min_l).max(1.0);
        let bins = 28usize;
        let mut counts = vec![0usize; bins];
        for &l in &res.losses {
            let b = (((l - min_l) / span) * (bins - 1) as f64).clamp(0.0, (bins - 1) as f64)
                as usize;
            counts[b] += 1;
        }
        let max_c = *counts.iter().max().unwrap_or(&1).max(&1) as f32;
        let bar_w = plot.width() / bins as f32;

        for (i, &c) in counts.iter().enumerate() {
            let h = (c as f32 / max_c) * plot.height();
            let x0 = plot.min.x + i as f32 * bar_w + 1.0;
            let x1 = (x0 + bar_w - 2.0).max(x0);
            let bar_rect = egui::Rect::from_min_max(
                egui::pos2(x0, plot.max.y - h),
                egui::pos2(x1, plot.max.y),
            );
            let bin_mid = min_l + ((i as f64 + 0.5) / bins as f64) * span;
            let col = if bin_mid >= res.scr_99_5 {
                egui::Color32::from_rgb(220, 65, 65)
            } else {
                egui::Color32::from_rgb(75, 145, 225)
            };
            painter.rect_filled(bar_rect, 2.0, col);
        }

        // Red vertical line for 99.5% VaR (SCR)
        let var_x = plot.min.x
            + (((res.scr_99_5 - min_l) / span).clamp(0.0, 1.0) as f32) * plot.width();
        painter.line_segment(
            [egui::pos2(var_x, plot.min.y), egui::pos2(var_x, plot.max.y)],
            egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 95, 95)),
        );
        painter.text(
            egui::pos2(var_x, plot.min.y - 2.0),
            egui::Align2::CENTER_BOTTOM,
            format!("99.5% VaR: {:.0}", res.scr_99_5),
            egui::FontId::proportional(10.0),
            egui::Color32::from_rgb(255, 140, 140),
        );

        painter.text(
            egui::pos2(plot.min.x, rect.min.y + 4.0),
            egui::Align2::LEFT_TOP,
            "1-Year Loss Distribution (Own Funds Loss)",
            egui::FontId::proportional(11.0),
            egui::Color32::from_rgb(215, 222, 235),
        );
        painter.text(
            egui::pos2(plot.min.x, rect.max.y - 5.0),
            egui::Align2::LEFT_BOTTOM,
            format!("{:.0}", min_l),
            egui::FontId::proportional(10.0),
            egui::Color32::from_rgb(160, 170, 185),
        );
        painter.text(
            egui::pos2(plot.max.x, rect.max.y - 5.0),
            egui::Align2::RIGHT_BOTTOM,
            format!("{:.0}", max_l),
            egui::FontId::proportional(10.0),
            egui::Color32::from_rgb(160, 170, 185),
        );
    }
}

impl eframe::App for SolvencyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw_notification_popup(ui);

        // Top toolbar
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Solvency II Nested Stochastic Engine");
                ui.separator();
                if ui.button("Save Config").clicked() {
                    if ui_bridge::save_config(&self.config, ui_bridge::CONFIG_FILE).is_ok() {
                        self.status = format!("Saved config to {}", ui_bridge::CONFIG_FILE);
                    }
                }
                if ui.button("Load Config").clicked() {
                    if let Ok(cfg) = ui_bridge::load_saved_config(ui_bridge::CONFIG_FILE) {
                        self.config = cfg;
                        self.status = format!("Loaded config from {}", ui_bridge::CONFIG_FILE);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.small(&self.status);
                });
            });
        });

        // Left sidebar: Controls, product parameters, and dynamic variables
        egui::Panel::left("controls_panel")
            .resizable(true)
            .default_size(270.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.strong("Simulation");
                    egui::Grid::new("sim_controls")
                        .num_columns(2)
                        .spacing([10.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Outer paths:");
                            ui.add(
                                egui::DragValue::new(&mut self.config.outer_paths)
                                    .range(50..=10000),
                            );
                            ui.end_row();
                            ui.label("Inner paths:");
                            ui.add(
                                egui::DragValue::new(&mut self.config.inner_paths)
                                    .range(20..=5000),
                            );
                            ui.end_row();
                            ui.label("Timeframe (yr):");
                            ui.add(
                                egui::DragValue::new(&mut self.config.horizon_years).range(2..=60),
                            );
                            ui.end_row();
                            ui.label("Seed:");
                            ui.add(egui::DragValue::new(&mut self.config.base_seed));
                            ui.end_row();
                        });

                    ui.add_space(8.0);
                    if ui
                        .add_sized([ui.available_width(), 30.0], egui::Button::new("Run Nested Engine"))
                        .clicked()
                    {
                        let res = ui_bridge::run_nested_engine(&self.config);
                        self.status = format!(
                            "Done: {}x{} ({} yr) on {} threads in {} ms",
                            res.outer_paths,
                            res.inner_paths,
                            res.horizon_years,
                            res.threads_used,
                            res.elapsed_ms
                        );
                        self.result = Some(res);
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.strong("Product & Market");
                    let p = &mut self.config.params;
                    egui::Grid::new("product_params")
                        .num_columns(2)
                        .spacing([10.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Initial assets:");
                            ui.add(egui::DragValue::new(&mut p.initial_assets).speed(1000.0));
                            ui.end_row();
                            ui.label("Guarantee base:");
                            ui.add(egui::DragValue::new(&mut p.initial_guarantee).speed(1000.0));
                            ui.end_row();
                            ui.label("Guarantee rate:");
                            ui.add(
                                egui::DragValue::new(&mut p.guarantee_rate)
                                    .speed(0.001)
                                    .range(0.0..=0.15),
                            );
                            ui.end_row();
                            ui.label("Equity weight:");
                            ui.add(
                                egui::DragValue::new(&mut p.equity_weight)
                                    .speed(0.01)
                                    .range(0.0..=1.0),
                            );
                            ui.end_row();
                            ui.label("Equity vol:");
                            ui.add(
                                egui::DragValue::new(&mut p.equity_vol)
                                    .speed(0.005)
                                    .range(0.01..=0.80),
                            );
                            ui.end_row();
                            ui.label("Rate vol:");
                            ui.add(
                                egui::DragValue::new(&mut p.rate_vol)
                                    .speed(0.001)
                                    .range(0.0..=0.10),
                            );
                            ui.end_row();
                            ui.label("Mortality:");
                            ui.add(
                                egui::DragValue::new(&mut p.mortality_rate)
                                    .speed(0.001)
                                    .range(0.0..=0.20),
                            );
                            ui.end_row();
                            ui.label("Base lapse:");
                            ui.add(
                                egui::DragValue::new(&mut p.base_lapse_rate)
                                    .speed(0.002)
                                    .range(0.0..=0.30),
                            );
                            ui.end_row();
                        });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.strong(format!("Variables ({})", self.config.variables.len()));
                    let mut remove_idx = None;
                    for (i, v) in self.config.variables.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(&v.name);
                            ui.add(egui::DragValue::new(&mut v.initial).speed(0.01));
                            if i >= 3 && ui.small_button("x").clicked() {
                                remove_idx = Some(i);
                            }
                        });
                    }
                    if let Some(i) = remove_idx {
                        self.config.variables.remove(i);
                    }

                    ui.add_space(6.0);
                    ui.small("Add variable:");
                    ui.text_edit_singleline(&mut self.new_var_name);
                    ui.horizontal(|ui| {
                        ui.label("Init:");
                        ui.add(egui::DragValue::new(&mut self.new_var_initial).speed(0.1));
                        ui.label("Drift:");
                        ui.add(egui::DragValue::new(&mut self.new_var_drift).speed(0.01));
                    });
                    if ui.button("+ Add Variable").clicked()
                        && ui_bridge::add_variable(
                            &mut self.config,
                            &self.new_var_name,
                            self.new_var_initial,
                            self.new_var_drift,
                        )
                    {
                        self.status = format!("Added variable '{}'", self.new_var_name.trim());
                        self.new_var_name.clear();
                        self.new_var_initial = 0.0;
                        self.new_var_drift = 0.0;
                    }
                });
            });

        // Right panel: Results & debug tools
        egui::Panel::right("results_panel")
            .resizable(true)
            .default_size(240.0)
            .show(ui, |ui| {
                ui.strong("Results");
                ui.add_space(6.0);

                if let Some(res) = &self.result {
                    egui::Grid::new("sim_results")
                        .num_columns(2)
                        .spacing([12.0, 5.0])
                        .show(ui, |ui| {
                            ui.label("Assets (t=0):");
                            ui.label(format!("{:.0}", res.assets_t0));
                            ui.end_row();
                            ui.label("BEL (t=0):");
                            ui.label(format!("{:.0}", res.bel_t0));
                            ui.end_row();
                            ui.label("Own Funds (t=0):");
                            ui.label(format!("{:.0}", res.own_funds_t0));
                            ui.end_row();
                            ui.label("Mean BEL (t=1):");
                            ui.label(format!("{:.0}", res.mean_bel_t1));
                            ui.end_row();
                            ui.label("Mean OF (t=1):");
                            ui.label(format!("{:.0}", res.mean_own_funds_t1));
                            ui.end_row();
                            ui.strong("SCR (99.5% VaR):");
                            ui.strong(format!("{:.0}", res.scr_99_5));
                            ui.end_row();
                            ui.strong("Solvency Ratio:");
                            if res.solvency_ratio.is_finite() {
                                ui.strong(format!("{:.1}%", res.solvency_ratio * 100.0));
                            } else {
                                ui.strong("∞");
                            }
                            ui.end_row();
                            ui.label("Worst 1-yr Loss:");
                            ui.label(format!("{:.0} (#{})", res.worst_loss, res.worst_outer_id));
                            ui.end_row();
                            ui.label("Threads used:");
                            ui.label(format!("{}", res.threads_used));
                            ui.end_row();
                            ui.label("Runtime:");
                            ui.label(format!("{} ms", res.elapsed_ms));
                            ui.end_row();
                        });

                    ui.add_space(10.0);
                    if ui.button("Export Losses CSV").clicked() {
                        if ui_bridge::export_losses_csv(res, ui_bridge::RESULTS_CSV).is_ok() {
                            self.status = format!("Exported losses to {}", ui_bridge::RESULTS_CSV);
                        }
                    }
                } else {
                    ui.small("No run yet. Click \"Run Nested Engine\" on the left.");
                }

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(6.0);
                ui.small("Debug Alert Tests:");
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Warn").clicked() {
                        ui_bridge::trigger_test_warning();
                    }
                    if ui.small_button("Error").clicked() {
                        ui_bridge::trigger_test_error();
                    }
                    if ui.small_button("NaN").clicked() {
                        ui_bridge::trigger_test_nan();
                    }
                    if ui.small_button("Crash").clicked() {
                        ui_bridge::trigger_test_crash();
                    }
                });
            });

        // Center panel: Live divergence & loss distribution graphs
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(res) = &self.result {
                let total_h = ui.available_height().max(260.0);
                let top_h = (total_h * 0.56).max(150.0);
                let bot_h = (total_h - top_h - 14.0).max(110.0);

                Self::draw_divergence_chart(ui, res, top_h);
                ui.add_space(10.0);
                Self::draw_loss_histogram(ui, res, bot_h);
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label("Click \"Run Nested Engine\" to plot path divergence and 1-year loss distribution.");
                });
            }
        });
    }
}

pub fn launch() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Solvency II Nested Stochastic Engine")
            .with_inner_size([1180.0, 680.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Solvency II Nested Stochastic Engine",
        options,
        Box::new(|_cc| Ok(Box::new(SolvencyApp::default()))),
    )
}
